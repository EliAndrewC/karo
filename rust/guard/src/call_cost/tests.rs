// The two scripts of `make call-cost`, run as it runs them (S2790).

use std::process::Command;

use serde_json::json;

use super::CHILD;

// A command of the two scripts of `make call-cost`, its text given to bash as read from the decision's folder, in `dir`.
fn script(text: &str, dir: &std::path::Path) -> Command {
    let mut bash = Command::new("bash");
    bash.args(["-c", text]).current_dir(dir).env_clear();
    bash.env("PATH", std::env::var_os("PATH").unwrap());
    bash
}

// What a command printed, where it ended well.
fn printed(command: &mut Command) -> String {
    let out = command.output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

// Would catch `make call-cost` looking for the event log or the kept starts by a name that the guards no longer write, as it did from the
// move of 2026-12-29 (S2790): the guards themselves write both here, in a tree of their own, and the script counts them.
// Asserts STOP_HOOKS_TIME_BUDGET.other_hook_asked_why.
#[test]
fn the_kept_share_reads_what_the_guards_write() {
    let dir = karo_os::tempdir::TempDir::new("guard-kept-share");
    let clone = dir.canonicalize().unwrap();
    let git = clone.join(".git");
    printed(script("git init -q .", &clone).env("HOME", &clone));
    std::fs::create_dir(clone.join("proc")).unwrap();
    std::fs::write(clone.join("t.jsonl"), "").unwrap();
    let start =
        json!({"feature": "9-x", "task": "T1", "utc": "2026-12-01T00:00:00Z", "tree": clone});
    std::fs::write(git.join("task-starts.jsonl"), format!("{start}\n")).unwrap();
    // a log that grew a minute ago: the script counts the calls since
    let grown = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    let log = std::fs::File::options()
        .append(true)
        .open(git.join("task-starts.jsonl"));
    log.unwrap().set_modified(grown).unwrap();
    let pool = json!({"trees": [{"tree": clone, "tasks": ["coordinator"]}]});
    std::fs::write(git.join("builder-pool.json"), pool.to_string()).unwrap();
    let payload = json!({"hook_event_name": "PostToolUse", "session_id": "cost", "transcript_path": clone.join("t.jsonl"), "cwd": clone,
        "tool_name": "Bash", "tool_use_id": "toolu_cost", "tool_input": {"command": "ls"}, "tool_response": {"stdout": "a", "stderr": ""}});
    printed(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "call_cost::an_ordinary_call_builds_no_pattern",
                "--nocapture",
            ])
            .env_clear()
            .envs(
                ["PATH", "TMPDIR", "LLVM_PROFILE_FILE"]
                    .iter()
                    .filter_map(|n| Some((n, std::env::var_os(n)?))),
            )
            .current_dir(&clone)
            .env(CHILD, payload.to_string())
            .env("HOME", &clone)
            .env("GUARD_LOG_DIR", clone.join("log"))
            .env("MEASURE_STATE_DIR", clone.join("log"))
            .env("KARO_SELF_CHECK", "1")
            .env(karo_os::session::PROC_ENV, clone.join("proc")),
    );
    let text =
        include_str!("../../../../docs/process/STOP_HOOKS_TIME_BUDGET/measurements/kept-share.sh");
    let said = printed(&mut script(text, &clone));
    assert!(said.contains(" of 1 calls answered"), "{said}");
    assert!(said.contains("last written 20"), "{said}");
    // three hours on, with no start recorded since: the same kept file is no evidence, and no share is printed (S3593)
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3 * 3600);
    let later = later.duration_since(std::time::UNIX_EPOCH).unwrap();
    let said = printed(script(text, &clone).env("NOW", later.as_secs().to_string()));
    assert!(said.starts_with("KEPT not read: no task start"), "{said}");
}

// Would catch the count of instructions asked of a guard under a name that develop's tools do not keep, or one left to write in the
// machine's own logs: a stand-in guard says where it was told to log, and a stand-in valgrind gives the count.
// Asserts STOP_HOOKS_TIME_BUDGET.other_hook_asked_why.
#[test]
fn the_instructions_are_counted_on_the_guard_develop_keeps() {
    use std::os::unix::fs::PermissionsExt;
    let dir = karo_os::tempdir::TempDir::new("guard-instructions");
    for d in ["good", "bin"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let guard = "#!/bin/sh\necho \"$KARO_EVENTS_DIR $GUARD_LOG_DIR $KARO_SELF_CHECK\" >> \"$KARO_TOOLS_DIR/asked\"\n";
    let valgrind = "#!/bin/sh\necho '==1== Collected : 16800000' >&2\n";
    for (at, text) in [("good/karo-guard", guard), ("bin/valgrind", valgrind)] {
        std::fs::write(dir.join(at), text).unwrap();
        std::fs::set_permissions(dir.join(at), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap()
    );
    let text = include_str!(
        "../../../../docs/process/STOP_HOOKS_TIME_BUDGET/measurements/call-instructions.sh"
    );
    let said = printed(
        script(text, &dir)
            .env("PATH", path)
            .env("HOME", dir.join("home"))
            .env("TMPDIR", &*dir)
            .env("KARO_TOOLS_DIR", &*dir),
    );
    assert_eq!(
        said,
        "PreToolUse Bash 16.8\nPostToolUse Bash 16.8\nPreToolUse Read 16.8\n"
    );
    let asked = std::fs::read_to_string(dir.join("asked")).unwrap();
    assert_eq!(asked.lines().count(), 3);
    for line in asked.lines() {
        let at: Vec<&str> = line.split(' ').collect();
        let held = at[0] == at[1] && at[0].starts_with(&*dir.to_string_lossy());
        assert!(held, "{line}");
        assert_eq!(at[2], "1");
    }
}

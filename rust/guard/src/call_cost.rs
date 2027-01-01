// What a tool call builds of the guards' patterns: the bench of a call's own cost. A hook event is a process of its own, so a pattern is
// built anew in each one that reaches it, and until S2299 that was five sixths of what the guards did before an ordinary command: one
// pattern with a `\b` in it was over a hundred engines (`karo_text::regex`'s header). Counted and not timed, so a loaded machine changes
// nothing: each call here is decided by every guard in a process of its own, this test run again as that process, and what it built is
// read from `regex::BUILT`. The remedy for a red: `karo_text::regex::Lazy`, the pattern built only for a text that could hold a match.
// THE CHILD SAYS IT IS A PROGRAM, as `karo-guard`'s `main` does (S3224): a test process reads `karo_text::env` from an empty map, so its
// guards read the machine's `/proc` whatever the variables said, and a `make done` running anywhere turned this test red. Its environment
// is cleared too, so that nothing the session exported reaches it.
// PROCESS: STOP_HOOKS_TIME_BUDGET.other_hook_asked_why

use std::process::Command;

use serde_json::{json, Value};

// The variable naming the hook input a child run decides.
const CHILD: &str = "KARO_CALL_COST_OF";

// The patterns that the guards build for `event` of the call `tool` with `input`, in an empty clone where nothing runs.
fn built(event: &str, tool: &str, input: &Value) -> Vec<String> {
    let dir = karo_os::tempdir::TempDir::new("guard-call-cost");
    for d in ["c/.git", "log", "proc"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let (clone, log) = (dir.join("c").canonicalize().unwrap(), dir.join("log"));
    std::fs::write(dir.join("t.jsonl"), "").unwrap();
    let payload = json!({"hook_event_name": event, "session_id": "cost", "transcript_path": dir.join("t.jsonl"), "cwd": clone,
        "tool_name": tool, "tool_use_id": "toolu_cost", "tool_input": input, "tool_response": {"stdout": "a", "stderr": ""}});
    let proc = dir.join("proc");
    // the search path, and where a coverage build writes what the child ran
    let kept = ["PATH", "TMPDIR", "LLVM_PROFILE_FILE"];
    let out = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "call_cost::an_ordinary_call_builds_no_pattern",
            "--nocapture",
        ])
        .env_clear()
        .envs(std::env::vars_os().filter(|(name, _)| kept.iter().any(|k| name == k)))
        .current_dir(&clone)
        .env(CHILD, payload.to_string())
        .env("HOME", &log)
        .env("GUARD_LOG_DIR", &log)
        .env("KARO_EVENTS_DIR", &log)
        .env("MEASURE_STATE_DIR", &log)
        .env("KARO_SELF_CHECK", "1")
        .env(karo_os::session::PROC_ENV, &proc)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    let line = |head: &str| {
        said.lines()
            .find_map(|l| l.strip_prefix(head))
            .unwrap_or_else(|| panic!("the child said {said}"))
    };
    assert_eq!(line("S3224 proc "), proc.to_string_lossy());
    serde_json::from_str(line("S2299 built ")).unwrap()
}

// Would catch a guard that builds a pattern for a command or a path that cannot match it, before the call or after it, and a child whose
// guards read the machine's processes instead of the empty folder it is given.
// Asserts STOP_HOOKS_TIME_BUDGET.other_hook_asked_why.
#[test]
fn an_ordinary_call_builds_no_pattern() {
    if let Some(payload) = std::env::var_os(CHILD) {
        karo_text::env::started();
        println!(
            "S3224 proc {}",
            karo_text::env::var(karo_os::session::PROC_ENV)
        );
        let input: Value = serde_json::from_str(&payload.to_string_lossy()).unwrap();
        let event = input["hook_event_name"].as_str().unwrap().to_owned();
        let _ = super::cli(&[event], &input.to_string(), &super::guards());
        let built = karo_text::regex::BUILT.lock().unwrap().clone();
        println!("S2299 built {}", serde_json::to_string(&built).unwrap());
        return;
    }
    let command = |c: &str| ("Bash", json!({ "command": c }));
    let calls = [
        command("ls -la docs"),
        command("grep -n main a.txt | head -5"),
        command("git log --oneline -3"),
        ("Read", json!({"file_path": "/x/docs/a.md"})),
    ];
    let mut over = Vec::new();
    for (tool, input) in &calls {
        for event in ["PreToolUse", "PostToolUse"] {
            for pattern in built(event, tool, input) {
                over.push(format!("{event} {input}: {pattern}"));
            }
        }
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
}

mod tests;

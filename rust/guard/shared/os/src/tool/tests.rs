use std::fs::File;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use super::{
    ask, ask_gate, ask_gate_built, ask_gate_of, ask_gate_within, ask_git_private, ask_started,
    ask_within, command, flock, flock_released, flock_within, gate_binary, said_within, stale,
    taken, within, within_by, within_grace, Held, UNBUILT,
};

// Catches a program that answers before it has read all its input, which would wait for its reader while we wait for it
// (a pipe holds 64 KiB, up to 1 MiB where `cat` widens it).
#[test]
fn a_long_input_and_a_long_answer_pass_each_other() {
    let long = "a line\n".repeat(1_000_000);
    let said = ask(Path::new("/"), "cat", &[], &long);
    assert_eq!((said.code, said.out.len()), (0, long.len() - 1));
}

// Catches a program started for a look, for a free lock or for a lock let go: the one named here cannot be started, as under EAGAIN or
// EMFILE, and only a wait for a held lock names it.
#[test]
fn a_program_is_started_for_a_wait_alone() {
    let none = "/nonexistent/t97-no-flock";
    let dir = crate::tempdir::TempDir::new("tool-flock-unstarted");
    let lock = dir.path().join("sub/lock");
    let held = within_by(none, &lock, 0.0).unwrap().unwrap();
    assert!(within_by(none, &lock, 0.0).unwrap().is_none());
    let other = File::open(&lock).unwrap();
    for look in ["-n", "-sn"] {
        assert!(!taken(none, &other, look).unwrap());
    }
    for wait in ["-x", "-w1", "--timeout=0.1"] {
        assert!(taken(none, &other, wait).is_err());
    }
    // a wait with no program to stand in looks again to its deadline, and what it then says is the lock's own answer
    assert!(within_by(none, &lock, 0.05).unwrap().is_none());
    // a timeout that is no number is no deadline
    let free = dir.path().join("sub/free");
    assert!(within_by(none, &free, f64::NAN).unwrap().is_some());
    // a child that answers neither taken (0) nor held (1) - `expr -x 0` exits 2 - is an error
    assert!(taken("expr", &other, "-x").is_err());
    // let go by name, not by the drop alone: a child another test's thread has forked but not yet exec'd holds a copy of the
    // descriptor, which keeps the lock a moment past the drop, and a take that waits for nothing would then read it as held
    assert!(taken(none, &held, "--unlock").unwrap());
    // a shared lock passes a shared look and refuses one that asks for it alone
    assert!(taken(none, &held, "-sn").unwrap() && taken(none, &other, "-sn").unwrap());
    assert!(within_by(none, &lock, 0.0).unwrap().is_none());
    flock_released(&held);
    flock_released(&other);
    assert!(taken(none, &other, "-x").unwrap());
}

// Catches a lock let go by its file's closing alone: a child being started has a copy of the open file, which would keep it.
#[test]
fn a_held_lock_dropped_is_free_though_a_copy_of_its_file_is_open() {
    let dir = crate::tempdir::TempDir::new("tool-flock-held");
    let lock = dir.path().join("lock");
    let held = Held(flock_within(&lock, 0.0).unwrap().unwrap());
    let _copy = held.0.try_clone().unwrap();
    assert!(flock_within(&lock, 0.0).unwrap().is_none());
    drop(held);
    assert!(flock_within(&lock, 0.0).unwrap().is_some());
}

// A wait stands in one `flock` a second at a time, after a look that starts none, so that the lane's watch can see it. It
// ends at its deadline where the lock stays held, and takes one let go meanwhile.
#[test]
fn a_wait_for_a_held_lock_stands_in_flock_and_takes_it_once_let_go() {
    let dir = crate::tempdir::TempDir::new("tool-flock-stands");
    let (lock, asks) = (dir.path().join("lock"), dir.path().join("asks"));
    let by = dir.path().join("flock-said");
    let log = asks.display();
    let text = format!("#!/bin/sh\nprintf '%s\\n' \"$1\" >> '{log}'\nexec flock \"$@\"\n");
    crate::testkit::write_executable(&by, &text);
    let held = within_by("flock", &lock, 0.0).unwrap().unwrap();
    // on a loaded host the first look alone can outlast a short wait: a longer one is then given
    let waited = |secs: f64| {
        let _ = std::fs::remove_file(&asks);
        let got = within_by(&by.to_string_lossy(), &lock, secs).unwrap();
        assert!(got.is_none());
        std::fs::read_to_string(&asks).unwrap_or_default()
    };
    let mut waits = [0.3, 1.5, 6.0].into_iter().map(waited);
    let said = waits.find(|said| !said.is_empty()).unwrap();
    let said: Vec<&str> = said.lines().collect();
    assert!(said[0].starts_with("--timeout="), "{said:?}");
    // a poll every 20 ms would have asked some fifteen times in the shortest wait
    assert!(said.len() < 10, "{said:?}");
    let free = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        assert!(flock(&held, "-u"));
    });
    assert!(within_by("flock", &lock, 30.0).unwrap().is_some());
    free.join().unwrap();
}

// What the real git does to a repository's index and its lock is the question, so no repository in memory stands in for it.
mod e2e {
    use super::*;

    #[test]
    fn a_git_read_on_a_private_index_leaves_the_index_and_meets_no_lock() {
        let dir = crate::tempdir::TempDir::new("tool-private-index");
        let repo = dir.path();
        let at = repo.to_string_lossy();
        let index = || std::fs::read(repo.join(".git/index")).unwrap();
        let git = |args: &[&str]| ask(repo, "git", args, "");
        assert!(git(&["init", "-q"]).ok());
        std::fs::write(repo.join("a"), "a\n").unwrap();
        // no index yet: the plain call answers
        assert_eq!(
            ask_git_private(repo, &at, &["status", "--porcelain"]).out,
            "?? a"
        );
        std::fs::write(repo.join("b"), "b\n").unwrap();
        assert!(git(&["add", "a", "b"]).ok());
        std::fs::write(repo.join("b"), "b2\n").unwrap();
        stale(&repo.join("a"));
        let before = index();
        let dry = ["add", "--dry-run", "--ignore-missing", "."];
        std::fs::write(repo.join(".git/index.lock"), "").unwrap();
        assert_eq!(git(&dry).code, 128);
        assert_eq!(ask_git_private(repo, &at, &dry).out, "add 'b'");
        std::fs::remove_file(repo.join(".git/index.lock")).unwrap();
        assert_eq!(
            ask_git_private(repo, &at, &["diff", "--name-only"]).out,
            "b"
        );
        assert!(index() == before, "a private read rewrote the index");
        // the fixture does go stale: the plain diff rewrites this index
        assert_eq!(git(&["diff", "--name-only"]).out, "b");
        assert!(index() != before, "the fixture's index was never stale");
        assert_ne!(
            ask_git_private(Path::new("/"), "/no/such/repo", &["status"]).code,
            0
        );
    }

    // With a bare `Command::new`, each asker's `git status` would rewrite the index it refreshed, under `index.lock`, which a commit
    // beside it dies on. The file is given another mtime with its content kept, so the index's stat data for it is stale and a status
    // that may lock writes it back.
    #[test]
    fn a_git_asked_takes_no_optional_lock_so_a_status_leaves_the_index_as_it_was() {
        let dir = crate::tempdir::TempDir::new("tool-optional-locks");
        let repo = dir.path();
        let limit = Duration::from_secs(30);
        let index = || std::fs::read(repo.join(".git/index")).unwrap();
        assert!(ask(repo, "git", &["init", "-q"], "").ok());
        std::fs::write(repo.join("a"), "a\n").unwrap();
        assert!(ask(repo, "git", &["add", "a"], "").ok());
        let before = index();
        let old = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        std::fs::File::options()
            .write(true)
            .open(repo.join("a"))
            .unwrap()
            .set_modified(old)
            .unwrap();
        let status = ["status", "--porcelain"];
        assert_eq!(ask(repo, "git", &status, "").out, "A  a");
        assert_eq!(ask_within(repo, "git", &status, limit).out, "A  a");
        assert!(within(repo, "git", &status, limit));
        assert!(index() == before, "a status asked here rewrote the index");
        // the fixture does go stale: a status that may lock rewrites this index
        let bare = crate::spawn::output(
            std::process::Command::new("git")
                .args(status)
                .current_dir(repo)
                .env_remove("GIT_OPTIONAL_LOCKS"),
        )
        .unwrap();
        assert!(bare.status.success());
        assert!(index() != before, "the fixture's index was never stale");
    }
}

// Catches a program started past the answer given for it, one of `make` too, and a lock asked of the kernel past it.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn a_given_answer_stands_in_for_make_and_for_the_lock() {
    let before = crate::spawn::answering(Some(std::rc::Rc::new(|_: &Command, _: &str| {
        Some(std::process::Output {
            status: std::os::unix::process::ExitStatusExt::from_raw(0),
            stdout: b"given\n".to_vec(),
            stderr: Vec::new(),
        })
    })));
    let d = crate::tempdir::TempDir::new("tool-given");
    let said = super::ask(d.path(), "make", &["x"], "");
    let file = std::fs::File::create(d.path().join("lock")).unwrap();
    assert!(super::flock(&file, "-n"));
    crate::spawn::answering(before);
    assert_eq!((said.code, said.out.as_str()), (0, "given"));
}

// Catches a reader of no pipe that never ends.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn no_pipe_collects_nothing() {
    let none = super::collect(None::<std::io::Empty>);
    none.reader.join().unwrap();
    assert!(none.said.lock().unwrap().is_empty());
}

#[test]
fn a_tool_asked_within_a_limit_answers_or_is_killed() {
    let limit = Duration::from_secs(5);
    let said = ask_within(
        Path::new("/"),
        "sh",
        &["-c", "echo out; echo err >&2; exit 3"],
        limit,
    );
    assert_eq!(
        (said.code, said.out.as_str(), said.err.as_str()),
        (3, "out", "err")
    );
    assert_eq!(
        ask_within(Path::new("/"), "/no/such/program", &[], limit).code,
        -1
    );
    assert_eq!(
        ask_within(Path::new("/"), "sleep", &["5"], Duration::from_millis(5)).code,
        -1
    );
}

#[test]
fn a_quiet_tool_is_given_its_limit_and_no_more() {
    let limit = Duration::from_secs(5);
    assert!(within(Path::new("/"), "true", &[], limit));
    assert!(!within(Path::new("/"), "false", &[], limit));
    assert!(!within(Path::new("/"), "/no/such/program", &[], limit));
    assert!(!within(
        Path::new("/"),
        "sleep",
        &["5"],
        Duration::from_millis(20)
    ));
}

// The limits a program that never ends is given, in milliseconds, each only where the one before was too short for a loaded host; and the
// grace after one, which no test needs long.
// PROCESS: NONE (a guess: long enough for a script to start, each limit tried again longer)
const LIMITS_MS: [u64; 4] = [20, 200, 20_000, 200_000];
const SHORT_GRACE: Duration = Duration::from_millis(10);

// Catches a hook held for as long as its program runs, where the program ignores the TERM it is sent at its limit.
#[test]
fn a_quiet_tool_that_ignores_term_is_killed_after_the_grace() {
    let d = crate::tempdir::TempDir::new("ignores-term");
    let script = "trap '' TERM; : > trapped; sleep 1200; : > lived";
    // a longer limit only where a loaded host's `sh` had not set its trap within the shorter
    let trapped = LIMITS_MS.into_iter().any(|limit| {
        let start = std::time::Instant::now();
        let times = (Duration::from_millis(limit), SHORT_GRACE);
        assert!(!within_grace(d.path(), "sh", &["-c", script], times));
        assert!(start.elapsed() < Duration::from_secs(600));
        d.path().join("trapped").exists()
    });
    assert!(trapped && !d.path().join("lived").exists());
}

// Catches a hook held by a process its program left behind with the output pipe open: past the limit what was said is the answer,
// whether the program was killed there or had ended by itself.
#[test]
fn a_tool_whose_child_keeps_its_output_open_is_waited_for_no_longer_than_its_limit() {
    let d = crate::tempdir::TempDir::new("output-open");
    for (last, code) in [("wait", -1), ("exit 3", 3)] {
        let script = format!("sleep 1200 & echo $! > left; echo out; {last}");
        let ask = |limit| {
            let start = std::time::Instant::now();
            let times = (Duration::from_millis(limit), SHORT_GRACE);
            let said = said_within(command("sh"), d.path(), &["-c", &script], times);
            (said, start.elapsed())
        };
        // whether the process the last run left behind was running, which this ends
        let left = d.path().join("left");
        let end_left = || {
            let pid = std::fs::read_to_string(&left).ok();
            let _ = std::fs::remove_file(&left);
            let pid = pid.and_then(|p| p.trim().parse().ok());
            pid.is_some_and(|p| {
                crate::signal::send(crate::signal::Target::Process(p), crate::signal::SIGKILL)
            })
        };
        // a longer limit only where a loaded host's `sh` had not said its word within the shorter
        let mut answers = LIMITS_MS.into_iter().map(|limit| {
            end_left();
            ask(limit)
        });
        let (said, took) = answers.find(|(said, _)| said.out == "out").unwrap();
        // still running: neither its end nor a kill of it is what closed the wait
        assert!(end_left());
        assert!(took < Duration::from_secs(600));
        assert_eq!((said.code, said.out.as_str()), (code, "out"));
    }
}

#[test]
fn a_tool_answers_its_code_and_output_and_one_that_cannot_start_answers_nothing() {
    let said = ask(
        Path::new("/"),
        "sh",
        &["-c", "cat; echo err >&2; exit 3"],
        "in\n\n",
    );
    assert_eq!(
        (said.code, said.out.as_str(), said.err.as_str(), said.ok()),
        (3, "in", "err", false)
    );
    assert!(ask(Path::new("/"), "true", &[], "").ok());
    assert_eq!(ask(Path::new("/"), "/no/such/program", &[], "").code, -1);
}

#[test]
fn a_tool_that_cannot_start_says_why_and_one_that_ran_answers_as_asked() {
    let why = ask_started(Path::new("/"), "/no/such/program", &[], "").unwrap_err();
    assert_eq!(why.to_string(), "No such file or directory (os error 2)");
    // not executable: the refusal is the exec's, as "Text file busy" is
    assert_eq!(
        ask_started(Path::new("/"), "/etc/hostname", &[], "")
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::PermissionDenied
    );
    let ran = ask_started(Path::new("/"), "sh", &["-c", "cat; exit 3"], "in").unwrap();
    assert_eq!((ran.code, ran.out.as_str()), (3, "in"));
}

// A tree's gate launcher stub at `<d>/<tree>/scripts/gates/karo-gate.sh` saying the `KARO_GATE_FRESH` it was given and its first word,
// and failing on `fail`; not executable, since `bash <script>` does not need it to be.
fn stub_gate(d: &Path, tree: &str) -> std::path::PathBuf {
    let script = d.join(tree).join("scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    std::fs::write(
        &script,
        "echo \"fresh=${KARO_GATE_FRESH:-} $1\"; [ \"$1\" != fail ]\n",
    )
    .unwrap();
    script
}

// The launcher is run by bash, and after a plain call through it exits 0 the later calls in this process are told its binary is
// fresh; a variant, another launcher, a failed call and an exported `KARO_GATE_FRESH` are not.
#[test]
fn a_gate_call_after_one_that_exited_0_skips_the_launcher_s_walk() {
    let d = crate::tempdir::TempDir::new("ask-gate");
    let (a, b) = (stub_gate(d.path(), "a"), stub_gate(d.path(), "b"));
    karo_text::env::set("KARO_GATE_TARGET", "/t");
    let base = std::env::var("KARO_GATE_FRESH").unwrap_or_default();
    let said = |s: &Path, w: &str| ask_gate(d.path(), s, &[w, "x"], "").out;
    assert_eq!(said(&b, "fail"), format!("fresh={base} fail"));
    assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
    assert_eq!(said(&b, "plan"), "fresh=/t/tool/karo-gate plan");
    assert_eq!(said(&b, "rust"), format!("fresh={base} rust"));
    assert_eq!(said(&b, "fail"), "fresh=/t/tool/karo-gate fail");
    assert_eq!(said(&a, "plan"), format!("fresh={base} plan"));
    assert_eq!(said(&a, "plan"), "fresh=/t/tool/karo-gate plan");
    assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
    karo_text::env::set("KARO_GATE_FRESH", "/elsewhere");
    assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
    karo_text::env::unset("KARO_GATE_FRESH");
    assert_eq!(
        ask_gate(d.path(), Path::new("/no/such.sh"), &["plan"], "").code,
        127
    );
}

// A tree with no launcher is asked about through the running build's, told that tree; a call that cannot start answers -1.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_tree_s_question_goes_to_the_launcher_that_serves_it() {
    let d = crate::tempdir::TempDir::new("ask-gate-of");
    let tree = d.path().join("project");
    std::fs::write(
        stub_gate(d.path(), "project"),
        "echo \"$KARO_PROJECT_TREE $1\"\n",
    )
    .unwrap();
    crate::testkit::tools_elsewhere(&tree, &d.path().join("kept"));
    let said = ask_gate_of(d.path(), &tree, &["plan"], "");
    assert_eq!(said.out, format!("{} plan", tree.display()));
    // the bounded asker and the one that never builds ask it alike
    let within = ask_gate_within(d.path(), &tree, &["plan"], Duration::from_secs(20));
    let built = ask_gate_built(d.path(), &tree, &["plan"]);
    assert_eq!((&within.out, &built.out), (&said.out, &said.out));
    let nowhere = d.path().join("gone");
    assert_eq!(ask_gate_of(&nowhere, &tree, &["plan"], "").code, -1);
}

// The bounded asker runs the launcher by bash and shares the kept binary's name both ways; a call killed at its limit answers -1, a
// script that cannot start 127.
#[test]
fn a_bounded_gate_call_shares_the_walk_and_stops_at_its_limit() {
    let d = crate::tempdir::TempDir::new("ask-gate-within");
    let a = stub_gate(d.path(), "a");
    std::fs::write(
        &a,
        "[ \"$1\" = sleep ] && exec sleep 5; echo \"fresh=${KARO_GATE_FRESH:-} $1\"\n",
    )
    .unwrap();
    karo_text::env::set("KARO_GATE_TARGET", "/t");
    let base = std::env::var("KARO_GATE_FRESH").unwrap_or_default();
    let limit = Duration::from_secs(5);
    let within = |w: &str, l: Duration| ask_gate_within(d.path(), &d.path().join("a"), &[w], l);
    let slept = within("sleep", Duration::from_millis(100));
    assert_eq!((slept.code, slept.out.as_str()), (-1, ""));
    assert_eq!(within("plan", limit).out, format!("fresh={base} plan"));
    assert_eq!(within("plan", limit).out, "fresh=/t/tool/karo-gate plan");
    assert_eq!(
        ask_gate(d.path(), &a, &["plan"], "").out,
        "fresh=/t/tool/karo-gate plan"
    );
    assert_eq!(
        ask_gate_within(d.path(), Path::new("/no/such"), &["plan"], limit).code,
        127
    );
}

// The askers whose child must end with them, by number: each runs the launcher of the tree `dir`.
fn asked_by(way: &str, dir: &Path) {
    let a = dir.join(crate::kept_build::LAUNCHER);
    let (script, limit) = (a.to_string_lossy(), Duration::from_secs(60));
    match way {
        "0" => drop(ask_gate_within(dir, dir, &[], limit)),
        "1" => drop(ask_gate(dir, &a, &[], "")),
        "2" => drop(ask_gate_built(dir, dir, &[])),
        "3" => drop(ask_within(dir, "bash", &[&script], limit)),
        _ => (),
    }
}

// The asker that the test below starts as a process of its own, told by its environment how to ask and where: told nothing, as in every
// other run, it asks nothing. A test apart, so that no asker can start another.
#[test]
fn an_asker_asks_as_it_is_told() {
    let told = |name: &str| std::env::var(name).unwrap_or_default();
    asked_by(
        &told("KARO_TEST_ASKS"),
        Path::new(&told("KARO_TEST_ASKS_IN")),
    );
}

// Catches a limit that only its asker keeps: a guard killed while the gate answered it left the gate's process running, 77 of them
// after one replay (S2821). The asker, the test above in a process of its own, is killed by its own pid while its program sleeps, and the
// program, which leaves its own pid, must end long long before its twenty minutes are out.
#[test]
fn what_a_killed_asker_asked_ends_with_it() {
    let d = crate::tempdir::TempDir::new("asker-killed");
    let (pid, nap) = (d.path().join("pid"), d.path().join("nap"));
    let script = "echo $$ > pid.new; mv pid.new pid; exec sleep \"$(cat nap)\"\n";
    std::fs::create_dir_all(d.path().join("scripts/gates")).unwrap();
    std::fs::write(d.path().join(crate::kept_build::LAUNCHER), script).unwrap();
    let until = |done: &dyn Fn() -> bool| {
        let start = std::time::Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(600));
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    for way in ["0", "1", "2", "3"] {
        // an asker that lives gets its answer
        std::fs::write(&nap, "0").unwrap();
        asked_by(way, d.path());
        std::fs::remove_file(&pid).unwrap();
        std::fs::write(&nap, "1200").unwrap();
        let mut asker = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tool::tests::an_asker_asks_as_it_is_told"])
            .env("KARO_TEST_ASKS", way)
            .env("KARO_TEST_ASKS_IN", d.path())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        until(&|| pid.exists());
        let asked = std::fs::read_to_string(&pid).unwrap();
        let stat = format!("/proc/{}/stat", asked.trim());
        // ended: gone, or a zombie that the process it was left to has not waited for
        let ended = || std::fs::read_to_string(&stat).map_or(true, |s| s.contains(") Z "));
        assert!(!ended(), "way {way}");
        asker.kill().unwrap();
        asker.wait().unwrap();
        until(&ended);
        std::fs::remove_file(&pid).unwrap();
    }
}

// The binary named is the launcher's: its `KARO_GATE_PRINT_FRESH` answer under a target, its own text for the default target. None
// for a launcher named by a relative path, which this does not resolve; the caller then only goes without the name.
#[test]
fn the_gate_binary_named_is_the_one_the_launcher_runs() {
    let d = crate::tempdir::TempDir::new("gate-binary");
    let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../scripts/gates/karo-gate.sh")
        .canonicalize()
        .unwrap();
    let bin = d.path().join("tool/karo-gate");
    std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
    std::fs::write(&bin, "").unwrap();
    let later = std::time::SystemTime::now() + Duration::from_secs(86_400);
    File::options()
        .write(true)
        .open(&bin)
        .unwrap()
        .set_modified(later)
        .unwrap();
    std::fs::set_permissions(&bin, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    karo_text::env::set("KARO_GATE_TARGET", d.path());
    let printed = Command::new("bash")
        .arg(&launcher)
        .env("KARO_GATE_TARGET", d.path())
        .env("KARO_GATE_PRINT_FRESH", "1")
        .env("KARO_GATE_CARGO", "/bin/false")
        .env_remove("KARO_GATE_FRESH")
        .output()
        .unwrap();
    let printed = String::from_utf8_lossy(&printed.stdout).trim().to_owned();
    assert_eq!(
        gate_binary(&launcher),
        Some(std::path::PathBuf::from(printed))
    );
    karo_text::env::unset("KARO_GATE_TARGET");
    let text = std::fs::read_to_string(&launcher).unwrap();
    assert!(
        text.contains("build_name \"$TREE\"; TARGET=$real/.cache/l7r-cargo-target/$BUILD_NAME; }")
            && text.contains("BIN=\"$TARGET/tool/karo-gate\"")
    );
    let home = ask(
        Path::new("/"),
        "sh",
        &["-c", "getent passwd \"$(id -u)\" | cut -d: -f6"],
        "",
    )
    .out;
    let tree = launcher
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let default = Path::new(&home)
        .join(".cache/l7r-cargo-target")
        .join(karo_text::builder_pool::cache_name(tree))
        .join("tool/karo-gate");
    assert_eq!(gate_binary(&launcher), Some(default));
    assert_eq!(gate_binary(Path::new("scripts/gates/karo-gate.sh")), None);
}

// Catches a tree whose folder our programs and the launchers name differently: a program would be built in one and looked for in the other,
// or two projects' trees of one name would share one (S2896).
#[test]
fn a_build_folder_has_one_name_for_the_launchers_and_the_programs() {
    let lib =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/hooks/lib/build-folder.sh");
    let line = r#". "$1" && build_name "$2" && echo "$BUILD_NAME""#;
    for (tree, name) in [
        ("/karo/.worktrees/b1", "b1"),
        ("/diagram/.worktrees/b1", "diagram.b1"),
        ("/host-l7r-repo/diagram/.worktrees/b1", "diagram.b1"),
        ("/diagram", "diagram"),
        ("/ext/builds/scratch/532-t9-copy", "532-t9-copy"),
        ("/.worktrees/b1", "b1"),
    ] {
        let args = ["-c", line, "-", &lib.to_string_lossy(), tree];
        let shell = ask(Path::new("/"), "bash", &args, "").out;
        assert_eq!(shell.trim(), name, "{tree}");
        assert_eq!(karo_text::builder_pool::cache_name(Path::new(tree)), name);
    }
}

// A hook's state query through the real launcher, its binary stale (older than every source), runs that binary and builds nothing:
// the stand-in cargo is never called. With no binary at all it answers `UNBUILT` at once. The binary is `karo-gate-rest`, the area
// program the launcher runs for `lock` and `own-make`.
// Asserts TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles.
#[test]
fn a_hooks_gate_query_runs_the_stale_binary_and_builds_nothing() {
    let d = crate::tempdir::TempDir::new("ask-gate-built");
    let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../scripts/gates/karo-gate.sh")
        .canonicalize()
        .unwrap();
    let (bin, cargo, built) = (
        d.path().join("tool/karo-gate-rest"),
        d.path().join("cargo"),
        d.path().join("built"),
    );
    std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
    std::fs::write(&bin, "#!/bin/sh\necho \"ran $*\"\n").unwrap();
    std::fs::write(
        &cargo,
        format!("#!/bin/sh\necho x >> {}\n", built.display()),
    )
    .unwrap();
    for f in [&bin, &cargo] {
        std::fs::set_permissions(f, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    }
    File::options()
        .write(true)
        .open(&bin)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(86_400))
        .unwrap();
    // the seams reach the launcher, a child process, by a wrapper: `karo_text::env` is the test thread's map alone
    let wrap = stub_gate(d.path(), "wrap");
    let tree = d.path().join("wrap");
    std::fs::write(
            &wrap,
            format!(
                "unset KARO_GATE_FRESH KARO_GATE_FRESH_ALL KARO_TOOLS_DIR\nKARO_GATE_TARGET={} KARO_GATE_CARGO={} exec bash {} \"$@\"\n",
                d.path().display(),
                cargo.display(),
                launcher.display()
            ),
        )
        .unwrap();
    let said = ask_gate_built(d.path(), &tree, &["lock", "held", "/g"]);
    assert_eq!((said.code, said.out.as_str()), (0, "ran lock held /g"));
    assert!(!built.exists());
    std::fs::remove_file(&bin).unwrap();
    // with none, while a compile holds the tool profile (cargo's lock): skipped, and no build started beside it
    let held = within_by("flock", &d.path().join("tool/.cargo-lock"), 0.0)
        .unwrap()
        .unwrap();
    let none = ask_gate_built(d.path(), &tree, &["own-make", ""]);
    assert_eq!((none.code, built.exists()), (UNBUILT, false));
    assert!(none.unbuilt() && none.err.contains("a compile holds the tool profile"));
    drop(held);
}

// The real launcher over a stub cargo in `d`, which notes a build in `built`, waits for `go` and leaves the binary where the launcher
// looks for it: the launcher's wrapper, and the binary's place. The binary is `karo-gate-rest`, since `plan` is one of that area
// program's subcommands.
fn unbuilt_launcher(d: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../scripts/gates/karo-gate.sh")
        .canonicalize()
        .unwrap();
    let [bin, cargo, built, go] =
        ["tool/karo-gate-rest", "cargo", "built", "go"].map(|f| d.join(f));
    std::fs::write(
        &cargo,
        format!(
            "#!/bin/sh\necho x >> {b}\nn=0; while [ ! -e {g} ] && [ $n -lt 1000 ]; do sleep 0.005; n=$((n+1)); done\n\
             mkdir -p {t}\nprintf '#!/bin/sh\\necho \"ran $*\"\\n' > {bin}\nchmod +x {bin}\n",
            b = built.display(),
            g = go.display(),
            t = d.join("tool").display(),
            bin = bin.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let wrap = stub_gate(d, "wrap");
    std::fs::write(
        &wrap,
        format!(
            "unset KARO_GATE_FRESH KARO_GATE_FRESH_ALL KARO_TOOLS_DIR\nKARO_GATE_TARGET={} KARO_GATE_CARGO={} exec bash {} \"$@\"\n",
            d.display(),
            cargo.display(),
            launcher.display()
        ),
    )
    .unwrap();
    (wrap, bin)
}

// A hook's query through the real launcher with no binary compiles nothing in its own call: it answers `UNBUILT` at once and starts
// one detached build, which holds the launcher's lock to its end and leaves the binary where the launcher looks for it; that the
// launcher runs one that stands is the stale binary's test.
// Asserts TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles.
#[test]
fn a_hooks_gate_query_with_no_binary_skips_and_starts_one_detached_build() {
    let d = crate::tempdir::TempDir::new("ask-gate-unbuilt");
    let (wrap, bin) = unbuilt_launcher(d.path());
    let first = ask_gate(d.path(), &wrap, &["plan", "x"], "");
    assert_eq!((first.code, bin.exists()), (UNBUILT, false), "{first:?}");
    assert!(first.err.contains("started detached"), "{first:?}");
    let kick = d.path().join("tool/.gate-detached.lock");
    assert!(within_by("flock", &kick, 0.0).unwrap().is_none());
    std::fs::write(d.path().join("go"), "").unwrap();
    let start = std::time::Instant::now();
    while !(bin.exists() && within_by("flock", &kick, 0.0).unwrap().is_some()) {
        assert!(start.elapsed() < Duration::from_secs(600));
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        std::fs::read_to_string(d.path().join("built")).unwrap(),
        "x\n"
    );
    let ran = ask(d.path(), &bin.to_string_lossy(), &["plan"], "");
    assert_eq!(ran.out, "ran plan");
}

// A second query while a detached build runs starts none: its lock is held here in the build's place.
// Asserts TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles.
#[test]
fn a_hooks_gate_query_while_a_detached_build_runs_starts_none() {
    let d = crate::tempdir::TempDir::new("ask-gate-building");
    let (wrap, _) = unbuilt_launcher(d.path());
    std::fs::create_dir_all(d.path().join("tool")).unwrap();
    let kick = d.path().join("tool/.gate-detached.lock");
    let _held = within_by("flock", &kick, 0.0).unwrap().unwrap();
    // a build started here in spite of the lock would end at once
    std::fs::write(d.path().join("go"), "").unwrap();
    let tree = d.path().join("wrap");
    let said = ask_gate_within(d.path(), &tree, &["plan", "x"], Duration::from_secs(20));
    let held = said.unbuilt() && said.err.contains("a detached build of it runs");
    assert!(held, "{said:?}");
    assert!(!d.path().join("built").exists());
}

// The count against a temporary clone and its log; the refusal through the hook chain. The suite
// (`tests/hooks/test-static-runs-hooks.sh`, replayed through the shim) drives the binary on the same cases.

use std::path::Path;

use serde_json::{json, Value};

use super::{
    answer, crates_of, delta_crates, judge, order, refusal, rows, runs, stamp, Said,
    STATIC_RUNS_A_TASK,
};
use karo_event_log::guards::event_log_hooks;
use karo_hooks::protocol::{run, Answer, Event};
use karo_os::session::Session;
use karo_os::tempdir::TempDir;
use karo_os::testkit::git;

mod closing;
mod reading;

const F: &str = "451-x";

// A clone with a feature's directory, its `feature.json`, `task-starts.jsonl` holding `starts` and its log holding `lines`.
fn clone(tag: &str, starts: &[(&str, &str)], lines: &[Value]) -> TempDir {
    let d = TempDir::new(&format!("guard-static-{tag}"));
    std::fs::create_dir_all(d.join(".git/karo-events")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features").join(F)).unwrap();
    std::fs::create_dir_all(d.join(".tooling")).unwrap();
    std::fs::write(
        d.join(".tooling/feature.json"),
        format!(r#"{{"feature_directory": "specs/open/features/{F}"}}"#),
    )
    .unwrap();
    let starts: Vec<Value> = starts
        .iter()
        .map(|(task, utc)| json!({"feature": F, "task": task, "utc": utc}))
        .collect();
    std::fs::write(d.join(".git/task-starts.jsonl"), jsonl(&starts)).unwrap();
    write_log(&d, lines);
    d
}

// Lines as a JSONL file holds them, each ended.
fn jsonl(lines: &[Value]) -> String {
    lines.iter().map(|l| l.to_string() + "\n").collect()
}

fn write_log(d: &Path, lines: &[Value]) {
    std::fs::write(
        d.join(".git/karo-events").join(format!("{F}.jsonl")),
        jsonl(lines),
    )
    .unwrap();
}

// A run of `make static` by `task` at `t` that ran: its `PreToolUse` line and its `PostToolUse`.
fn ran(id: &str, t: &str, task: &str) -> [Value; 2] {
    [
        json!({"t": t, "ev": "PreToolUse", "tool": "Bash", "id": id, "make": "static", "task": task}),
        json!({"t": t, "ev": "PostToolUse", "tool": "Bash", "id": id, "make": "static", "task": task}),
    ]
}

fn end(t: &str, tasks: &[&str], landed: bool, code: i32) -> Value {
    json!({"ev": "Phase", "src": "land", "step": "end", "t": t, "code": code, "make": "land", "task": tasks[0], "tasks": tasks, "landed": landed})
}

// A call's hook input, backgrounded as a closing check must be; [`foreground`] the same call without it.
fn input(d: &Path, cmd: &str) -> Value {
    json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_use_id": "toolu_now", "cwd": d.to_string_lossy(), "tool_input": {"command": cmd, "run_in_background": true}})
}

fn foreground(d: &Path, cmd: &str) -> Value {
    let mut v = input(d, cmd);
    v["tool_input"]
        .as_object_mut()
        .unwrap()
        .remove("run_in_background");
    v
}

fn none(_: &str) -> Option<String> {
    None
}

fn guard_crate(_: &Path) -> Vec<String> {
    vec!["rust/guard".to_owned()]
}

fn said(d: &Path, cmd: &str) -> Option<Said> {
    untreed(judge(&input(d, cmd), Path::new("/"), &none, &guard_crate))
}

// A verdict with the tree it measured left out: the count's tests compare the rest.
fn untreed(said: Option<Said>) -> Option<Said> {
    said.map(|s| match s {
        Said::Refused {
            feature,
            task,
            runs,
            crates,
            ..
        } => Said::Refused {
            feature,
            task,
            runs,
            crates,
            tree: String::new(),
        },
        other => other,
    })
}

// The refusal after the task's two runs.
fn refused() -> Said {
    Said::Refused {
        feature: F.to_owned(),
        task: "T06".to_owned(),
        runs: 2,
        crates: vec!["rust/guard".to_owned()],
        tree: String::new(),
    }
}

fn two_runs() -> Vec<Value> {
    [
        ran("a", "2026-11-20T10:01:00.000Z", "T06"),
        ran("b", "2026-11-20T10:02:00.000Z", "T06"),
    ]
    .concat()
}

// Asserts STATIC_RUNS_PER_TASK.third_run_refused.
#[test]
fn the_third_run_since_the_first_start_is_refused_naming_the_crates_checks() {
    let d = clone("third", &[("T06", "2026-11-20T10:00:00Z")], &two_runs());
    assert_eq!(STATIC_RUNS_A_TASK, 2);
    assert_eq!(said(&d, "make static"), Some(refused()));
    assert_eq!(
        said(&d, "make rust-test CRATE=rust/guard && make static"),
        Some(refused())
    );
    // a dry run is no run, so none is refused past the count
    assert_eq!(said(&d, "make -n static | grep x"), None);
    let one = clone("one", &[("T06", "2026-11-20T10:00:00Z")], &two_runs()[..2]);
    assert_eq!(said(&one, "make static"), None);
    let text = refusal(
        F,
        "T06",
        2,
        &["rust/guard".to_owned(), "rust/gate/crates/land".to_owned()],
    );
    for want in [
        "T06 of 451-x has run `make static` 2 times",
        "make crate-checks CRATE=\"rust/guard rust/gate/crates/land\"\n",
        "STATIC_OK=\"<reason: 2+ words, 8+ characters>\"",
    ] {
        assert!(text.contains(want), "{want} in {text}");
    }
    assert!(refusal(F, "T06", 2, &[]).contains("changes no Rust crate"));
}

// Asserts STATIC_RUNS_PER_TASK.count_from_landing.
#[test]
fn a_landing_that_went_out_starts_the_count_again_whatever_its_exit_code() {
    for (tag, landing) in [
        ("land0", end("2026-11-20T10:03:00.000Z", &["T06"], true, 0)),
        // exit 3 with its ticks standing: the push went out, so it landed
        ("land3", end("2026-11-20T10:03:00.000Z", &["T06"], true, 3)),
        // a batch landing whose `task` is its first id: the task judged is in its `tasks`
        (
            "batch",
            end("2026-11-20T10:03:00.000Z", &["T18", "T06", "T30"], true, 0),
        ),
    ] {
        let mut lines = two_runs();
        lines.push(landing);
        let d = clone(tag, &[("T06", "2026-11-20T10:00:00Z")], &lines);
        assert_eq!(said(&d, "make static"), None, "{tag}");
        lines.extend(ran("c", "2026-11-20T10:04:00.000Z", "T06"));
        lines.extend(ran("e", "2026-11-20T10:05:00.000Z", "T06"));
        write_log(&d, &lines);
        // {tag}, two runs after
        assert_eq!(said(&d, "make static"), Some(refused()));
    }
}

// Asserts STATIC_RUNS_PER_TASK.count_from_landing.
#[test]
fn a_refused_landing_resets_nothing_whatever_its_exit_code() {
    for (tag, landing) in [
        (
            "refused1",
            end("2026-11-20T10:01:30.000Z", &["T06"], false, 1),
        ),
        (
            "refused0",
            end("2026-11-20T10:01:30.000Z", &["T06"], false, 0),
        ),
        // a landing of another task is no landing of this one
        ("other", end("2026-11-20T10:01:30.000Z", &["T07"], true, 0)),
    ] {
        let mut lines = two_runs();
        lines.insert(2, landing);
        let d = clone(tag, &[("T06", "2026-11-20T10:00:00Z")], &lines);
        assert_eq!(said(&d, "make static"), Some(refused()), "{tag}");
    }
}

// Asserts STATIC_RUNS_PER_TASK.count_from_landing.
#[test]
fn a_task_never_landed_counts_from_its_first_start_and_a_second_start_resets_nothing() {
    let mut lines = ran("old", "2026-11-20T09:59:00.000Z", "T06").to_vec();
    lines.extend(ran("a", "2026-11-20T10:01:00.000Z", "T06"));
    let d = clone("first", &[("T06", "2026-11-20T10:00:00Z")], &lines);
    // the run before the first start is not counted
    assert_eq!(said(&d, "make static"), None);
    lines.extend(ran("b", "2026-11-20T10:02:00.000Z", "T06"));
    write_log(&d, &lines);
    assert_eq!(said(&d, "make static"), Some(refused()));
    let again = clone(
        "again",
        &[
            ("T06", "2026-11-20T10:00:00Z"),
            ("T07", "2026-11-20T10:02:30Z"),
            ("T06", "2026-11-20T10:03:00Z"),
        ],
        &two_runs(),
    );
    // a second task-start resets nothing
    assert_eq!(said(&again, "make static"), Some(refused()));
    // neither a landing nor a start: every run of it counts
    assert_eq!(runs(&two_runs(), "", F, "T06", "x"), 2);
}

// Asserts STATIC_RUNS_PER_TASK.reached_runs_counted.
#[test]
fn only_the_tasks_runs_that_ran_are_counted() {
    let mut lines = ran("a", "2026-11-20T10:01:00.000Z", "T06").to_vec();
    lines.extend(ran("other", "2026-11-20T10:01:10.000Z", "T07"));
    lines.extend(
        ran("quick", "2026-11-20T10:01:20.000Z", "T06").map(|mut l| {
            l["make"] = json!("quick");
            l
        }),
    );
    // refused by another guard: a PreToolUse line and nothing after it
    lines.push(ran("refused", "2026-11-20T10:01:30.000Z", "T06")[0].clone());
    // the call being judged, were it logged with a result
    lines.extend(ran("toolu_now", "2026-11-20T10:01:40.000Z", "T06"));
    let d = clone("only", &[("T06", "2026-11-20T10:00:00Z")], &lines);
    assert_eq!(said(&d, "make static"), None);
    // a run named after another target counts; so does one whose result is a failure
    lines.extend(ran("both", "2026-11-20T10:02:00.000Z", "T06").map(|mut l| {
        l["make"] = json!("rust-test");
        l["makes"] = json!(["rust-test", "static"]);
        l
    }));
    write_log(&d, &lines);
    assert_eq!(said(&d, "make static"), Some(refused()));
    let mut failed = ran("a", "2026-11-20T10:01:00.000Z", "T06").to_vec();
    failed.extend(ran("f", "2026-11-20T10:02:00.000Z", "T06"));
    failed[3]["ev"] = json!("PostToolUseFailure");
    assert_eq!(runs(&failed, "", F, "T06", "x"), 2);
}

// The writer's half: a call running more than one target lists them all, so a `make static` after another target is counted.
// Asserts STATIC_RUNS_PER_TASK.reached_runs_counted.
#[test]
fn the_log_line_of_a_call_running_several_targets_lists_them_all() {
    let line = |cmd: &str| {
        event_log_hooks::line(
            &json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": cmd}}),
            "T",
        )
    };
    let both = line("make rust-test CRATE=rust/guard && make static && make static");
    assert_eq!(both["make"], json!("rust-test"));
    assert_eq!(both["makes"], json!(["rust-test", "static"]));
    assert!(line("make static").get("makes").is_none());
    assert!(line("ls").get("makes").is_none());
}

// Asserts STATIC_RUNS_PER_TASK.count_from_landing.
#[test]
fn a_start_and_a_line_are_compared_as_times() {
    assert_eq!(stamp("2026-11-20T10:00:00Z"), "2026-11-20T10:00:00.000Z");
    assert_eq!(
        stamp("2026-11-20T10:00:00.500Z"),
        "2026-11-20T10:00:00.500Z"
    );
    // a run in the start's own second counts, though `.` sorts before `Z` as text
    let lines = [
        ran("a", "2026-11-20T10:00:00.000Z", "T06"),
        ran("b", "2026-11-20T10:00:00.400Z", "T06"),
    ]
    .concat();
    let starts = format!(
        "{}\n",
        json!({"feature": F, "task": "T06", "utc": "2026-11-20T10:00:00Z"})
    );
    assert_eq!(runs(&lines, &starts, F, "T06", "x"), 2);
}

// Asserts STATIC_RUNS_PER_TASK.third_run_refused.
#[test]
fn the_escape_passes_with_a_reason_and_is_refused_without_one() {
    let d = clone("escape", &[("T06", "2026-11-20T10:00:00Z")], &two_runs());
    assert_eq!(
        said(&d, "STATIC_OK=\"the landing gate needs it\" make static"),
        Some(Said::Escaped("the landing gate needs it".to_owned()))
    );
    assert!(
        matches!(said(&d, "make static STATIC_OK"), Some(Said::NoReason(t)) if t.contains("STATIC_OK with no reason"))
    );
}

// Asserts STATIC_RUNS_PER_TASK.whole_task_counted.
#[test]
fn a_call_that_runs_no_static_is_not_read_and_one_with_no_task_passes_recorded() {
    let d = clone("mention", &[("T06", "2026-11-20T10:00:00Z")], &two_runs());
    for cmd in [
        "grep static Makefile",
        "echo 'make static'",
        "make quick",
        "make rust-test CRATE=rust/static",
    ] {
        assert_eq!(said(&d, cmd), None, "{cmd}");
    }
    let bare = clone("notask", &[], &two_runs());
    assert_eq!(said(&bare, "make static"), Some(Said::NoTask));
    // no clone
    assert_eq!(
        judge(
            &input(Path::new("/"), "make static"),
            Path::new("/"),
            &none,
            &guard_crate
        ),
        None
    );
}

// Asserts STATIC_RUNS_PER_TASK.whole_task_counted.
#[test]
fn a_builder_and_the_main_session_share_the_count_by_task() {
    // one run by the main session (a fallback line) and one by the task's builder
    let mut lines = ran("main", "2026-11-20T10:01:00.000Z", "T06").to_vec();
    lines[0]["fallback"] = json!(true);
    lines.extend(
        ran("builder", "2026-11-20T10:02:00.000Z", "T06").map(|mut l| {
            l["by"] = json!("abc");
            l
        }),
    );
    let d = clone("shared", &[("T06", "2026-11-20T10:00:00Z")], &lines);
    // the main session's call
    assert_eq!(said(&d, "make static"), Some(refused()));
    std::fs::create_dir_all(d.join("s/subagents")).unwrap();
    std::fs::write(
        d.join("s/subagents/agent-abc.meta.json"),
        r#"{"description": "451 T06: the builder"}"#,
    )
    .unwrap();
    let mut builder = input(&d, "make static");
    builder["agent_id"] = json!("abc");
    builder["transcript_path"] = json!(d.join("s.jsonl").to_string_lossy());
    // the builder's call
    assert_eq!(
        untreed(judge(&builder, Path::new("/"), &none, &guard_crate)),
        Some(refused())
    );
}

// Asserts STATIC_RUNS_PER_TASK.third_run_refused.
#[test]
fn the_crates_are_the_packages_above_the_deltas_rust_files() {
    let d = TempDir::new("guard-static-crates");
    std::fs::create_dir_all(d.join("rust/a/src")).unwrap();
    std::fs::create_dir_all(d.join("rust/b/src")).unwrap();
    std::fs::write(d.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    std::fs::write(d.join("rust/a/Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
    std::fs::write(d.join("rust/b/Cargo.toml"), "[package]\nname = \"b\"\n").unwrap();
    std::fs::write(d.join("rust/b/src/lib.rs"), "").unwrap();
    std::fs::write(d.join("docs.md"), "").unwrap();
    let paths = [
        "rust/a/src/x.rs",
        "rust/Cargo.toml",
        "docs.md",
        "rust/a/Cargo.toml",
    ];
    assert_eq!(crates_of(&d, paths.into_iter()), ["rust/a"]);
    let git = |args: &[&str]| assert!(git::run(&d.to_string_lossy(), args).ok(), "{args:?}");
    git(&["init", "-q"]);
    git(&["add", "rust/Cargo.toml", "rust/b", "docs.md"]);
    git(&["commit", "-qm", "base"]);
    // no origin/main: the untracked files alone
    assert_eq!(delta_crates(&d), ["rust/a"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(d.join("rust/b/src/lib.rs"), "// changed\n").unwrap();
    assert_eq!(delta_crates(&d), ["rust/a", "rust/b"]);
}

// The whole chain: the event log writes the call's own line before this guard reads, and that line is not a run; the crate-scoped
// checks the refusal names pass every guard that reads a Bash command.
// Asserts STATIC_RUNS_PER_TASK.reached_runs_counted.
#[test]
fn through_the_chain_the_calls_own_line_is_no_run_and_the_named_checks_pass() {
    karo_os::log::quiet();
    let d = clone(
        "chain",
        &[("T06", "2026-11-20T10:00:00Z")],
        &two_runs()[..2],
    );
    // the event log's line written first, then this guard's answer - each with no environment of the process's, which a session's
    // exported `KARO_FEATURE_DIRECTORY` or `KARO_EVENTS_DIR` would otherwise turn
    let call = |dir: &Path, cmd: &str, id: &str| {
        let mut e = Event {
            name: "PreToolUse".to_owned(),
            input: input(dir, cmd),
        };
        e.input["tool_use_id"] = json!(id);
        let stamp = event_log_hooks::now_stamp(std::time::SystemTime::now());
        event_log_hooks::append(&e.input, &stamp, Path::new("/"), &none);
        answer(&e, &Session::from_input(&e.input), Path::new("/"), &none)
    };
    // a refusal is one `Refuse` answer; its text read through the answers' printed form
    let refused_with = |answers: &[Answer]| {
        assert!(matches!(answers, [Answer::Refuse(_)]));
        format!("{answers:?}")
    };
    // a passed call, backgrounded, says nothing
    let passed = |answers: &[Answer]| answers.is_empty();
    // one run, and the call's own line, which the event log has just written
    assert!(passed(&call(&d, "make static", "toolu_x")));
    let own =
        std::fs::read_to_string(d.join(".git/karo-events").join(format!("{F}.jsonl"))).unwrap();
    assert!(own.contains("toolu_x"));
    write_log(&d, &two_runs());
    assert!(
        refused_with(&call(&d, "make static", "toolu_y")).contains("has run `make static` 2 times")
    );
    assert!(passed(&call(
        &d,
        "STATIC_OK=\"the gate needs it now\" make static",
        "toolu_z"
    )));
    assert!(refused_with(&call(&d, "make static STATIC_OK", "toolu_w"))
        .contains("STATIC_OK with no reason"));
    let bare = clone("chain-notask", &[], &[]);
    assert!(passed(&call(&bare, "make static", "toolu_v")));
    // the hook's own entry, the process's environment read: a clone with no task start passes whatever the session exports
    let mut e = Event {
        name: "PreToolUse".to_owned(),
        input: input(&bare, "make static"),
    };
    assert_eq!(run(&mut e, &[super::GUARD]).code, 0);
    let bash = [
        crate::guards::gate_hooks::GUARD,
        karo_guard_run_state::guards::measure_hooks::GUARD,
        crate::guards::no_poll_hooks::GUARD,
        crate::guards::make_only_hooks::GUARD,
        crate::guards::shell_check_hooks::GUARD,
    ];
    let text = refusal(
        F,
        "T06",
        2,
        &["rust/guard".to_owned(), "rust/phases".to_owned()],
    );
    let named: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("make crate-checks"))
        .collect();
    assert_eq!(named.len(), 1, "one scoped command: {text}");
    for cmd in named {
        let mut e = Event {
            name: "PreToolUse".to_owned(),
            input: input(&d, cmd),
        };
        let reply = run(&mut e, &bash);
        assert_eq!(reply.code, 0, "{cmd}: {}", reply.stderr);
    }
}

// The crates are those of the tree the command's `make` runs in. A builder's call is filed in the session's clone while its `cd
// <worktree> && make static` runs in its worktree, so the clone's delta would say "changes no Rust crate" of a worktree whose crates
// were edited. A call that names no other tree keeps the clone's.
// Asserts STATIC_RUNS_PER_TASK.third_run_refused.
#[test]
fn the_crates_are_those_of_the_tree_the_make_runs_in() {
    let d = clone("worktree", &[("T06", "2026-11-20T10:00:00Z")], &two_runs());
    let w = TempDir::new("guard-static-worktree-tree");
    std::fs::create_dir_all(w.join("rust/a/src")).unwrap();
    std::fs::write(w.join("rust/a/Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
    std::fs::write(w.join("rust/a/src/lib.rs"), "// uncommitted\n").unwrap();
    git::run(&w.to_string_lossy(), &["init", "-q"]);
    let top = std::fs::canonicalize(w.path()).unwrap();
    let ask = |cmd: &str| judge(&input(&d, cmd), Path::new("/"), &none, &delta_crates);
    let in_tree = |crates: &[&str], tree: &Path| {
        Some(Said::Refused {
            feature: F.to_owned(),
            task: "T06".to_owned(),
            runs: 2,
            crates: crates.iter().map(|c| (*c).to_owned()).collect(),
            tree: tree.to_string_lossy().into_owned(),
        })
    };
    for cmd in [
        format!("cd {} && make static", w.display()),
        format!("make -C {} static", w.display()),
        format!("cd {} && make -C rust/a static", w.display()),
        format!(
            "cd {}/rust/a && A=1 timeout 900 /usr/bin/make closing-checks T=T06",
            w.display()
        ),
    ] {
        assert_eq!(ask(&cmd), in_tree(&["rust/a"], &top), "{cmd}");
    }
    // no other tree named, or a directory in no tree: the clone the call is filed in
    let clone_top = std::fs::canonicalize(d.path()).unwrap();
    for cmd in [
        "make static".to_owned(),
        "cd /proc && make static".to_owned(),
    ] {
        assert_eq!(ask(&cmd), in_tree(&[], &clone_top), "{cmd}");
    }
    // the refusal says what it measured where it found no crate
    let text = refusal(F, "T06", 2, &[]);
    let want = "make quick   (this tree changes no Rust crate)";
    assert!(text.contains(want), "{text}");
}

// An unstart resets no count. A task undone by `make task-unstart`, with nothing started after it, leaves the call with no task; but
// the runs a task made since its last landing are counted whatever unstarts lie between: after a start, two runs, an unstart and a new
// start, the next run is still the third.
// Asserts STATIC_RUNS_PER_TASK.count_from_landing.
#[test]
fn an_unstart_and_a_new_start_restart_no_count() {
    let d = clone("undone", &[("T06", "2026-11-20T10:00:00Z")], &two_runs());
    assert_eq!(said(&d, "make static"), Some(refused()));
    let rows = [
        json!({"feature": F, "task": "T06", "utc": "2026-11-20T10:00:00Z"}),
        json!({"unstart": {"feature": F, "task": "T06"}, "tree": "/t", "utc": "2026-11-20T10:02:30Z"}),
        json!({"feature": F, "task": "T06", "utc": "2026-11-20T10:03:00Z"}),
    ];
    // unstarted and not started again: the tree has no task, so no count and no closing order is owed of it
    std::fs::write(d.join(".git/task-starts.jsonl"), jsonl(&rows[..2])).unwrap();
    assert_eq!(said(&d, "make static"), Some(Said::NoTask));
    // started again: the two runs under the undone start are still its runs
    std::fs::write(d.join(".git/task-starts.jsonl"), jsonl(&rows)).unwrap();
    assert_eq!(said(&d, "make static"), Some(refused()));
    // and a landing between resets it
    let mut landed = two_runs();
    landed.push(end("2026-11-20T10:02:10.000Z", &["T06"], true, 0));
    write_log(&d, &landed);
    assert_eq!(said(&d, "make static"), None);
}

// The lane runner's headless builder - no `agent_id`, the lane's marker on its process, the `BUILDER-BRIEF` marker in its session
// transcript's first prompt - is a builder here as a dispatched one is: its foreground check past the review tier `builder` is not
// refused, and its `make decide` is told the first tier's run, not the main session's closing run. Without the lane's marker the same
// session is the main session's.
// Asserts STATIC_RUNS_PER_TASK.foreground_closing_refused.
// Asserts STATIC_RUNS_PER_TASK.closing_order_told.
#[test]
fn through_the_guard_the_lane_runners_headless_builder_is_a_builder() {
    karo_os::log::quiet();
    let d = clone("headless", &[("T06", "2026-11-20T10:00:00Z")], &[]);
    let brief = format!(
        "BUILDER-BRIEF 451 T06 KIND=fixup JOBS=1 TREE={}\nSTOP POINT (fixup)",
        d.display()
    );
    let rows = [
        json!({"type": "queue-operation", "operation": "enqueue"}),
        json!({"type": "user", "message": {"role": "user", "content": brief}}),
    ];
    std::fs::write(d.join("s.jsonl"), jsonl(&rows)).unwrap();
    let path = d.join("rust/guard/src/x.rs").to_string_lossy().into_owned();
    write_log(
        &d,
        &[
            json!({"t": "2026-11-20T10:01:00.000Z", "ev": "PostToolUse", "tool": "Edit", "id": "e1", "sid": "h1", "path": path}),
        ],
    );
    let lane = |k: &str| (k == "KARO_LANE_AGENT").then(|| "lane-9".to_owned());
    let at = |mut v: Value, env: &dyn Fn(&str) -> Option<String>| {
        v["session_id"] = json!("h1");
        v["transcript_path"] = json!(d.join("s.jsonl").to_string_lossy());
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: v,
        };
        answer(&e, &Session::from_input(&e.input), Path::new("/"), env)
    };
    // its foreground check in a tree past the review tier `builder` (the default) passes; the main session's is refused
    assert!(at(foreground(&d, "make static"), &lane).is_empty());
    let main = at(foreground(&d, "make static"), &none);
    let refused = main.iter().any(|a| matches!(a, Answer::Refuse(_)));
    assert!(refused, "{main:?}");
    // its decide is told the first tier's run in the foreground, the main session the closing run
    let got = at(input(&d, "make decide F=451 T=T06"), &lane);
    let first =
        matches!(got.as_slice(), [Answer::Notice(n)] if n.contains("make builder-checks CRATE="));
    assert!(first, "{got:?}");
    let main = at(input(&d, "make decide F=451 T=T06"), &none);
    let closing = matches!(main.as_slice(), [Answer::Notice(n)] if !n.contains("builder-checks"));
    assert!(closing, "{main:?}");
}

// The delta on the real git, whose work-tree diff writes a stale index back.
mod e2e {
    use super::delta_crates;
    use karo_os::tempdir::TempDir;

    // An entry whose stat data alone is stale: the delta's read leaves the tree's index as it was.
    #[test]
    fn the_delta_s_read_leaves_a_stale_index_as_it_was() {
        let d = TempDir::new("guard-static-index");
        std::fs::write(d.join("docs.md"), "").unwrap();
        let git = |args: &[&str]| assert!(karo_os::tool::ask(&d, "git", args, "").ok(), "{args:?}");
        git(&["init", "-q"]);
        git(&["add", "docs.md"]);
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        git(&[&who[..], &["commit", "-qm", "base"]].concat());
        git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        karo_os::tool::stale(&d.join("docs.md"));
        let index = || std::fs::read(d.join(".git/index")).unwrap();
        let before = index();
        assert_eq!(delta_crates(&d), Vec::<String>::new());
        assert!(index() == before, "the delta's read rewrote the index");
    }
}

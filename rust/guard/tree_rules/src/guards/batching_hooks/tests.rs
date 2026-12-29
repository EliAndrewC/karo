// The guard on a clock of its own; `tests/hooks/test-batching-hooks.sh` drives the hook itself.

use std::path::Path;

use serde_json::{json, Value};

use super::{decide, judge, Config, GUARD};
use karo_hooks::protocol::{run, Answer, Event};
use karo_os::session::Session;

fn dir(tag: &str) -> karo_os::tempdir::TempDir {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-batching-{tag}"));
    d
}

fn config(d: &Path, now_ms: u64) -> Config {
    let path = d.to_string_lossy().into_owned();
    Config::from_env(&|k| (k == "BATCH_STATE_DIR").then(|| path.clone()), now_ms)
}

fn fire(d: &Path, name: &str, input: &Value, at: u64) -> Vec<Answer> {
    let e = Event {
        name: name.to_owned(),
        input: input.clone(),
    };
    judge(&e, &Session::from_input(&e.input), &config(d, at))
}

fn read() -> Value {
    json!({"session_id": "s", "tool_name": "Read", "tool_input": {"file_path": "/a.md"}})
}

// A serial turn at `at`: a pre, then a post a moment later; what both said.
fn turn(d: &Path, input: &Value, at: u64) -> Vec<Answer> {
    let mut got = fire(d, "PreToolUse", input, at);
    got.extend(fire(d, "PostToolUse", input, at + 5));
    got
}

fn history(d: &Path) -> String {
    let said = format!("{:?}", fire(d, "status", &read(), 0));
    said.split_whitespace()
        .find_map(|w| w.strip_prefix("history="))
        .unwrap_or("")
        .to_owned()
}

fn refused(got: &[Answer]) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains("BLOCKED (batching)"))
}

fn noticed(got: &[Answer]) -> bool {
    matches!(got, [Answer::Notice(t)] if t.contains("BATCHING NOTICE"))
}

// Asserts TOOL_CALLS_BATCHED.run_refused.
// Asserts TOOL_CALLS_BATCHED.notice_first.
// Asserts TOOL_CALLS_BATCHED.bar_rearmed.
#[test]
fn a_run_of_bare_reads_is_noticed_then_refused_and_the_window_clears() {
    let d = dir("run");
    assert!(turn(&d, &read(), 10_000).is_empty());
    assert!(turn(&d, &read(), 20_000).is_empty());
    assert!(noticed(&turn(&d, &read(), 30_000)));
    assert_eq!(history(&d), "111");
    assert!(refused(&fire(&d, "PreToolUse", &read(), 40_000)));
    assert_eq!(history(&d), "");
}

// Would catch the notice said at the call, before the turn's other calls are seen: a batch's first call carried it (S1306).
// Asserts TOOL_CALLS_BATCHED.notice_first.
#[test]
fn a_batch_carries_no_notice_and_a_single_call_has_it_with_its_result() {
    let d = dir("batch-notice");
    turn(&d, &read(), 10_000);
    turn(&d, &read(), 20_000);
    let grep = json!({"session_id": "s", "tool_name": "Grep"});
    for (name, input, at) in [
        ("PreToolUse", &read(), 30_000),
        ("PreToolUse", &grep, 30_100),
        ("PostToolUse", &read(), 30_150),
        ("PostToolUse", &grep, 30_200),
    ] {
        assert!(fire(&d, name, input, at).is_empty(), "{name} at {at}");
    }
    assert_eq!(history(&d), "110");
    assert!(fire(&d, "PreToolUse", &read(), 40_000).is_empty());
    assert!(noticed(&fire(&d, "PostToolUse", &read(), 40_005)));
}

// Would catch a session refused with no warning because the call before was one that failed, which has no `PostToolUse`.
// Asserts TOOL_CALLS_BATCHED.notice_first.
#[test]
fn a_failed_single_call_carries_the_notice_and_counts_as_no_bare_read() {
    let d = dir("failed");
    assert!(fire(&d, "PostToolUseFailure", &read(), 5_000).is_empty());
    turn(&d, &read(), 10_000);
    turn(&d, &read(), 20_000);
    assert!(fire(&d, "PreToolUse", &read(), 30_000).is_empty());
    assert!(noticed(&fire(&d, "PostToolUseFailure", &read(), 30_005)));
    assert_eq!(history(&d), "110");
}

// Asserts TOOL_CALLS_BATCHED.bare_read_counted.
#[test]
fn what_is_not_a_bare_read_does_not_count() {
    let d = dir("shapes");
    let bash =
        |cmd: &str| json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": cmd}});
    turn(
        &d,
        &json!({"session_id": "s", "tool_name": "Read", "tool_input": {"file_path": "/x/CROP.PNG"}}),
        10_000,
    );
    turn(&d, &bash("grep a b; grep c d"), 20_000);
    turn(
        &d,
        &json!({"session_id": "s", "tool_name": "Edit", "tool_input": {"file_path": "x"}}),
        30_000,
    );
    turn(
        &d,
        &json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": "ls", "run_in_background": true}}),
        40_000,
    );
    assert_eq!(history(&d), "0000");
    turn(&d, &bash("grep a b"), 50_000);
    turn(&d, &json!({"session_id": "s", "tool_name": "Grep"}), 60_000);
    turn(&d, &json!({"session_id": "s", "tool_name": "Glob"}), 70_000);
    assert_eq!(history(&d), "000111");
}

// Asserts TOOL_CALLS_BATCHED.bare_read_counted.
#[test]
fn a_batched_or_a_slow_turn_is_one_zero() {
    let d = dir("batched");
    fire(&d, "PreToolUse", &read(), 10_000);
    fire(&d, "PreToolUse", &read(), 10_100);
    fire(&d, "PostToolUse", &read(), 10_150);
    fire(&d, "PostToolUse", &read(), 10_200);
    assert_eq!(history(&d), "0");
    fire(&d, "PreToolUse", &read(), 20_000);
    fire(&d, "PostToolUse", &read(), 25_000);
    assert_eq!(history(&d), "00");
}

// Asserts TOOL_CALLS_BATCHED.bar_rearmed.
#[test]
fn the_bar_doubles_after_a_refusal_and_decays_as_turns_batch() {
    let d = dir("backoff");
    for i in 1..=4 {
        turn(&d, &read(), i * 10_000);
    }
    let state = d.join("s.state3");
    assert!(std::fs::read_to_string(&state).unwrap().contains(" 6 "));
    fire(&d, "PreToolUse", &read(), 50_000);
    fire(&d, "PostToolUse", &read(), 58_000);
    assert!(std::fs::read_to_string(&state).unwrap().contains(" 5 "));
}

// Asserts TOOL_CALLS_BATCHED.run_refused.
#[test]
fn the_window_keeps_its_length_and_a_stray_state_is_harmless() {
    let d = dir("window");
    for i in 1..=9 {
        let input =
            json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": "make x"}});
        turn(&d, &input, i * 10_000);
    }
    assert_eq!(history(&d), "000000");
    std::fs::write(d.join("s.state3"), "x y z 1a0b\n").unwrap();
    assert_eq!(history(&d), "10");
    std::fs::write(d.join("s.state3"), "5 1 1 111\n").unwrap();
    assert!(refused(&fire(&d, "PreToolUse", &read(), 20_000)));
}

#[test]
fn the_state_directory_has_a_default() {
    assert_eq!(
        Config::from_env(&|_| None, 0).dir,
        Path::new("/tmp/claude-batching")
    );
}

// The suite's clock: a file of milliseconds, read only beside a fixture's state directory; anything else is the wall clock.
#[test]
fn a_fixture_s_clock_file_is_its_time_and_nothing_else_s() {
    let d = dir("clock");
    let clock = d.join("clock");
    std::fs::write(&clock, "1234\n").unwrap();
    let with = |file: &Path| {
        let (state, file) = (d.display().to_string(), file.display().to_string());
        move |k: &str| match k {
            "BATCH_STATE_DIR" => Some(state.clone()),
            "BATCH_CLOCK" => Some(file.clone()),
            _ => None,
        }
    };
    assert_eq!(Config::from_env(&with(&clock), 9).now_ms, 1234);
    // no state directory: a session's hook, the wall clock
    let named = clock.display().to_string();
    let session = |k: &str| (k == "BATCH_CLOCK").then_some(named.clone());
    assert_eq!(Config::from_env(&session, 9).now_ms, 9);
    // a clock file missing or not a number: the wall clock
    assert_eq!(Config::from_env(&with(&d.join("none")), 9).now_ms, 9);
    std::fs::write(&clock, "soon").unwrap();
    assert_eq!(Config::from_env(&with(&clock), 9).now_ms, 9);
}

// Asserts TOOL_CALLS_BATCHED.window_per_session.
#[test]
fn each_session_keeps_its_own_window() {
    let d = dir("sessions");
    turn(&d, &read(), 10_000);
    let other = json!({"tool_name": "Read"});
    let e = Event {
        name: "status".to_owned(),
        input: other.clone(),
    };
    let got = judge(&e, &Session::from_input(&e.input), &config(&d, 0));
    assert!(
        matches!(&got[..], [Answer::Print(t)] if t.contains("tool=Read history= ") && t.contains("nosession.state3"))
    );
    let bare = Event {
        name: "status".to_owned(),
        input: json!({"session_id": "a/b"}),
    };
    let got = judge(&bare, &Session::from_input(&bare.input), &config(&d, 0));
    assert!(
        matches!(&got[..], [Answer::Print(t)] if t.contains("tool=unknown") && t.contains("a_b.state3"))
    );
    // the test thread's own environment: the process's, set here, would stay set for every later batching test
    karo_text::env::set("BATCH_THRESHOLD", "3");
    karo_text::env::set("BATCH_STATE_DIR", d.join("real"));
    let real = Event {
        name: "status".to_owned(),
        input: json!({}),
    };
    assert_eq!(decide(&real, &Session::from_input(&real.input)).len(), 1);
}

// Would catch an agent refused for the reads of its session or of another agent, and two agents' calls within 3 s taken for one
// batched turn.
// Asserts TOOL_CALLS_BATCHED.window_per_session.
#[test]
fn each_agent_of_a_session_keeps_a_window_of_its_own() {
    let d = dir("agents");
    let of = |agent: &str| {
        let mut input = read();
        input["agent_id"] = json!(agent);
        input
    };
    for i in 1..=3 {
        turn(&d, &read(), i * 10_000);
    }
    // at the session's bar, an agent's first read passes with no notice, and so does another's a moment later
    assert!(fire(&d, "PreToolUse", &of("a1"), 40_000).is_empty());
    assert!(fire(&d, "PreToolUse", &of("a2"), 40_100).is_empty());
    fire(&d, "PostToolUse", &of("a1"), 40_200);
    fire(&d, "PostToolUse", &of("a2"), 40_300);
    // each is a turn of one bare read, not a batch of two
    for agent in ["a1", "a2"] {
        let said = format!("{:?}", fire(&d, "status", &of(agent), 0));
        assert!(said.contains(" history=1 "), "{said}");
    }
    // the session's own window is as it was, and an agent's own run is refused still
    assert_eq!(history(&d), "111");
    turn(&d, &of("a1"), 50_000);
    turn(&d, &of("a1"), 60_000);
    assert!(refused(&fire(&d, "PreToolUse", &of("a1"), 70_000)));
    assert!(refused(&fire(&d, "PreToolUse", &read(), 70_100)));
}

// Would catch the guard never called for a tool that is no lookup: a turn of an Edit or a WebFetch that does not age the window, and a
// Read sent beside one still counted as bare. `run` asks the guard's matcher, which `judge` does not.
// Asserts TOOL_CALLS_BATCHED.bare_read_counted.
// Asserts TOOL_CALLS_BATCHED.bar_rearmed.
#[test]
fn a_turn_of_any_other_tool_ages_the_window_and_lowers_the_bar() {
    let d = dir("others");
    let clock = d.join("clock");
    karo_text::env::set("BATCH_STATE_DIR", d.display().to_string());
    karo_text::env::set("BATCH_CLOCK", clock.display().to_string());
    let hook = |name: &str, tool: &str, at: u64| {
        std::fs::write(&clock, at.to_string()).unwrap();
        let mut e = Event {
            name: name.to_owned(),
            input: json!({"session_id": "s", "tool_name": tool, "tool_input": {}}),
        };
        run(&mut e, &[GUARD]).code
    };
    let state = || std::fs::read_to_string(d.join("s.state3")).unwrap();
    // three bare reads, the bar at 6 after an earlier refusal
    std::fs::write(d.join("s.state3"), "1 1 6 111\n").unwrap();
    for (i, tool) in ["Edit", "WebFetch", "Agent", "Write"]
        .into_iter()
        .enumerate()
    {
        let at = 10_000 * (i as u64 + 1);
        assert_eq!(hook("PreToolUse", tool, at), 0);
        assert_eq!(hook("PostToolUse", tool, at + 5), 0);
    }
    let line = state();
    let words: Vec<&str> = line.split_whitespace().collect();
    assert_eq!(words[2..4], ["3", "110000"]);
    // a read whose message holds an edit too is a batch, whichever of the two came back first
    hook("PreToolUse", "Read", 50_000);
    hook("PostToolUse", "Read", 50_005);
    hook("PreToolUse", "Edit", 50_010);
    hook("PostToolUse", "Edit", 50_015);
    assert_eq!(state().split_whitespace().nth(3), Some("100000"));
    // and so where the edit fails, with no result of its own to say it was there
    hook("PreToolUse", "Read", 60_000);
    hook("PostToolUse", "Read", 60_005);
    hook("PreToolUse", "Edit", 60_010);
    hook("PostToolUseFailure", "Edit", 60_015);
    assert_eq!(state().split_whitespace().nth(3), Some("000000"));
}

// The wait for a moved call's end: what ends it, what does not, and which calls it is for.

use std::io::Write as _;
use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use super::super::judge;
use super::super::kept::{file, waits_on};
use super::super::tests::{call, told, world};
use super::{came, waited, Came};
use karo_hooks::protocol::Event;
use karo_os::session::Session;

// The record of a message of the session's that sends the call `id`.
fn sent(id: &str) -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "text"}, {"type": "tool_use", "id": id}]}})
}

fn queued(words: &str) -> Value {
    json!({"type": "queue-operation", "operation": "enqueue", "content": words})
}

// The notice of the end of the call `id`.
fn end(id: &str) -> Value {
    queued(&format!("<task-notification>\n<task-id>b1</task-id>\n<tool-use-id>{id}</tool-use-id>\n<status>completed</status>"))
}

fn put(at: &Path, records: &[Value]) {
    let lines: Vec<String> = records.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(at, lines.concat()).unwrap();
}

// The input after the call `c1` of `cmd`, moved at its timeout, in the session whose transcript is at `at`.
fn moved(at: &Path, cmd: &str) -> Value {
    let mut input = call(&json!({"command": cmd, "timeout": 5_000}));
    input["tool_use_id"] = json!("c1");
    input["transcript_path"] = json!(at);
    input["tool_response"] = json!({"backgroundTaskId": "b1", "timedOutAfterMs": 5_000});
    input
}

// Would catch a wait that the GM's message does not end, one ended by another job's end or by what came before the call, and one held on a
// transcript that nobody can read.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn the_call_s_own_end_or_a_message_ends_the_wait() {
    let (dir, _) = world("ending-came");
    let at = dir.path().join("t.jsonl");
    let input = moved(&at, "bash /x/a.sh");
    assert_eq!(came(&input), Came::Word);
    // a message with a picture alone, or another session's, may stand with no words
    let bare = json!({"type": "queue-operation", "operation": "enqueue"});
    let taken = json!({"type": "queue-operation", "operation": "dequeue"});
    for (after, want) in [
        (vec![], Came::Nothing),
        (vec![taken, sent("c2")], Came::Nothing),
        (vec![end("c2")], Came::Nothing),
        (vec![end("c1"), end("c2")], Came::End),
        (vec![queued("How is it going?"), end("c2")], Came::Word),
        (vec![bare], Came::Word),
    ] {
        let mut records = vec![queued("an earlier word"), sent("c1")];
        records.extend(after);
        put(&at, &records);
        assert_eq!(came(&input), want, "{records:?}");
    }
    let mut unnamed = input;
    unnamed["tool_use_id"] = json!("");
    assert_eq!(came(&unnamed), Came::Word);
}

// Would catch a wait that looks once alone, and one that outlasts its bound.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn an_end_that_comes_while_it_waits_is_seen() {
    let (dir, _) = world("ending-waited");
    let at = dir.path().join("t.jsonl");
    put(&at, &[sent("c1")]);
    let input = moved(&at, "bash /x/a.sh");
    let every = Duration::from_millis(1);
    assert!(!waited(&input, (Duration::from_millis(2), every)));
    let mut open = std::fs::OpenOptions::new().append(true).open(&at).unwrap();
    let later = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(4));
        writeln!(open, "{}", end("c1")).unwrap();
    });
    assert!(waited(&input, (Duration::from_secs(60), every)));
    later.join().unwrap();
}

// A call that ended in its turn is no job; one that a message cut short is. Would catch a further job refused for a call that woke nobody.
// Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
#[test]
fn a_moved_call_that_ends_in_its_turn_is_no_job() {
    let (dir, clone) = world("ending-job");
    let at = dir.path().join("t.jsonl");
    let counted = |last: Value| {
        put(&at, &[sent("c1"), last]);
        let name = "PostToolUse".to_owned();
        let input = moved(&at, "bash /x/a.sh");
        let e = Event { name, input };
        assert!(told(&judge(&e, &Session::from_input(&e.input), Some(&clone))).is_none());
        file(&clone.join(".git")).exists()
    };
    assert!(!counted(end("c1")));
    assert!(counted(queued("How is it going?")));
}

// Would catch the turn held on a call the session sent to the background to go on beside, and on a wait for a condition.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn only_a_call_moved_at_its_timeout_is_waited_for() {
    let at = Path::new("/x/t.jsonl");
    assert!(waits_on(&moved(at, "make goals")));
    assert!(!waits_on(&moved(at, "make wait-for COND=x")));
    let mut sent_there = moved(at, "make goals");
    sent_there["tool_response"] = json!({"backgroundTaskId": "b1"});
    assert!(!waits_on(&sent_there));
}

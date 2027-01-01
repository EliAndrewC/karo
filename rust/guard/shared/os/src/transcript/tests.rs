use serde_json::json;

use super::{gm_messages, norm};

fn lines(records: &[serde_json::Value]) -> String {
    records
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
        + "\nnot json\n"
}

#[test]
fn norm_straightens_quotes_and_collapses_space() {
    assert_eq!(
        norm("  \u{201c}it\u{2019}s\u{201d}\n\tfine "),
        "\"it's\" fine"
    );
}

#[test]
fn typed_prompts_count_and_the_harnesses_do_not() {
    let t = lines(&[
        json!({"type": "user", "message": {"content": "a  typed\nprompt"}}),
        json!({"type": "user", "isMeta": true, "message": {"content": "meta"}}),
        json!({"type": "user", "origin": {"kind": "task-notification"}, "message": {"content": "notified"}}),
        json!({"type": "user", "origin": {"kind": "human"}, "message": {"content": "human"}}),
        json!({"type": "user", "promptSource": "typed", "message": {"content": "sourced"}}),
        json!({"type": "user", "promptSource": "sdk", "message": {"content": "sdk-sourced"}}),
        json!({"type": "user", "entrypoint": "sdk-cli", "message": {"content": "sdk"}}),
        json!({"type": "summary"}),
        json!({"type": "user", "isCompactSummary": [1], "message": {"content": "summary"}}),
    ]);
    assert_eq!(gm_messages(&t), ["a typed prompt", "human", "sourced"]);
}

#[test]
fn queued_messages_from_the_gm_count() {
    let t = lines(&[
        json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "human"}, "prompt": "while working"}}),
        json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "human"}, "isMeta": true, "prompt": "meta"}}),
        json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "peer"}, "prompt": "peer"}}),
        json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "human"}, "prompt": 3}}),
        json!({"type": "attachment", "attachment": {"type": "other"}}),
    ]);
    assert_eq!(gm_messages(&t), ["while working"]);
}

#[test]
fn answers_to_asked_questions_count_and_declines_do_not() {
    let ask = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "AskUserQuestion", "id": "q1"}, {"type": "text"}]}});
    let answered = json!({"type": "user", "toolUseResult": {"answers": {"Q": "A"}}, "message": {"content": [{"type": "tool_result", "tool_use_id": "q1", "content": [{"type": "text", "text": "picked A"}, "x"]}]}});
    let declined = json!({"type": "user", "toolUseResult": {"answers": {}}, "message": {"content": [{"type": "tool_result", "tool_use_id": "q1", "content": "declined"}]}});
    let worded = json!({"type": "user", "toolUseResult": "text", "message": {"content": [{"type": "tool_result", "tool_use_id": "q1", "content": "User has answered your questions: B"}]}});
    let unworded = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "q1", "content": 7}]}});
    let unasked = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "q2", "content": "User has answered your questions"}]}});
    let flags = json!({"type": "user", "isSidechain": false, "isMeta": 0, "promptSource": "", "message": {"content": "flags"}});
    let t = lines(&[ask, answered, declined, worded, unworded, unasked, flags]);
    assert_eq!(
        gm_messages(&t),
        ["picked A", "User has answered your questions: B", "flags"]
    );
}

// One record is asked whether the GM wrote it: a typed prompt, a message queued while the session worked, an answer.
#[test]
fn one_record_says_whether_the_gm_wrote_it() {
    let answer = |text: &str| json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "q1", "content": text}]}});
    for (rec, his) in [
        (
            json!({"type": "user", "origin": {"kind": "human"}, "message": {"content": "go on"}}),
            true,
        ),
        (
            json!({"type": "user", "origin": {"kind": "task-notification"}, "message": {"content": "done"}}),
            false,
        ),
        (
            json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "human"}, "prompt": "wait"}}),
            true,
        ),
        (
            json!({"type": "attachment", "attachment": {"type": "other"}}),
            false,
        ),
        (answer("User has answered your questions: B"), true),
        (answer("a tool's output"), false),
        (
            json!({"type": "assistant", "message": {"content": "go on"}}),
            false,
        ),
        (json!({"type": "user"}), false),
    ] {
        assert_eq!(super::gm_wrote(&rec), his, "{rec}");
    }
}

// Catches a last record read as part of a line where it is longer than a step back, and a trailing blank line taken for it.
// Asserts AGENT_STALL_REPORTED.moved_alone_read.
#[test]
fn the_last_record_is_read_whole_from_the_end() {
    let d = crate::tempdir::TempDir::new("last-record");
    let path = d.path().join("s.jsonl");
    assert!(super::last_line(&path).is_none() && super::last_record(&path).is_none());
    let long = format!("{{\"n\":\"{}\"}}", "x".repeat(10_000));
    std::fs::write(&path, format!("{{\"n\":1}}\n{long}\n\n")).unwrap();
    let (line, read) = super::last_line(&path).unwrap();
    assert_eq!(line, long.as_bytes());
    assert!(read > long.len() as u64);
    std::fs::write(&path, "{\"n\":2}\n").unwrap();
    assert_eq!(super::last_record(&path).unwrap()["n"], 2);
}

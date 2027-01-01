// The GM's waits as the transcript's queue lines give them, and the table of them beside the tokens a closed task cost.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::{cli, count, kept, waits};

const DAY: &str = "2026-12-24";

fn day(hour: &str) -> Option<String> {
    hour.get(..10).map(str::to_owned)
}

fn at(second: &str) -> String {
    format!("{DAY}T12:00:{second}Z")
}

// A line of the queue's, with its words where it has any.
fn queue(second: &str, operation: &str, words: Option<&str>) -> Value {
    let mut r = json!({"type": "queue-operation", "operation": operation, "timestamp": at(second)});
    if let Some(w) = words {
        r["content"] = json!(w);
    }
    r
}

// A turn that the GM's words open, `typed` to a session at rest or `queued`.
fn turn(second: &str, source: &str, words: &str) -> Value {
    json!({"type": "user", "uuid": second, "timestamp": at(second), "origin": {"kind": "human"}, "promptSource": source,
        "message": {"content": [{"type": "text", "text": words}]}})
}

// A turn that a check the session set itself opens.
fn check(second: &str) -> Value {
    json!({"type": "user", "uuid": second, "timestamp": at(second), "scheduledTaskId": "f9", "promptSource": "system", "message": {"content": "PROGRESS CHECK"}})
}

fn put(to: &Path, records: &[Value]) {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(to)
        .unwrap();
    for r in records {
        writeln!(f, "{r}").unwrap();
    }
}

fn scratch(name: &str) -> (TempDir, PathBuf) {
    let d = TempDir::new(name);
    std::fs::create_dir_all(karo_text::names::lane_dir(&d)).unwrap();
    let transcript = d.join("s.jsonl");
    (d, transcript)
}

// A message waits from its sending till it is taken up, in a turn's midst or by the next turn. Would catch the wait of a notice, another session's word or a check
// (7,050 s, where the copy was read without the turn it opened) laid to the GM, the time lost that one they took back had stood queued, a wait lost where a reading ends within it, and one counted again from a copy of the transcript.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn a_message_waits_until_it_is_taken_up() {
    let notice = "<task-notification>\n<task-id>b1";
    let peer = "<cross-session-message from=\"a\">";
    let records = [
        // taken back, with its words or with none, then written again and taken up in the midst of a turn
        queue("00.000", "enqueue", None),
        queue("00.500", "popAll", None),
        queue("01.000", "enqueue", Some("Why")),
        queue("02.000", "popAll", Some("Why")),
        queue("03.000", "enqueue", Some("Why is it")),
        queue("04.000", "enqueue", Some(notice)),
        queue("05.000", "enqueue", None),
        queue("06.000", "remove", Some(notice)),
        queue("07.000", "remove", Some(peer)),
        queue("08.250", "remove", Some("Why is it")),
        // two that the next turn takes together
        queue("10.000", "enqueue", Some("One")),
        queue("12.000", "enqueue", Some("Two")),
        queue("20.000", "dequeue", None),
        turn("20.000", "queued", "One\nTwo"),
        // queued with no words: another session's, by its removal and by its turn, and one of the GM's
        queue("21.000", "enqueue", None),
        queue("22.000", "remove", Some(peer)),
        queue("23.000", "enqueue", None),
        json!({"type": "user", "timestamp": at("23.500"), "origin": {"kind": "peer"}, "message": {"content": "Hello"}}),
        // a check that the session set itself, queued with its words, as on 2026-12-22T17:32:24Z, and with none
        queue("23.600", "enqueue", Some("PROGRESS CHECK")),
        check("23.700"),
        queue("23.800", "enqueue", None),
        check("23.900"),
        queue("23.950", "popAll", None),
        queue("24.000", "enqueue", None),
        turn("26.000", "queued", "Three"),
        turn("29.000", "queued", "No line sent it"),
        // one whose end no line tells, which a turn typed at rest closes
        queue("30.000", "enqueue", Some("Lost")),
        // and one sent after that turn, whose line comes before it
        queue("41.000", "enqueue", Some("Late")),
        turn("40.000", "typed", "Go on"),
        queue("44.000", "remove", Some("Late")),
        turn("50.000", "queued", "Lost"),
    ];
    let waited = json!({at("00.000"): 0.5, at("01.000"): 1.0, at("03.000"): 5.3, at("10.000"): 10.0, at("12.000"): 8.0, at("24.000"): 2.0, at("41.000"): 3.0});
    for cut in 0..records.len() {
        let (d, t) = scratch("waits");
        for part in [&records[..cut], &records[cut..]] {
            put(&t, part);
            count(&d, &t, &day).unwrap();
        }
        assert_eq!(kept(&d)["days"][DAY]["waits"], waited, "{cut}");
        // a copy counts for nothing wherever the first was cut: the one cut in its middle is asked
        if cut != records.len() / 2 {
            continue;
        }
        let copy = d.join("copy").join("s.jsonl");
        std::fs::create_dir_all(d.join("copy")).unwrap();
        put(&copy, &records);
        count(&d, &copy, &day).unwrap();
        assert_eq!(kept(&d)["days"][DAY]["waits"], waited, "{cut}");
    }
}

// The median of an even number of waits lies between the middle two, and a day with none has no figure.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn a_day_s_waits_have_a_median_and_a_longest() {
    let of = |s: &[f64]| {
        let all: Value = s
            .iter()
            .enumerate()
            .map(|(i, s)| (i.to_string(), json!(s)))
            .collect();
        waits::of_day(&all)
    };
    assert_eq!(of(&[]), None);
    assert_eq!(waits::of_day(&Value::Null), None);
    assert_eq!(of(&[9.0, 1.0, 2.0]), Some((3, 2.0, 9.0)));
    assert_eq!(of(&[9.0, 1.0, 2.0, 4.0]), Some((4, 3.0, 9.0)));
}

// The day's tokens over the tasks first handed in on it. Would catch a task counted again under the feature of a bundle that names it (274
// told for 145 on 2026-12-20), one withdrawn as found built already, a repair or a task handed in again counted as a task closed, and a
// day with none closed divided by 0.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_day_s_tokens_are_set_against_its_closed_tasks() {
    let (d, _) = scratch("bought");
    let line = |day: u32, event: &str, detail: &str| json!({"utc": format!("2026-12-{day}T12:00:00Z"), "event": event, "detail": detail});
    put(
        &d.join(karo_text::names::POOL_LOG),
        &[
            line(24, "done", "standalone S1,S2"),
            line(24, "done", "490 T1"),
            line(24, "done", "496 496:T1,490:T1,490:r8"),
            line(24, "done", "main r7"),
            line(24, "withdrawn", "standalone S3"),
            line(25, "done", "standalone S1"),
            line(25, "done", "496 T1"),
            line(25, "done", "531 T1"),
            // one withdrawn first and built after all
            line(25, "done", "standalone S3"),
            // lines that name no hand-in: another event's that holds the word, one with no task, one with no time
            line(26, "brief", "done"),
            json!({"utc": "2026-12-26T12:00:00Z", "event": "adopt", "why": "done", "detail": "530 T2"}),
            line(26, "done", "free"),
            json!({"event": "done", "detail": "530 T3"}),
        ],
    );
    let state = json!({"days": {
        "2026-12-24": {"tokens": 3_000_000, "waits": {"a": 20, "b": 71.1}},
        "2026-12-25": {"tokens": 5000},
        "2026-12-26": {"tokens": 9}}});
    std::fs::write(super::super::file(&d), state.to_string()).unwrap();
    let said = cli(&d, None, None, &day).stdout;
    let rows: Vec<Vec<&str>> = said
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    let last = &rows[rows.len() - 3..];
    assert_eq!(last[0], [DAY, "4", "750,000", "2", "45.5", "71.1"]);
    assert_eq!(last[1], ["2026-12-25", "2", "2,500", "0", "-", "-"]);
    assert_eq!(last[2], ["2026-12-26", "0", "-", "0", "-", "-"]);
    // a time that `date` does not read is said
    let said = cli(&d, None, None, &|_| None);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    assert!(said.stderr.contains("did not read 2026-12-24T12"));
}

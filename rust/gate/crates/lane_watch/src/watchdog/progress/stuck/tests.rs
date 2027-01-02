// The standstill of 2026-12-28: the reds from 08:46Z on. It is said to one helper at 30 minutes, to the session at 60 and hourly, and to the GM once.

use serde_json::{json, Value};

use super::super::Branch;
use super::{found, Bounds, DEVELOP, GM, STUCK};
use crate::watchdog::Finding;

fn at(s: &str) -> f64 {
    karo_os::iso::parse(s).unwrap()
}

fn bounds() -> Bounds {
    Bounds::of(&|_| None, 3600.0).unwrap()
}

fn develop() -> Branch {
    Branch {
        kind: DEVELOP,
        name: "develop",
        over: "staging",
        moved: Some(at("2026-12-28T08:46:19Z")),
        behind: 61,
    }
}

fn run(utc: &str, id: &str, code: i64, red: &[&str]) -> Value {
    json!({"utc": utc, "event": "run", "tier": "check", "id": id, "code": code, "red": red})
}

fn wake(f: &Finding) -> Value {
    json!({"event": "wake", "found": [{"kind": f.kind, "line": f.line, "evidence": f.evidence}]})
}

// Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
// Fails where the alarm repeats, the session is not woken at an hour, or the GM is told twice of one standstill.
#[test]
fn a_standstill_goes_to_one_helper_then_to_the_session_and_once_to_the_gm() {
    let lines = [
        run("2026-12-28T08:30:00Z", "check-4450", 2, &["before"]),
        run("2026-12-28T08:52:10Z", "check-4454", 2, &["rust-changed"]),
        run("2026-12-28T08:59:24Z", "check-4454", 2, &["rust-changed"]),
        run("2026-12-28T09:01:00Z", "check-4455", 0, &[]),
    ];
    let mut log: Vec<Value> = Vec::new();
    let mut ask = |t: &str, mends: &[String]| {
        let got = found(&develop(), &lines, &log, at(t), &bounds(), mends);
        log.extend(got.iter().map(wake));
        got
    };
    assert!(ask("2026-12-28T09:16:00Z", &[]).is_empty());
    let alarm = ask("2026-12-28T09:16:19Z", &[]);
    assert_eq!((alarm.len(), alarm[0].kind), (1, DEVELOP));
    let line = &alarm[0].line;
    assert!(line.contains("for 30 minutes (since 2026-12-28T08:46:19Z) while staging stands 61 commit(s) ahead of it; red since: check-4454 (rust-changed); no mend of it is recorded - THIS STANDSTILL IS YOURS"), "{line}");
    assert!(ask("2026-12-28T09:46:00Z", &[]).is_empty());
    let stuck = ask(
        "2026-12-28T09:46:19Z",
        &["mend abc of check-4454".to_owned()],
    );
    assert_eq!((stuck.len(), stuck[0].kind), (1, STUCK));
    let line = &stuck[0].line;
    assert!(line.contains("mends no batch has proved: mend abc of check-4454"));
    let news = stuck[0].evidence[GM].as_str().unwrap();
    assert!(news.contains("since 03:46 your time") && line.contains(news));
    assert!(ask("2026-12-28T10:46:00Z", &[]).is_empty());
    let again = ask("2026-12-28T10:46:20Z", &[]);
    assert_eq!((again.len(), again[0].kind), (1, STUCK));
    assert!(again[0].evidence[GM].is_null() && !again[0].line.contains("TELL THE GM"));
}

// A watch that comes back to a standstill an hour old says both at once; with nothing waiting it says none.
// Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
#[test]
fn both_are_said_where_neither_was_and_none_where_nothing_waits() {
    let now = at("2026-12-28T12:00:00Z");
    let got = found(&develop(), &[], &[], now, &bounds(), &[]);
    assert_eq!([got[0].kind, got[1].kind], [DEVELOP, STUCK]);
    assert!(got[0]
        .line
        .contains("no batch of promotion has ended red since"));
    let none = Branch {
        behind: 0,
        ..develop()
    };
    assert!(found(&none, &[], &[], now, &bounds(), &[]).is_empty());
}

// check-5137 of 2027-01-01, begun 31 s after `develop` took the batch before it and green 49.6 minutes on.
// Fails where a check in test with no red is called a standstill, or one that is red, was begun late or moved nothing is not.
// Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
#[test]
fn nothing_is_said_while_the_work_is_in_test_with_no_red() {
    let br = Branch {
        moved: Some(at("2027-01-01T01:31:56Z")),
        ..develop()
    };
    let begun =
        |utc: &str, id: &str| json!({"utc": utc, "event": "snapshot", "tier": "check", "id": id});
    let said = |lines: &[Value], t: &str| found(&br, lines, &[], at(t), &bounds(), &[]).len();
    let mut lines = vec![begun("2027-01-01T01:32:47Z", "check-5137")];
    assert_eq!(said(&lines, "2027-01-01T02:07:00Z"), 0);
    assert_eq!(said(&lines, "2027-01-01T02:21:00Z"), 0);
    lines.push(run("2027-01-01T02:22:17Z", "check-5137", 0, &[]));
    assert_eq!(said(&lines, "2027-01-01T02:22:30Z"), 0);
    // Green, and `develop` has not taken it.
    assert_eq!(said(&lines, "2027-01-01T02:28:00Z"), 1);
    // The next one, begun past the bound, hides nothing.
    lines.push(begun("2027-01-01T02:29:00Z", "check-5138"));
    assert_eq!(said(&lines, "2027-01-01T02:30:00Z"), 1);
    let red = [
        begun("2027-01-01T01:32:47Z", "check-5137"),
        run("2027-01-01T01:50:00Z", "check-5137", 2, &["rust-changed"]),
        begun("2027-01-01T01:51:00Z", "check-5138"),
    ];
    assert_eq!(said(&red, "2027-01-01T02:02:00Z"), 1);
}

// Catches a standstill still read as a helper's once promotion has moved `develop`, or as nobody's before it has.
// Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
#[test]
fn a_standstill_given_to_a_helper_stands_until_promotion_moves_develop() {
    let d = karo_os::tempdir::TempDir::new("stuck-given");
    let lane = karo_text::names::lane_dir(d.path());
    std::fs::create_dir_all(&lane).unwrap();
    assert!(!super::given(d.path()));
    let since = "2026-12-28T08:46:19Z";
    let gave = json!({"event": "wake", "t": 1.0, "found": [{"kind": DEVELOP, "evidence": {"since": since}}]});
    crate::watchdog::record(d.path(), &gave).unwrap();
    assert!(super::given(d.path()));
    let moved = |utc: &str, tier: &str| {
        let line = json!({"utc": utc, "event": "moved", "tier": tier});
        std::fs::write(lane.join(karo_text::names::LANE_LOG), format!("{line}\n")).unwrap();
        super::given(d.path())
    };
    assert!(moved("2026-12-28T08:00:00Z", "check"));
    assert!(moved("2026-12-28T10:00:00Z", "land"));
    assert!(!moved("2026-12-28T10:00:00Z", "check"));
}

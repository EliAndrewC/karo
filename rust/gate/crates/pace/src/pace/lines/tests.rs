// A line of an event log that is not whole.

use karo_os::tempdir::TempDir;

use super::*;

// Would catch a torn line, or one whose times cannot be read, counted as a run.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_line_that_does_not_read_is_left_out() {
    let dir = TempDir::new("pace-torn");
    let at = dir.join("events.jsonl");
    let start = "{\"t0\":\"2026-12-26T08:00:00Z\",\"src\":\"rust\",\"step\":\"test\"";
    let torn = format!("{start},");
    let bad = format!(
        "{start},\"t1\":\"soon\",\"name\":\"x\",\"clone\":\"b\",\"wide\":null,\"rebuilt\":[]}}"
    );
    let late = bad.replace("soon", "2026-12-26T08:01:00Z");
    std::fs::write(&at, format!("{torn}\n{bad}\n{late}\n")).unwrap();
    let since = karo_os::iso::parse("2026-12-26T00:00:00Z").unwrap();
    let mut out = Vec::new();
    one(&at, (since, since + 3600.0), false, &mut out).unwrap();
    assert!(out.is_empty());
}

// The earlier hand-ins of a task handed in again.

use std::path::Path;

use super::*;

// Would catch an earlier hand-in larger than the whole taken out of it, and the older of two taken for the last.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn an_earlier_hand_in_that_holds_no_less_than_the_whole_is_left() {
    let row = |at: &str| {
        serde_json::json!({"utc": at, "feature": "9", "tasks": ["T1"], "turns": 5.0}).to_string()
    };
    let log = [row("2026-12-02T00:00:00Z"), row("2026-12-01T00:00:00Z")].join("\n");
    let done = Done {
        feature: "9".to_owned(),
        tasks: vec!["T1".to_owned()],
        utc: "2026-12-05T00:00:00Z".to_owned(),
        turns: 3.0,
        tokens: None,
        of_builders: None,
        clock: None,
    };
    let mut all = [(done, "2026-12-05T00:00:00Z".to_owned())];
    let nowhere = Path::new("/nowhere");
    less_the_earlier(nowhere, &log, "2026-12-04T00:00:00Z", &mut all);
    assert!((all[0].0.turns - 3.0).abs() < f64::EPSILON);
}

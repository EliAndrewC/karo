// The stretches left out of a task's minutes, over values.

use serde_json::json;

use super::*;

// Would catch a line of no hold read as one, and a stretch still open dropped.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_stretch_still_open_has_no_end() {
    assert!(holds(0.0, &json!({"event": "done"})).is_empty());
    let lines = [(1.0, json!(true))];
    assert_eq!(stretches(&lines, Value::as_bool), [(1.0, f64::MAX)]);
}

// Would catch a task with no later brief, or one briefed as its hold ended, given a wait.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn no_brief_after_or_at_once_leaves_no_wait() {
    let line = |at: f64, event: &str| (at, json!({"event": event}), vec!["S1".to_owned()]);
    let waits = Waits {
        pool: vec![line(100.5, "brief"), line(200.0, "done")],
        held: Vec::new(),
        designated: Vec::new(),
        stopped: Vec::new(),
        full: vec![(0.0, 300.0)],
        closed: Closings::default(),
        filed: BTreeMap::new(),
    };
    assert!(waits.of("S1", &[100.0, 250.0]).is_empty());
}

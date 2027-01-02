// A line of the lane's log with no time.

use serde_json::json;

use super::*;

// Would catch a line that says no time, or one of later, counted.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_line_with_no_time_is_not_taken() {
    let mut log = Log::default();
    log.take(json!({"event": "moved"}), 10.0);
    assert!(log.moves.is_empty());
}

// Two tasks put first by one reading of a look.

use serde_json::json;

use super::*;

// Would catch one task raised twice by the answers to one look.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_raised_by_one_answer_is_not_raised_by_the_next() {
    let look = json!({"utc": "2026-12-26T08:00:00Z"});
    let now = ["S1".to_owned()];
    assert!(raised((&[], &now), (&look, "turns"), "TASK S1").is_none());
    assert!(raised((&[], &now), (&look, "turns"), "TASK S2").is_some());
}

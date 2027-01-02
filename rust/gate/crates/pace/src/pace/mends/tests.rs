// What a look says of a task that was to lower a figure.

use serde_json::json;

use super::*;

// Would catch a figure told in another figure's unit.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn each_figure_is_told_in_its_unit() {
    let of = |figure: &str| {
        let row = json!({"mends": {"S1": {"figure": figure, "was": 2.0, "after": 1.0}}});
        said(&row, "S1")
    };
    assert!(of(refusals::REPEATS).contains("a day"));
    assert!(of(refusals::NAME).contains("for ten messages of the GM's"));
}

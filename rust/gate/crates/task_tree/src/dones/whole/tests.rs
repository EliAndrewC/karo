// What `staging` holds of a feature.

use super::open_of;

// Catches a feature `staging` does not hold read as one with open tasks.
// SLOW: a described world
#[test]
fn a_feature_staging_does_not_hold_has_no_open_task() {
    let (_dir, root) = crate::told::world("whole-unheld");
    assert_eq!(open_of(&root, "999999"), "");
}

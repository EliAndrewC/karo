// The exit each end of a carry is logged with.

use super::*;

// Would catch an end that did not verify logged as a clean one.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
#[test]
fn an_end_that_did_not_verify_is_logged_as_one() {
    let not = Applied::NotVerified {
        fails: Vec::new(),
        resolved: Vec::new(),
    };
    assert_eq!(exit_of(&not), 1);
    assert_eq!(exit_of(&Applied::Conflict(Vec::new())), 2);
}

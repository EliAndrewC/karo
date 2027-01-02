// What a second run of the failed tests says of the first.

use super::{left_of, LEFT};

// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn only_the_lines_naming_a_program_left_running_are_kept() {
    let line = format!("{LEFT} sleep");
    assert_eq!(left_of(&format!("noise\n{line}\n")), [line.as_str()]);
}

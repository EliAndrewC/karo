// The stretches of a text that a feature leaves out of the build.

use super::compiled_out;

// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn an_attribute_that_opens_no_item_ends_the_search() {
    assert!(compiled_out(b"#[cfg(feature = \"x\")]").is_empty());
}

// The items and blocks of a file that the reach's own runs pass over.

use karo_os::tempdir::TempDir;

use super::{items_in, scope};
use crate::rustc::kept::readers::Source;

fn source(text: &str) -> (TempDir, Source) {
    let dir = TempDir::new("reach-items");
    let file = dir.path().join("lib.rs");
    std::fs::write(&file, text).unwrap();
    let read = Source::read(&file, "lib");
    (dir, read)
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.selected_by_change.
#[test]
fn an_item_named_by_no_one_and_a_block_that_names_no_type_are_passed_over() {
    let (_dir, read) = source("const _: () = ();\nconst\nunsafe {\n}\n");
    assert!(items_in(&read, &[]).is_empty());
    assert!(scope::blocks(&read).is_empty());
}

use std::path::Path;

// Would catch a tree left unput-back with git's own failure to list it unsaid.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept.
#[test]
fn a_tree_git_cannot_list_says_so_with_the_commands_that_put_it_back() {
    let why = super::left(Path::new("a\0b"), "abc", "stopped", "index locked");
    let held = why.starts_with("stopped\nthe withdrawal is not made");
    assert!(held, "{why}");
    assert!(why.contains("nul byte"), "{why}");
}

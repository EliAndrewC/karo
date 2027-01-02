// What git's exit says of a merge, and what a rule reads beside a path.

use super::*;

// Would catch a merge that git gave up on read as one that stopped, and a path's neighbors left unread.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn a_merge_git_gave_up_on_is_an_error_and_each_path_names_its_neighbors() {
    assert_eq!(
        stopping(128, "fatal: x\n").unwrap_err(),
        "git merge-tree said: fatal: x"
    );
    assert_eq!(
        beside("docs/process/A/history.md"),
        ["docs/process/A/history.md", "docs/process/A/history"]
    );
    assert!(beside("docs/process/A/refs.json")
        .iter()
        .all(|p| p.starts_with("docs/process/A/")));
    assert_eq!(
        beside("specs/open/features/9-x/tasks.md"),
        ["specs/open/features/9-x"]
    );
}

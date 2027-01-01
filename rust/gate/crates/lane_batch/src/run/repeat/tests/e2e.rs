// Checks that [`content`] reads HEAD's tree from git, which no value can stand in for. What is made of that reading is tested on
// values, in `repeat/tests.rs`.

use karo_gate_core::ci::fixtures::{git, repo, scratch};

use super::super::{content, staged_content};

// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn content_is_none_outside_a_repository_and_head_s_tree_in_one() {
    let bare = scratch("lane-repeat-content-bare");
    assert_eq!(content(bare.path()), "");
    let dir = repo("lane-repeat-content");
    let at = dir.path();
    assert_eq!(content(at), git(at, &["rev-parse", "HEAD^{tree}"]));
}

// Would catch a prefix gated with a change reverted and not committed told as run on what HEAD holds.
// Asserts REPORT_TO_GM_READS_ALONE.nothing_reads_wrong.
#[test]
fn staged_content_is_head_s_tree_until_something_is_staged() {
    let dir = repo("lane-repeat-staged");
    let at = dir.path();
    assert_eq!(staged_content(at), content(at));
    std::fs::write(at.join("staged.txt"), "x\n").unwrap();
    git(at, &["add", "staged.txt"]);
    let staged = staged_content(at);
    assert!(!staged.is_empty() && staged != content(at));
}

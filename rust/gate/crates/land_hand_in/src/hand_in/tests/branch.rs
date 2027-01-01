// A hand-in from a tree on its handout's task branch: the scratch commit is made with the tree detached and the branch, which
// holds no commit of its own, deleted, so that it is written only at the hand-in's own commit. A branch left standing, at its
// base or at the scratch commit, is one every reader of the hand-in refs takes as done.

use super::*;

const BRANCH: &str = "refs/heads/task/9001-T01";

// The pool's tree on its task branch at the clone's HEAD, as the handout leaves it.
fn on_branch(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    git(&tree, &["checkout", "-q", "-B", "task/9001-T01"]);
    (dir, root, tree)
}

// SLOW: two whole hand-ins on the repository held in memory, one undone and one that ends
#[test]
fn a_hand_in_undone_leaves_no_branch_and_one_that_ends_keeps_its_commit_there() {
    let (_dir, root, tree) = on_branch("hand-in-branch");
    let base = git(&root, &["rev-parse", BRANCH]);
    // git refuses the scratch ref: the hand-in is undone
    stepping(refusing(&format!("update-ref {SCRATCH}"), "vetoed"));
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed_at_head(&tree, &clear);
    has(&said.stderr, "the work is back in the tree uncommitted");
    assert!(!holds(&root, BRANCH));
    stepping(|_| None);
    // run again, it ends: the commit on the branch, no done ref
    landed(&handed_at_head(&tree, &clear));
    let sha = git(&root, &["rev-parse", BRANCH]);
    assert_eq!(git(&root, &["rev-parse", &format!("{sha}^")]), base);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &sha]),
        "rust/held.rs"
    );
    assert!(!holds(&root, CARRIED));
}

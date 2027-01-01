// A round of waits that a commit closes, over a small repository.

use karo_gate_core::ci::fixtures::{git, put};

use super::introduced;

// SLOW: it makes three real commits, since the code under test reads git.
// Would catch: two tasks made to wait on each other by hand let onto `staging`, a round that stood before blamed on a later commit, or a
// commit git does not hold read as one with no round.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_commit_that_closes_a_round_of_waits_is_named_and_a_later_one_is_not() {
    let dir = karo_os::tempdir::TempDir::new("wait-rounds");
    let root = dir.path();
    let waits = |id: &str, on: &str, title: &str| {
        put(
            root,
            &format!("specs/open/standalone-tasks/{id}.md"),
            &format!("---\nid: {id}\ntitle: {title}\nwaits-on: {on}\n---\n"),
        );
    };
    git(root, &["init", "-q"]);
    let committed = |tag: &str| {
        git(root, &["add", "-A"]);
        git(
            root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-qm",
                tag,
            ],
        );
        git(root, &["tag", tag]);
    };
    waits("S1", "S2", "t");
    waits("S2", "S3", "t");
    put(root, "specs/open/standalone-tasks/notes.md", "waits\n");
    committed("a");
    waits("S2", "S3, S1", "t");
    committed("b");
    waits("S2", "S3, S1", "reworded");
    committed("c");
    assert_eq!(
        introduced(root, "a", "b").unwrap(),
        ["S2 waits on S1, which waits on S2"]
    );
    assert!(introduced(root, "b", "c").unwrap().is_empty());
    assert!(introduced(root, "a", "no-such")
        .unwrap_err()
        .contains("git diff"));
}

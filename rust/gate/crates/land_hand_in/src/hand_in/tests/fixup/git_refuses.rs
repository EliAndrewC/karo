// What a fix-up's hand-in leaves where git refuses a step of it, as a hook or a held lock makes git do: the refusal is given by the test.

use super::super::{refusing, stepping};
use super::*;

#[test]
fn a_fix_up_s_hand_in_refuses_with_the_work_left_in_the_tree() {
    let (_dir, root, tree, base) = awaiting("fixup-refused");
    // nothing to commit: the tree's own refusal
    let empty = handed(&tree, &clear);
    assert_eq!(empty.code, 2);
    has(&empty.stderr, "refused - nothing to commit in ");
    put(&tree, REACH, "fn reach() {}\n");
    // a commit git refuses: nothing committed, nothing left staged
    stepping(refusing("commit", "no"));
    let said = handed(&tree, &clear);
    refused(
        &root,
        &tree,
        &base,
        &said,
        1,
        "hand-in: git commit failed in ",
    );
    assert_eq!(git(&tree, &["diff", "--cached", "--name-only"]), "");
    // a ref git will not move: the commit left unreferenced, the work back uncommitted on the base
    stepping(refusing(&format!("update-ref {AT}"), "no"));
    let said = handed(&tree, &clear);
    let why = format!(
        "hand-in: refused - nothing handed in: {AT} could not be moved from the batch's base "
    );
    refused(&root, &tree, &base, &said, 2, &why);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    stepping(|_| None);
    // a commit made by hand: HEAD is not the base
    commit(
        &tree,
        "by hand",
        &[("rust/x/tests/hand.rs", "fn hand() {}\n")],
    );
    put(&tree, "rust/x/tests/more.rs", "fn more() {}\n");
    let said = handed(&tree, &clear);
    let why = format!("a commit made by hand stands there. Put its work back uncommitted on the base (git -C {} reset -q --soft {base})", tree.display());
    refused(&root, &tree, &base, &said, 2, &why);
    // the batch's ref moved off its base: the entry is no longer open
    git(&tree, &["reset", "-q", "--soft", &base]);
    let other = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", AT, &other]);
    let said = handed(&tree, &clear);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(
        &said.stderr,
        "was briefed as a batch's fix-up (repair r1), and that entry is no longer open",
    );
    has(
        &said.stderr,
        "make builder-tree-release T=T01 F=9001 frees it",
    );
    assert!(held(&root) && !holds(&root, DONE));
}

// A superseded batch's fix-up the tree cannot commit - nothing there, or a commit git refuses - is refused as any tree is, the tree
// held, the way to free it named.
#[test]
fn a_superseded_batch_s_fix_up_the_tree_cannot_commit_is_refused_the_tree_held() {
    let (_dir, root, tree, _base) = awaiting("fixup-superseded-empty");
    let lane = root.join(".git/karo-lane/lane.jsonl");
    let text = std::fs::read_to_string(&lane).unwrap();
    let ended =
        "{\"event\": \"landed\", \"batch\": \"9001-1\", \"ended\": {\"why\": \"superseded\"}}\n";
    put(
        &root,
        ".git/karo-lane/lane.jsonl",
        &format!("{text}{ended}"),
    );
    git(&root, &["update-ref", "-d", AT]);
    let said = handed(&tree, &clear);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(
        &said.stderr,
        "hand-in: batch 9001-1 was ended by the lane as superseded",
    );
    has(&said.stderr, "refused - nothing to commit in ");
    has(
        &said.stderr,
        "make builder-tree-release T=T01 F=9001 frees the tree",
    );
    assert!(held(&root) && !holds(&root, DONE));
    // a commit git refuses: nothing committed, nothing left staged, the tree still held
    put(&tree, REACH, "fn reach() {}\n");
    stepping(refusing("commit", "no"));
    let said = handed(&tree, &clear);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "so fix-up r1's work goes onto no batch; git commit failed in ",
    );
    assert_eq!(git(&tree, &["diff", "--cached", "--name-only"]), "");
    assert!(held(&root) && !holds(&root, DONE));
    // a commit made whose ref git refuses: undone, its work in the tree still
    stepping(refusing(&format!("update-ref {CARRIED}"), "no"));
    let head = git(&tree, &["rev-parse", "HEAD"]);
    let said = handed(&tree, &clear);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(&said.stderr, "was made but could not be kept at its ref (");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(tree.join(REACH).exists());
    assert!(held(&root) && !holds(&root, CARRIED));
}

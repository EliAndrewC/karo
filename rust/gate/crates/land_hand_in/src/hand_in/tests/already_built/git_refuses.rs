// What a withdrawal leaves where git refuses its commit, as a hook makes git do: the refusal is given by the test.

use super::super::{refusing, stepping};
use super::*;

// A commit git refuses: an error, the tree put back at its HEAD and still held.
#[test]
fn a_refused_commit_puts_the_tree_back_and_holds_it() {
    let (_dir, root, tree) = world("built-hook");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    stepping(refusing("commit", "no"));
    let said = ran(&tree, "c");
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "nothing committed, the tree back at its HEAD and still held",
    );
    assert_eq!(tip(&root), was);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(held(&root));
}

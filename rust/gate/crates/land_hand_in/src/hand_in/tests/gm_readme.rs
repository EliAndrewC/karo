// A README in the work handed in: refused before its commit, and taken with the GM's words in the message.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::super::tests::has;
use super::super::none as clear;
use super::{done, handed_at_head, pool};

// Would catch a hand-in whose commit skips git's hooks bringing a README to the project, one taken away by a rename among them.
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_readme_is_not_handed_in() {
    let (_dir, root, tree) = pool("hand-in-readme");
    super::commit(
        &root,
        "the GM's",
        &[("docs/README.md", "one\ntwo\nthree\n")],
    );
    super::handed_out(&root, &tree);
    super::at_head(&tree);
    std::fs::rename(tree.join("docs/README.md"), tree.join("docs/b.md")).unwrap();
    let head = git(&tree, &["rev-parse", "HEAD"]);
    let said = handed_at_head(&tree, &clear);
    assert_eq!(said.code, 2, "{}", said.stderr);
    has(&said.stderr, "this work changes 1: docs/README.md");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    // taken out, the rest is handed in
    put(&tree, "docs/README.md", "one\ntwo\nthree\n");
    super::landed(&handed_at_head(&tree, &clear));
    has(&done(&root).1, "docs/b.md");
}

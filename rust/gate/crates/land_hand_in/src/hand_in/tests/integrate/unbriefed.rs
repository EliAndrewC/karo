// A tree held under `main` with no repair briefed for it: work that has no feature, handed in by the ordinary path.

use karo_gate_core::ci::fixtures::{git, put};
use karo_text::builder_pool;

use super::super::super::integrate::is;
use super::super::super::run;
use super::super::pool;
use super::STAGING;

// Catches a tree held under `main` by hand, no repair briefed for it, taken for the repair of a red merge, or refused by the
// first pass for having no feature (S3301).
#[test]
fn a_tree_held_under_main_with_no_repair_briefed_is_handed_in_as_any_other() {
    let (_dir, root, tree) = pool("integrate-main-no-repair");
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "main".to_owned(),
        tasks: vec!["r2".to_owned()],
        since: String::new(),
    };
    super::super::register(&root, held);
    super::super::at_head(&tree);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let at = builder_pool::Started {
        start: "develop".to_owned(),
        base,
    };
    builder_pool::set_started(&root.join(".git"), &tree, &at).unwrap();
    git(&tree, &["checkout", "-q", "-b", "task/main-r2"]);
    super::super::commit(&tree, "one", &[("rust/one.rs", "fn one() {}\n")]);
    super::super::commit(&tree, "two", &[("rust/held.rs", "fn held() {}\n")]);
    let args = ["r2".to_owned(), "main".to_owned()];
    let pass = super::super::super::asking(None, String::new(), "");
    let said = run(&args, &tree, ("the work", "", ""), &pass);
    super::super::landed(&said);
    assert_eq!(
        git(&root, &["show", &format!("{STAGING}:rust/one.rs")]),
        "fn one() {}"
    );
    assert_eq!(
        git(&root, &["show", &format!("{STAGING}:rust/held.rs")]),
        "fn held() {}"
    );
}

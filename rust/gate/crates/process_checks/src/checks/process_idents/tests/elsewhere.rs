// The list of the decisions that stand in another project (`elsewhere.rs`).

use super::{cite, put, refused, repo, run};
use crate::checks::process_idents::elsewhere::{read, LIST};

// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn a_citation_of_a_decision_listed_as_standing_elsewhere_passes_and_of_one_unlisted_is_refused() {
    let root = repo("pi-elsewhere");
    put(&root, "rust/gate/a.rs", &cite("//", "FAR_RULE.holds"));
    refused(&run(&root, &[]), "cites FAR_RULE, which has no directory");
    put(&root, LIST, r#"{"other": {"FAR_RULE": ["holds"]}}"#);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let list = read(&root, &mut Vec::new());
    assert!(list.holds("FAR_RULE"));
    assert!(list.has_rule("FAR_RULE.holds") && list.has_rule("FAR_RULE.holds."));
    assert!(!list.has_rule("FAR_RULE.gone") && !list.has_rule("FAR_RULE"));
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn a_list_not_of_its_form_and_a_name_it_may_not_hold_are_refused() {
    let root = repo("pi-elsewhere-bad");
    put(&root, LIST, "[]");
    refused(&run(&root, &[]), "is not of its form");
    put(&root, LIST, r#"{"other": {"lower": [], "HERE_TOO": []}}"#);
    put(&root, "docs/process/HERE_TOO/decision.md", "# d\n");
    let out = run(&root, &[]);
    refused(&out, "lists lower, not an ident's form");
    refused(
        &out,
        "lists HERE_TOO, which stands in docs/process/HERE_TOO/ too",
    );
}

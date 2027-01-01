// `--ahead` (the end of `make rust-test`): what `make builder-checks` would stop on for a missing citation, said and not refused.

use super::super::DIR;
use super::layouts::new_ident;
use super::{cite, run};
use crate::checks::tests::{based, commit, held as repo, put};

const CODE: &str = "rust/gate/crates/y/src/q.rs";
const TESTS: &str = "rust/gate/crates/y/src/q/tests.rs";

// Catches a test or a setting that the delta form refuses and this one leaves unsaid, a refusal or a written file, and another kind of
// problem or another task's said here.
// Asserts DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another.
#[test]
fn a_test_with_no_rule_and_a_setting_with_no_decision_are_said_ahead_and_nothing_is_refused_or_written(
) {
    let root = repo("pi-ahead");
    new_ident(&root, "NEW_RULE");
    let card = "the rule's summary\n\n- `bites`: it bites.\n";
    put(&root, &format!("{DIR}/NEW_RULE/CLAUDE.md"), card);
    let cites = cite("//", "NEW_RULE");
    put(&root, CODE, &format!("{cites}fn q() {{}}\n"));
    put(&root, TESTS, "#[test]\nfn older() {}\n");
    put(&root, "rust/gate/old.rs", "pub const OLD: u32 = 4;\n");
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    based(&root);
    let said = || {
        let out = run(&root, &["--ahead"]);
        assert_eq!((out.code, out.stderr.as_str()), (0, ""));
        out.stdout
    };
    assert_eq!(said(), "");
    put(
        &root,
        TESTS,
        "#[test]\nfn older() {}\n#[test]\nfn later() {}\n",
    );
    put(&root, "rust/gate/new.rs", "pub const NEW: u32 = 6;\n");
    // a stale list and an empty history, which the delta form writes and refuses
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        &format!("Why: `{CODE}`.\n"),
    );
    let list = root.join(format!("{DIR}/NEW_RULE/refs.json"));
    let before = std::fs::read_to_string(&list).unwrap();
    let out = said();
    assert!(
        out.starts_with("rust-test: `make builder-checks` will stop"),
        "{out}"
    );
    assert_eq!(out.lines().count(), 3, "{out}");
    let test = format!(
        "- {TESTS}: 1 test of the code citing NEW_RULE names no rule of its card: later - "
    );
    assert!(out.contains(&test), "{out}");
    assert!(
        out.contains("- rust/gate/new.rs:1: the setting NEW (6) cites no process decision"),
        "{out}"
    );
    assert_eq!(std::fs::read_to_string(&list).unwrap(), before);
    // each line said is one the delta form refuses
    let refused = run(&root, &["--delta"]).stderr;
    for line in out.lines().skip(1) {
        assert!(refused.contains(&line[2..]), "{refused}");
    }
    // mended, nothing is said
    put(
        &root,
        TESTS,
        "#[test]\nfn older() {}\n// Asserts NEW_RULE.bites.\n#[test]\nfn later() {}\n",
    );
    put(
        &root,
        "rust/gate/new.rs",
        &format!("{}pub const NEW: u32 = 6;\n", cite("//", "NONE")),
    );
    assert_eq!(said(), "");
}

// Catches a word said in a project that keeps no process decisions.
// Asserts DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another.
#[test]
fn a_project_with_no_decisions_is_told_nothing_ahead() {
    let root = repo("pi-ahead-none");
    std::fs::remove_dir(root.join(DIR)).unwrap();
    put(&root, "rust/gate/new.rs", "pub const NEW: u32 = 6;\n");
    let out = run(&root, &["--ahead"]);
    assert_eq!((out.code, out.stdout.as_str()), (0, ""));
}

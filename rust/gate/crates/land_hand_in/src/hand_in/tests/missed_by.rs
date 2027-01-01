// The mend of a serious bug says, in its message, which question of our lists should have caught it.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put, task_file};
use karo_gate_core::Reply;
use serde_json::Value;

use super::super::super::tests::has;
use super::super::{none as clear, run};
use super::{commit, handed_out, landed, pool};

fn rows(root: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(root.join(".git/karo-question-misses.jsonl"));
    text.unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

// 9001 T01's hand-in in a new world, its file's severity `severity` and its message ending in `line`.
fn mend(
    tag: &str,
    severity: &str,
    line: &str,
) -> (karo_os::tempdir::TempDir, std::path::PathBuf, Reply) {
    let (dir, root, tree) = pool(tag);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &tree,
        "docs/process/question-lists/hooks.md",
        "# Hooks\n\n## 4. Is it asked?\n",
    );
    let own = task_file("specs/open/features/9001-x", "T01");
    put(
        &tree,
        &own,
        &format!("---\nid: T01\ntitle: the wait stood\nseverity: {severity}\n---\n"),
    );
    let args = ["T01".to_owned(), "9001".to_owned()];
    let msg = format!("9001 T01: the mend\n\n{line}\n\nLeaves open: T01\n\nDecisions: none");
    let said = run(&args, &tree, (&msg, "", ""), &clear);
    (dir, root, said)
}

// Catches a serious bug mended with no word of what should have caught it, and a lesser one asked for it.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn the_mend_of_a_serious_bug_names_what_should_have_caught_it() {
    for (n, severity) in [
        "showstopper 2026-12-30",
        "critical 2026-12-30",
        "major 2026-12-30",
    ]
    .iter()
    .enumerate()
    {
        let (_dir, root, said) = mend(&format!("missed-by-{n}"), severity, "");
        assert_eq!(said.code, 2, "{}", said.stdout);
        has(
            &said.stderr,
            &format!(
                "T01 mends a {} bug that got past our checks",
                &severity[..severity.len() - 11]
            ),
        );
        has(&said.stderr, "\n  Missed by: <list> <number>: ");
        assert!(rows(&root).is_empty());
    }
    let (_dir, root, said) = mend("missed-by-minor", "minor 2026-12-30", "");
    landed(&said);
    assert!(rows(&root).is_empty());
    let (_dir, _root, said) = mend(
        "missed-by-wrong",
        "minor 2026-12-30",
        "Missed by: hooks 9: it was not asked",
    );
    has(
        &said.stderr,
        "nothing done: LIST=\"hooks\" Q=\"9\" is no question of",
    );
}

// Catches a miss that is not recorded, one recorded for `none`, and a second bug of one cause turned away for being minor.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn the_question_named_is_a_row_of_the_record() {
    let line = "Missed by: hooks 4: it was not asked of a standing hook";
    for severity in ["major 2026-12-30", "minor 2026-12-30"] {
        let (_dir, root, said) = mend("missed-by-row", severity, line);
        landed(&said);
        let rows = rows(&root);
        assert_eq!(rows.len(), 1);
        let of = |k: &str| rows[0][k].as_str().unwrap().to_owned();
        assert_eq!(
            [of("state"), of("from"), of("list"), of("q")],
            ["named", "bug", "hooks", "4"]
        );
        assert_eq!(
            [of("words"), of("work")],
            ["the wait stood", "the bug 9001 T01 mends"]
        );
        assert_eq!(
            (of("why"), of("utc")),
            (
                "it was not asked of a standing hook".to_owned(),
                of("answered")
            )
        );
    }
    let (_dir, root, said) = mend(
        "missed-by-none",
        "major 2026-12-30",
        "Missed by: none: a test catches it",
    );
    landed(&said);
    assert!(rows(&root).is_empty());
}

// Catches a row lost with nobody told.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_row_that_cannot_be_written_is_said() {
    let (_dir, root, tree) = pool("missed-by-unwritten");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &tree,
        "docs/process/question-lists/hooks.md",
        "# Hooks\n\n## 4. Is it asked?\n",
    );
    std::fs::create_dir(root.join(".git/karo-question-misses.jsonl")).unwrap();
    let args = ["T01".to_owned(), "9001".to_owned()];
    let msg = "9001 T01: the mend\n\nMissed by: hooks 4: it was not asked\n\nDecisions: none";
    let said = run(&args, &tree, (msg, "", ""), &clear);
    assert_eq!(said.code, 0, "{}", said.stderr);
    has(
        &said.stdout,
        "could not be written to the record of the misses",
    );
}

// Would catch a hand-in that tells its refusals one at a time: a doc comment taken by an insertion and a message that owes a line are one refusal.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn every_refusal_of_a_tree_is_told_at_once() {
    let (_dir, root, tree) = pool("missed-by-all");
    commit(
        &root,
        "the base",
        &[("rust/lib.rs", "// of a\nfn a() {}\n")],
    );
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &tree);
    put(&tree, "rust/lib.rs", "// of a\nfn b() {}\nfn a() {}\n");
    let own = task_file("specs/open/features/9001-x", "T01");
    put(
        &tree,
        &own,
        "---\nid: T01\ntitle: it stood\nseverity: major\n---\n",
    );
    let args = ["T01".to_owned(), "9001".to_owned()];
    let msg = "9001 T01: the mend\n\nLeaves open: T01\n\nDecisions: none";
    let said = run(&args, &tree, (msg, "", ""), &clear);
    assert_eq!(said.code, 2);
    has(&said.stderr, "takes its doc");
    has(&said.stderr, "Add one line to MSG");
}

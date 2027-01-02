// The filings programs make by themselves (`karo_lane_facts::program_filing`), put through this crate's own checks: each filer's own
// tests stand in a `make` that takes anything, so a field newly asked of a filing is seen here or when the program next runs (S3713).

use std::path::Path;

use karo_gate_core::ci::fixtures::put;
use karo_lane_facts::program_filing::{self, Counted, Words};

use super::asks::laid;
use super::own_file::file;
use super::questions::text;

// `words` filed with `args` and nothing added to them.
fn filed(root: &Path, args: &[&str], words: &Words) {
    let env: Vec<(&str, &str)> = words.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let title = env.iter().find(|(k, _)| *k == "TASK_TITLE").unwrap().1;
    let env: Vec<(&str, &str)> = env
        .into_iter()
        .filter(|(k, _)| *k != "TASK_TITLE")
        .collect();
    let (said, _) = file(root, args, title, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// Would catch a field newly asked of a filing that the daily helper's tasks on the question lists, or the task of a test that failed
// and passed again, or its later note, or the task of a speed-up's count, does not give: each would be refused when the program next ran.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question, HOOK_AND_GUARD_BRANCH.kept_builds_counted.
// SLOW: seven filings through the real checks, which are what it asks.
#[test]
fn each_filing_a_program_makes_is_taken_as_it_stands() {
    let (_dir, root) = laid("program-filings");
    // the real card of each rule these tasks name, so that a rule renamed is seen too
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    for ident in ["GM_ESCALATIONS_FILTERED", "HOOK_AND_GUARD_BRANCH"] {
        let card = format!("docs/process/{ident}/CLAUDE.md");
        let text = std::fs::read_to_string(repo.join(&card)).unwrap();
        put(&root, &card, &text);
    }
    let lists = "docs/process/question-lists";
    filed(
        &root,
        &[],
        &program_filing::reworded(lists, "aim", "3", "#1, #2"),
    );
    filed(&root, &[], &program_filing::left_open(lists, "#4, #5", 2));
    put(
        &root,
        "own.md",
        "### {T} (a test that failed in promotion)\n\nThe test.\n",
    );
    for (place, name) in [("no", "a::b"), ("first", "memory::a_slow_time")] {
        let words = program_filing::failed_test("check-1", ("rust/a", name), place);
        filed(&root, &["--section", "own.md"], &words);
    }
    for what in [Counted::NoGain, Counted::Unread] {
        let words = program_filing::kept_count("F512.T34", what);
        filed(&root, &["--section", "own.md"], &words);
    }
    let line = "it failed and passed again in check-2: at a1b2c3".to_owned();
    let note = program_filing::note("no", line.clone(), "S3");
    let env: Vec<(&str, &str)> = note.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let env = crate::tests::env_of(&env);
    let (said, _) = super::super::wrote_with(&[], &root, &line, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(text(&root, "S3").contains(&line));
}

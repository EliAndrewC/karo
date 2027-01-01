// The filing that `make standard-change RUNS=` makes for each of its runs, read from its recipe and taken through this crate's own checks.

use std::path::Path;

use karo_gate_core::ci::fixtures::put;

use super::asks::by_hand;
use super::questions::{answers, laid, text};

// The recipe's command up to its section, and the task's text that it hands on.
const OPENS: &str = " task-add F= RUNS= TASKS= FORM=file ";
const TASK: &str = "rust/gate/crates/measure_session/src/measure/standard_change/task.txt";

// Would catch a question newly asked of a filing, or words newly put in this one, that its recipe does not answer: no run could then start.
// Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
#[test]
fn a_run_of_the_standard_change_is_filed_at_the_first_try() {
    let (_dir, root) = laid("standard-change");
    let read = |path: &str| {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
        std::fs::read_to_string(repo.join(path)).unwrap()
    };
    let recipes = read("scripts/make/measure.mk");
    let (_, after) = recipes.split_once(OPENS).unwrap();
    let (given, _) = after.split_once(" SECTION=").unwrap();
    let given = given.replace("$$i", "1").replace("$(RUNS)", "5");
    let env = answers(&given);
    let title = &env.iter().find(|(k, _)| k == "TASK_TITLE").unwrap().1;
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    put(&root, "run.txt", &read(TASK));
    let words = ["--form", "file", "--section", "run.txt"];
    let said = by_hand(&root, &words, title, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // the field by which its hand-in keeps the code off `staging`
    assert!(text(&root, "S1").contains("\ntrial: standard-change\n"));
}

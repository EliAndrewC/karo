// The task the promotion's runner files when a look at how rightly new tasks are typed is due (`lane_tier`'s `snapshot/look.rs`), put
// through this crate's own refusals: the runner's own tests file it with a stand-in, which asks nothing.

use karo_gate_core::ci::fixtures::put;
use karo_gate_measure_where::measure::filing_look::{answers, TEXT};

use super::landed;
use super::own_file::{put_lists, world};
use crate::tests::env_of;

// Would catch a look refused for an answer `make task-add` has begun to ask, so that none is ever filed.
// Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
#[test]
fn a_look_the_runner_files_is_asked_for_nothing_more() {
    let (_dir, root) = world("own-file-look");
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n",
    );
    put_lists(&root);
    put(&root, "look.md", TEXT);
    landed(&root);
    let given = answers(1000);
    let env: Vec<(&str, &str)> = given.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let words = super::words(&["--form", "file", "--section", "look.md"]);
    let said = super::super::cli_kind_with(&words, &root, &given[0].1, &env_of(&env));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let made = std::fs::read_dir(root.join("specs/open/standalone-tasks")).unwrap();
    let texts: Vec<String> = made
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    assert_eq!(texts.len(), 1);
    assert!(texts[0].contains("\nlook: filing-labels\n"), "{}", texts[0]);
}

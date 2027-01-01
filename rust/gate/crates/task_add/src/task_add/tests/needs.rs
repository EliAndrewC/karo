// A filing whose words say it is built on another task is asked whether it waits for it: filed without, a builder is sent to a task
// whose ground is not there.

use karo_gate_core::ci::fixtures::{put, task_files};

use super::super::needs::{asked as asks, waited};
use super::own_file::{world, STANDALONE};
use super::{env_of, landed};

// Feature 9001 with T01 open and T02 ticked, S1 open and S2 closed.
fn built(tag: &str) -> (karo_gate_task_tree::told::Told, std::path::PathBuf) {
    let (dir, root) = world(tag);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 one\n- [x] T02 two\n",
    );
    for (path, id) in [(STANDALONE, "S1"), ("specs/closed/standalone-tasks", "S2")] {
        let text = format!("---\nid: {id}\ntitle: the report {id}\ntype: Lane\n---\n");
        put(&root, &format!("{path}/{id}.md"), &text);
    }
    landed(&root);
    (dir, root)
}

// What [`asks`] says of `text`, filed in feature 9001 with `WAITS=` as `given`.
fn said(root: &std::path::Path, text: &str, given: &str) -> Result<(), String> {
    let env = env_of(&[("TASK_WAITS", given)]);
    asks(root, text, ("", Some("9001")), &env)
}

// Would catch a word of need passed over, a mention for another reason asked about, and a task's id not read in one of its forms.
// Asserts POOL_TREES_KEPT_BUSY.need_held_at_filing, FEATURE_NAMED_BY_NUMBER.whole_id_read.
#[test]
fn a_word_of_need_beside_an_open_task_is_asked_and_another_mention_is_not() {
    let (_dir, root) = built("task-add-needs-words");
    for (text, lacks) in [
        ("x. Built on S1, whose parts it uses", "S1"),
        ("built from the report of S1", "S1"),
        ("take it out once S1 has moved", "S1"),
        ("made the way S1 makes its own", "S1"),
        ("it uses S1's parser", "S1"),
        ("it needs S1", "S1"),
        ("it needs the S1 parser", "S1"),
        ("built on the S1 report", "S1"),
        ("the count again; after S2 and S1, which move it", "S1"),
        ("a week after S1 lands", "S1"),
        ("first\nAfter T01.", "F9001.T01"),
        ("x (after 9001 T02)", ""),
        ("x, after F9001.T02, T01", "F9001.T01"),
        ("x, after 9001 T01", "F9001.T01"),
        ("it needs F9001.T01", "F9001.T01"),
        ("it needs 9001.T01", "F9001.T01"),
        ("waits for S1's figures", "S1"),
        ("built on S2", ""),
        ("built on S77", ""),
        ("found right after S1's filing", ""),
        ("a follow-up of S1, see also S1", ""),
        ("a duplicate of S1", ""),
        ("until S1 lands", ""),
        ("the crates built on it", ""),
    ] {
        let got = said(&root, text, "");
        let asked = got.err().unwrap_or_default();
        assert_eq!(asked.is_empty(), lacks.is_empty(), "{text}: {asked}");
        assert!(
            asked.contains(&format!("of that: {lacks}. ")) || lacks.is_empty(),
            "{text}: {asked}"
        );
    }
}

// Would catch a filer who has answered asked again, and one of two open tasks left unsaid.
// Asserts POOL_TREES_KEPT_BUSY.need_held_at_filing.
#[test]
fn what_waits_holds_and_a_no_are_answers_and_the_rest_is_named() {
    let (_dir, root) = built("task-add-needs-answers");
    let both = "built on S1; after T01";
    for given in ["S1 F9001.T01", "F9001 S1", "S1, F9001.T01", "no", "S1 no"] {
        assert_eq!(said(&root, both, given), Ok(()), "{given}");
    }
    let why = said(&root, both, "S1").unwrap_err();
    for part in ["\"after T01\"", "WAITS='S1 F9001.T01'", "WAITS='S1 no'"] {
        assert!(why.contains(part), "{part}: {why}");
    }
    let why = said(&root, both, "").unwrap_err();
    assert!(
        why.contains("WAITS='S1 F9001.T01'") && why.contains("WAITS='no'"),
        "{why}"
    );
    // a program's filing has nobody to ask
    for program in [
        "no: the watchdog's own filing",
        "no: a failed test's own filing",
    ] {
        let env = env_of(&[("TASK_SPEEDUP", program)]);
        assert_eq!(asks(&root, both, ("", None), &env), Ok(()));
    }
    // a standalone task's bare `T01` is of no feature
    let env = env_of(&[]);
    assert_eq!(asks(&root, "after T01", ("", None), &env), Ok(()));
}

// Would catch F534.T09 filed again, its details naming no task, and a wait of its title or header not seen.
// Asserts POOL_TREES_KEPT_BUSY.need_held_at_filing.
#[test]
fn a_filing_built_on_an_unnamed_report_is_refused_and_a_wait_said_anywhere_is_held() {
    let (_dir, root) = built("task-add-needs-filed");
    let last = "Wanted: a report.\nBuilt after the promotion report, whose parts it uses.";
    let asked = "\"Built after the promotion report, whose parts it uses\" and name no task";
    let why = said(&root, last, "").unwrap_err();
    assert!(why.contains(asked), "{why}");
    // a no alone is an answer and no wait, and what the title or the SECTION= file waits on is held
    assert_eq!(waited(&env_of(&[("TASK_WAITS", "no")])), "");
    let env = env_of(&[]);
    for (text, on) in [("built on S1", " S1"), (last, "S1 ")] {
        assert_eq!(asks(&root, text, (on, None), &env), Ok(()));
    }
}

// What a task takes from the shape of the feature it is filed in.

use karo_gate_core::ci::fixtures::put;

use super::super::shape::{asked, told};
use super::own_file::{file, AGAIN, KIND};
use super::questions::laid;
use crate::tests::env_of;

const D: &str = "specs/open/features/9002-y";
const LANE: [(&str, &str); 4] = [
    KIND,
    ("TASK_TYPE", "Lane"),
    ("TASK_SORT", "changed"),
    ("TASK_RULE", "none: a test's own filing"),
];

// Would catch: a task of an overhaul filed with no word of its phase, its question written ahead of its types', its list left out of the
// header so that it can be taken out unseen, and a word on shapes in a filing that has none.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn a_task_takes_the_shape_the_phase_and_its_question() {
    let (_dir, root) = laid("shape-filed");
    let filed = |env: &[(&str, &str)]| {
        let (said, wrote) = file(&root, &["9002"], "t", &[&LANE[..], &[AGAIN], env].concat());
        assert_eq!(said.code, 0, "{}", said.stderr);
        (said.stderr, wrote.moved[0].after.clone().unwrap())
    };
    let (said, text) = filed(&[]);
    assert!(
        !said.contains("shape") && !text.contains("shape"),
        "{said}{text}"
    );
    for page in ["overhaul", "changeover"] {
        let rel = format!("docs/process/question-lists/{page}.md");
        let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(4)
            .unwrap();
        put(
            &root,
            &rel,
            &std::fs::read_to_string(tree.join(&rel)).unwrap(),
        );
    }
    put(
        &root,
        &format!("{D}/spec.md"),
        "# Y\n\n**Status**: Open\n**Shape**: Overhaul\n",
    );
    // the design phase puts nothing to its tasks
    let (_, text) = filed(&[]);
    assert!(
        text.contains("\nshape: Overhaul, design\n") && !text.contains("Questions: Overhaul"),
        "{text}"
    );
    let (_, text) = filed(&[("TASK_SHAPE", "Rollout")]);
    assert!(
        text.contains("\nshape: Overhaul, rollout\n")
            && text.contains("\nquestions: Aim, Lane, Overhaul\n"),
        "{text}"
    );
    let at = |words: &str| text.find(words).unwrap();
    assert!(
        at("Questions: Lane,") < at("Questions: Overhaul, rollout ("),
        "{text}"
    );
    let no = "no: the tests' speed, beside the trials";
    let (_, text) = filed(&[("TASK_SHAPE", no)]);
    assert!(
        text.contains(&format!("\nshape: \"{no}\"\n")) && !text.contains("Questions: Overhaul"),
        "{text}"
    );
}

// Would catch: a phase misspelled and filed as the feature's, a phase given where there is no shape, and the reminder at any filing but the tenth.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn a_phase_that_is_none_is_refused_and_the_tenth_task_is_asked() {
    let (_dir, root) = laid("shape-refused");
    let d = root.join(D);
    let ask = |given: &'static str, at| asked(&root, at, &env_of(&[("TASK_SHAPE", given)]));
    assert_eq!(ask("", None), Ok(super::super::shape::Taken::default()));
    assert!(ask("trials", None)
        .unwrap_err()
        .contains("of none: leave it out"));
    assert!(told(&d, 10).contains("now holds 10 tasks and has no shape"));
    assert_eq!((told(&d, 9), told(&d, 11)), (String::new(), String::new()));
    put(&root, &format!("{D}/spec.md"), "**Shape**: Target\n");
    assert_eq!(told(&d, 10), "");
    assert_eq!(ask("", Some(&d)).unwrap().field, "Target");
    let why = ask("trial", Some(&d)).unwrap_err();
    assert!(why.contains("the feature is Target: give no:"), "{why}");
    put(&root, &format!("{D}/spec.md"), "**Shape**: Overhaul\n");
    let why = ask("trial", Some(&d)).unwrap_err();
    let phases = "give design or reference change or trials or rollout or no:";
    assert!(why.contains(phases), "{why}");
}

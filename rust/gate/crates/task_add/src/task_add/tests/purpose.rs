// `make task-add PURPOSE=`: what the GM wants the result for, and which numbers are only ours, asked at the filing of a task of their words.

use karo_gate_core::ci::fixtures::put;

use super::super::purpose::asked;
use super::super::speed_up::CLOSE_OUT;
use super::own_file::{changed, file, put_lists, refused, world, KIND};
use crate::tests::env_of;

const WHOLE: &str = "to see where the time goes, each step; GUESS: 5,000 characters, six bullets";
const TITLE: &str = "make ttt prints a SHORT report";
// S3043's title as it was filed, cut short, its day an older one than `PRIORITY=no` is refused for: now a description
const SAID: &str = "make ttt prints a SHORT report, at most six bullets a task and 5,000 characters; the GM, 2026-09-22 11:58 PM ET: 'the full version is way too big to be useful'";

// Would catch S3043 filed again: the session's own numbers in the title of a task of the GM's words, and nowhere what it is for.
// Asserts TASK_IS_ITS_OWN_FILE.purpose_asked.
#[test]
fn a_task_of_the_gm_s_words_says_what_it_is_for_at_the_head_of_its_file() {
    let (_dir, root) = world("task-purpose");
    put_lists(&root);
    let before = changed(&root);
    let of = |purpose| {
        let lane = [("TASK_TYPE", "Lane"), ("TASK_SORT", "changed")];
        let said = ("TASK_DESCRIPTION", SAID);
        [KIND, lane[0], lane[1], said, ("TASK_PURPOSE", purpose)]
    };
    refused(&root, &[], TITLE, &of(""), "says what it is for");
    refused(&root, &[], TITLE, &of(""), "PURPOSE='<what the GM wants");
    let half = "to see where the time goes";
    refused(&root, &[], TITLE, &of(half), "GUESS:");
    assert_eq!(changed(&root), before);
    let (said, wrote) = file(&root, &[], TITLE, &of(WHOLE));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let text = wrote.moved[0].after.clone().unwrap();
    let head: Vec<&str> = text.lines().take(12).collect();
    assert!(head.contains(&&*format!("purpose: {WHOLE}")), "{text}");
}

// Would catch the header of a SECTION= file held to less than `PURPOSE=` is, its field written twice or called misspelled, and a text that
// quotes the GM under a title that does not name them asked nothing.
// Asserts TASK_IS_ITS_OWN_FILE.purpose_asked.
#[test]
fn a_draft_is_read_for_the_gm_s_words_and_its_own_field_is_held_to_the_same() {
    let (_dir, root) = world("task-purpose-draft");
    put_lists(&root);
    put(&root, "quotes.md", "the GM, 2026-09-22: 'too big'\n");
    put(&root, "bad.md", "---\npurpose: it is\n---\ntext\n");
    let good = format!("---\npurpose: {WHOLE}\n---\ntext\n");
    put(&root, "good.md", &good);
    let lane = [("TASK_TYPE", "Lane"), ("TASK_SORT", "changed")];
    let env = [KIND, lane[0], lane[1], ("TASK_PURPOSE", "")];
    refused(&root, &["--section", "quotes.md"], "t", &env, "PURPOSE=");
    refused(&root, &["--section", "bad.md"], "t", &env, "PURPOSE=");
    let good = ["--section", "good.md"];
    let both = [&env[..3], &[("TASK_PURPOSE", WHOLE)]].concat();
    refused(&root, &good, "t", &both, "has its own `purpose`: give one");
    let said = [&env[..], &[("TASK_DESCRIPTION", SAID)]].concat();
    let (said, wrote) = file(&root, &good, TITLE, &said);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stderr.contains("misspelled"), "{}", said.stderr);
    let text = wrote.moved[0].after.clone().unwrap();
    assert_eq!(text.matches("purpose: to see").count(), 1, "{text}");
}

// Would catch a filing that does not name the GM asked for it, a program's own refused for it, and a no with its reason not taken.
// Asserts TASK_IS_ITS_OWN_FILE.purpose_asked.
#[test]
fn only_a_filer_s_task_that_names_the_gm_is_asked() {
    let said = |title: &str, purpose: &str, no: &str, need: bool| {
        let env = [("TASK_PURPOSE", purpose), ("TASK_SPEEDUP", no)];
        asked((title, ""), None, (&env_of(&env), need))
    };
    for (title, no, need) in [
        ("the GMT clock is read once", "", true),
        (SAID, "", false),
        (SAID, CLOSE_OUT, true),
    ] {
        assert_eq!(said(title, "", no, need), Ok(String::new()), "{title}");
    }
    let spoken = "the accounts the GM has are all read";
    assert!(said(spoken, "", "", true).is_err());
    let no = "no: it only says whose the accounts are";
    assert_eq!(said(spoken, no, "", true), Ok(String::new()));
    let none = "to see each step; GUESS: none";
    assert_eq!(said(SAID, none, "", true), Ok(none.to_owned()));
    for odd in [
        "no",
        "to see each step; GUESS:",
        "x; GUESS: none",
        "to see [each] step; GUESS: none",
    ] {
        assert!(said(SAID, odd, "", true).is_err(), "{odd}");
    }
    // the watchdog's own filing, whose title may quote a figure that speaks of the GM, answers
    let hook = karo_lane_facts::watch_filing::Filing::default();
    let answers = hook.answers();
    let env: Vec<(&str, &str)> = answers.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let own = asked((spoken, ""), None, (&env_of(&env), true));
    assert_eq!(own, Ok(String::new()));
}

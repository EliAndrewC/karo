use super::{is_quoted, kept, said_of, Kept};

// Would catch a task asked that quotes nobody, or one that quotes the GM in a form tasks are filed in and is not asked.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.preference_becomes_rule.
#[test]
fn a_task_is_asked_where_it_quotes_the_gm() {
    for text in [
        "one step a bullet; the GM, 2026-12-30: 'It puts too much on each'",
        "### S1 (the GM on the report, 2026-12-30: \"It puts too much\")",
        "The GM, 2026-12-30:\n\n- \"W.r.t titles\"",
        "The GM's own words, from this task's notes:\n\n> one",
    ] {
        assert!(is_quoted(text), "{text}");
    }
    for text in [
        "the GM's words in this task's notes, not here",
        "G: the GM's words; R: a page",
        "the builder says \"done\"",
    ] {
        assert!(!is_quoted(text), "{text}");
    }
}

// Would catch an answer passed that names no rule, says not how it was placed, or calls a detail words it does not give.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.preference_becomes_rule.
#[test]
fn an_answer_names_the_rule_and_its_place_or_quotes_the_detail() {
    let rule = "rule: `TASK_IS_ITS_OWN_FILE.three_parts`, weighed together with `one_file_a_task`";
    assert_eq!(kept(Some(rule)), Ok(Some(Kept::Rule)));
    let detail = "detail: \"these numbers look REALLY bad\", said of one wrong count";
    assert_eq!(kept(Some(detail)), Ok(Some(Kept::Detail)));
    assert_eq!(kept(Some("not settled: their next message")), Ok(None));
    for (said, why) in [
        (None, "8 not in the list: "),
        (Some("<x>"), "8 not answered: "),
        (Some(" "), "8 not answered: "),
        (Some("rule: `A_B.one`"), "8 names no rule, or not how"),
        (
            Some("rule: one, the same rule"),
            "8 names no rule, or not how",
        ),
        (Some("detail: all of it"), "8 has neither form: "),
        (Some("yes"), "8 has neither form: "),
    ] {
        assert!(kept(said).unwrap_err().starts_with(why), "{said:?}");
    }
    assert_eq!(said_of("words", None), None);
}

// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.preference_becomes_rule.
#[test]
fn what_the_answers_say_is_read_from_the_task_s_own_list_alone() {
    let section = "### T01 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n1. **Which rule does this serve, change or add?**\n   - **Answer**: changes A.one\n\n";
    assert!(said_of(section, None).is_some());
    assert!(said_of(section, Some("T02")).is_none());
}

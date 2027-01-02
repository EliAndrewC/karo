// What no other test of `process_idents` reached: the command line's last forms and what a few refusals say.

use serde_json::json;

use super::{cli, ident, judge, repo, GOOD};

// Would catch a change's looks said as a trigger that never comes due, and a delta's failure said with no name of the check.
// Asserts DECISION_REMEASURED_AT_TRIGGER.owed_not_refused.
#[test]
fn an_event_and_a_refusal_are_said_in_the_check_s_name() {
    let looks = format!("{}T1", super::super::owed::LOOKS);
    assert_eq!(
        super::super::event_line(&looks),
        "check-process-idents: looks: T1"
    );
    assert_eq!(
        super::super::event_line("x"),
        "check-process-idents: never due: x"
    );
    let refused = super::super::refused("a.json: full".to_owned());
    assert_eq!(refused.stderr, "check-process-idents: a.json: full\n");
}

// Would catch `--rule-history` read as a check of the tree.
#[test]
fn a_rule_s_history_with_no_rule_named_says_its_use() {
    let said = cli(&["--rule-history".to_owned()]);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let root = repo("pi-history");
    let words = ["--rule-history", "--words", "nothing-holds-this"];
    let mut args: Vec<String> = words.map(str::to_owned).to_vec();
    args.push(root.display().to_string());
    assert_eq!(cli(&args).code, 0);
}

// Would catch a trigger for looks with no task named passed as whole.
// Asserts DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed.
#[test]
fn a_looks_trigger_that_lacks_its_task_is_refused_in_the_decision_s_name() {
    let root = repo("pi-looks-form");
    let looks = json!({"kind": "looks", "rule": "one"}).to_string();
    let event = r#"{"kind": "event", "case": "the first case that arises"}"#;
    let both = format!("{looks}, {event}");
    ident(&root, "SOME_RULE", &GOOD.replace(event, &both));
    let problems = judge(&root, "2026-12-24", None).problems;
    assert!(
        problems
            .iter()
            .any(|p| p.contains("trigger 1 (looks) wants task:")),
        "{problems:?}"
    );
}

// Would catch a rule read out of the middle of a longer word.
#[test]
fn a_name_inside_a_longer_word_is_no_citation() {
    assert!(super::super::rules::in_line("AB", "xAB.rule").is_empty());
}

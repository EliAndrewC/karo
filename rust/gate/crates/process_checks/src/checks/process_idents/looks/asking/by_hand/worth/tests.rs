use karo_lane_facts::watch_filing::waiting as left;

use super::super::super::super::kept::READ;
use super::super::super::super::take::take;
use super::super::super::super::tests::{records, trigger, world};
use super::super::super::tests::Clone;
use super::super::pass;
use super::*;
use crate::checks::tests::git;

fn worth(line_to: &Value) -> Value {
    json!({"always": "no", "still": "2 cases", "cost": "1 minute a week", "line": "0 of 90", "line_to": line_to})
}

fn answer(task: &str, figure: &str, stands: &str, worth: &Value) -> String {
    json!({"task": task, "rule": "SOME_RULE.one", "figure": figure, "stands": stands, "value": 7, "how": "counted", "worth": worth})
        .to_string()
}

fn stands(c: &Clone, n: usize) -> Vec<Value> {
    let r = &records(&c.dir)[n];
    FIGURES
        .iter()
        .map(|k| r["figures"][k]["stands"].clone())
        .collect()
}

fn ident(c: &Clone) -> String {
    git(
        &c.dir,
        &[
            "show",
            "refs/heads/staging:docs/process/SOME_RULE/ident.json",
        ],
    )
}

// Would catch a true miss that is not worth its mend filed as a task, one let go with an answer missing, answers lost from the record, a miss
// let go that the next look does not ask of again, and a line found too strict left as it was.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_miss_too_small_for_a_task_is_kept_and_asked_anew() {
    let mut c = Clone::held("worth-small");
    let mut t = trigger("T1");
    // `N 7` is what the clone's commands print
    t["figures"]["used"] = json!({"by_hand": "count the uses, none is a miss"});
    c.dir = world("worth-small-one", &[t, trigger("T2")]);
    c.pass(72.0, &take).unwrap();
    c.pass(72.1, &pass).unwrap();
    let page =
        std::fs::read_to_string(karo_text::names::lane_dir(&c.common()).join("looks-read.md"))
            .unwrap();
    for part in [
        "seen 3 times or more",
        "2.20 dollars and 8 minutes",
        "`small`: a miss that stands",
    ] {
        assert!(page.contains(part), "{part}\n{page}");
    }
    let mut short = worth(&Value::Null);
    short["cost"] = json!("");
    let said = [
        answer("T1", "works", "small", &worth(&json!(8))),
        answer("T2", "works", "small", &worth(&json!(9))),
        answer("T2", "unbroken", "small", &worth(&Value::Null)),
        answer("T1", "unbroken", "small", &short),
        answer("T1", "used", "small", &worth(&json!("above 9"))),
    ];
    c.end(READ, 72.2, &said.join("\n"));
    c.pass(72.3, &pass).unwrap();
    assert_eq!(stands(&c, 0), ["small", "missed", "small"]);
    assert_eq!(
        records(&c.dir)[0]["figures"]["works"]["worth"]["still"],
        "2 cases"
    );
    let filed = left(&c.common());
    assert_eq!(filed.len(), 1);
    assert!(filed[0].mark.ends_with("unbroken"));
    let now = ident(&c);
    let v: Value = serde_json::from_str(&now).unwrap();
    let figures = &v["triggers"][1]["figures"];
    assert_eq!(figures["works"]["above"], 8);
    assert_eq!(v["triggers"][2]["figures"]["works"]["above"], 9);
    assert_eq!(
        figures["used"]["by_hand"],
        "count the uses, none is a miss; its line put right after look 2: above 9"
    );
    assert!(now.contains("a case") && now.contains("\n  \"triggers\": [\n"));
    // put in once, however often it is asked
    let again = lines_put_right(now.clone(), &records(&c.dir)[0], ("T1", "one"));
    assert_eq!(again, now);
    // once promoted, the third look judges by the new line, and asks again of what was let go
    git(
        &c.dir,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    c.pass(504.0, &take).unwrap();
    assert_eq!(stands(&c, 2), ["good", "over", "unjudged"]);
}

// Would catch a task that does not say what the miss costs.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_miss_worth_a_task_says_what_it_costs() {
    let mut c = Clone::held("worth-task");
    c.dir = world("worth-task-one", &[trigger("T1")]);
    c.pass(72.0, &take).unwrap();
    c.pass(72.1, &pass).unwrap();
    c.end(
        READ,
        72.2,
        &answer("T1", "works", "missed", &worth(&Value::Null)),
    );
    c.pass(72.3, &pass).unwrap();
    let filed = left(&c.common());
    let held = filed[0].note.contains("; what it costs: 1 minute a week");
    assert!(held, "{}", filed[0].note);
}

// Would catch a line under the figure not put right, and a word taken for a line's new number.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_strict_line_is_put_right_on_its_own_side() {
    let trigger = json!({"kind": "looks", "task": "T1", "rule": "one", "figures": {
        "works": {"target": "t", "below": 5}, "unbroken": {"target": "t", "above": 1}}});
    let ident = format!("{{\"triggers\": [\n {trigger}\n]}}\n");
    let look = json!({"look": 1, "figures": {
        "works": {"stands": "small", "worth": {"line_to": 2}},
        "unbroken": {"stands": "small", "worth": {"line_to": "lower"}}}});
    let got = super::lines_put_right(ident, &look, ("T1", "one"));
    let got: Value = serde_json::from_str(&got).unwrap();
    let figures = &got["triggers"][0]["figures"];
    assert_eq!(figures["works"]["below"], 2);
    assert_eq!(figures["unbroken"]["above"], 1);
}

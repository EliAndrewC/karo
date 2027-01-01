// What of a BLOCKED review holds a small change: its own section's, and of a review of several tasks the faults that name it.

use serde_json::{json, Value};

use super::super::super::sections::{block_digest, section_blocks, task_sections};
use super::small_blocked;
use crate::plan::tests::{feature_at, repo};

const PLAN: &str = "# Plan\n\n### D7. A table\n\nWords.\n\n### T27 (a red)\n\n**Small change.** One.\n\n### T28 (a count)\n\n**Small change.** Two.\n\n### T29 (a stub)\n\n**Small change.** Three.\n";
const KEYS: [&str; 4] = [
    "### D7. A table",
    "### T27 (a red)",
    "### T28 (a count)",
    "### T29 (a stub)",
];

fn fault(id: &str, summary: &str, why: &str) -> Value {
    json!({"id": id, "summary": summary, "why": why, "class": "narrowing", "ruling": "NOT LEGITIMATE"})
}

// Which of the three tasks `record` holds.
fn held(record: &Value) -> Vec<&'static str> {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), Some(record), "243-x");
    let sections = task_sections(PLAN);
    let mut all = vec!["T27", "T28", "T29"];
    all.retain(|t| small_blocked(&dir, t, &sections[*t]).is_some());
    all
}

// A record whose blocks a review of blocks ruled BLOCKED, its rows `rows`.
fn of_rows(rows: &[Value]) -> Value {
    let entry = json!({"sha256": "0", "verdict": "BLOCKED", "declared": "spec-fidelity"});
    let blocks: serde_json::Map<String, Value> = KEYS
        .iter()
        .map(|k| ((*k).to_owned(), entry.clone()))
        .collect();
    json!({"blocks": blocks, "tasks": {}, "block_reviews": rows})
}

fn row(keys: &[&str], faults: &[Value]) -> Value {
    json!({"blocks": keys, "verdict": "BLOCKED", "decisions": faults})
}

// Catches a small change refused for a fault of another task that one review of the whole plan found, as F535.T29's was, and one let by
// that a fault names.
// Asserts PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed.
#[test]
fn a_joint_review_holds_the_tasks_its_faults_name() {
    let within = json!({"id": "T29 Aim 1", "summary": "a stub", "class": "within"});
    let table = fault("Tasks", "T25 to T29 have no row, T28 none", "S3458 waits");
    let faults = [within, fault("T28 Aim 3", "counts again", "why"), table];
    assert_eq!(held(&of_rows(&[row(&KEYS, &faults)])), ["T28"]);
    // the same of a record that keeps earlier entries, as the standalone tasks' does: its rounds are read where they are written
    let mut kept = of_rows(&[row(&KEYS, &faults)]);
    kept["earlier"] = json!({"blocks": {}, "tasks": {}});
    assert_eq!(held(&kept), ["T28"]);
    // named by its reasons alone
    let faults = [fault("T28 Aim 3", "counts", "the same in T27")];
    assert_eq!(held(&of_rows(&[row(&KEYS, &faults)])), ["T27", "T28"]);
    // the whole plan's review keeps its faults in the record itself
    let mut whole = of_rows(&[]);
    for entry in whole["blocks"].as_object_mut().unwrap().values_mut() {
        entry.as_object_mut().unwrap().remove("declared");
    }
    assert_eq!(held(&whole), ["T27", "T28", "T29"]);
    whole["verdict"] = json!("BLOCKED");
    whole["decisions"] = json!(faults);
    assert_eq!(held(&whole), ["T27", "T28"]);
}

// Catches a fault that nobody can lay to a task letting them all by: one that names none of the tasks read, a range alone, a verdict with
// no fault or no row, and a review of one task alone, whose faults name it nowhere.
// Asserts PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed.
#[test]
fn a_fault_of_no_named_task_holds_every_task_read() {
    let all = ["T27", "T28", "T29"];
    let own = fault("T28 Aim 3", "counts", "why");
    for loose in [
        fault("D7", "the table", "S12"),
        fault("Rows", "T27-T29", ""),
    ] {
        assert_eq!(held(&of_rows(&[row(&KEYS, &[own.clone(), loose])])), all);
    }
    assert_eq!(held(&of_rows(&[row(&KEYS, &[])])), all);
    assert_eq!(held(&of_rows(&[])), all);
    // the last review of a block speaks for it, a section's own row aside
    let joint = row(&KEYS, &[own]);
    let alone = row(&KEYS[3..], &[fault("Attempts", "none named", "")]);
    assert_eq!(
        held(&of_rows(&[joint.clone(), alone.clone()])),
        ["T28", "T29"]
    );
    let mut section = alone;
    section["tasks"] = json!(["T29"]);
    assert_eq!(held(&of_rows(&[joint, section])), ["T28"]);
}

// Catches a section's own BLOCKED review passed by the line, since it gives the section's blocks no verdict, and one that holds the
// section still once its blocks are reviewed CLEAR.
// Asserts PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed.
#[test]
fn a_section_s_own_blocked_review_holds_it_until_its_blocks_are_clear() {
    let mut record = json!({"blocks": {}, "tasks": {"T28": {"verdict": "BLOCKED"}}});
    assert_eq!(held(&record), ["T28"]);
    for (key, body, _) in section_blocks(&task_sections(PLAN)["T28"]) {
        record["blocks"][key] = json!({"sha256": block_digest(&body), "verdict": "CLEAR"});
    }
    assert!(held(&record).is_empty());
}

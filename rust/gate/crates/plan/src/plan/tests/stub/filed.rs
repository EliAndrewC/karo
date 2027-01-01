// A task's own file holds its details, or a note folded in, over its unfilled stub, and the plan's reader puts them under a heading of the
// task's (`task_view::section`). They are what was asked: such a section is unwritten, gets no verdict from any review, and a CLEAR that a
// record already holds of it answers neither for the stub nor for the section written later (F535.T14, 2027-01-01).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::task_files;
use serde_json::{json, Map, Value};

use super::super::super::record::{arbiter_accept, record, record_blocks, record_task, Stop};
use super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::super::status::{block_status, task_current, unwritten};
use super::super::super::template::{details_block, stubs};
use super::super::current;
use super::review;
use crate::checks::scratch;

const OVER: [&str; 2] = [
    "**Details.**\n\nThe third group, dearest first.\n\n",
    "folded in: S3405 left 15 of the 46 turns.\n\n",
];
const TRIGGER: &str = "round:spec-fidelity|plan:375-x#T07@3";

// The feature whose plan is a shared block, its one task a file of its own that holds its details over its unfilled stub.
fn with_file(root: &Path) -> PathBuf {
    let dir = super::super::feature_at(
        root,
        Some("# plan\n\n## Shared\n\none rule.\n"),
        None,
        "375-x",
    );
    task_files(&dir, "# Tasks\n");
    std::fs::create_dir_all(dir.join("tasks")).unwrap();
    let whole = format!("---\nid: F375.T07\ntitle: The gate mended\ndescription: it is late\ntype: Check\n---\n\n{}{}", OVER[0], stubs("T07")[0]);
    std::fs::write(dir.join("tasks/F375.T07.md"), whole).unwrap();
    let ruling = json!({"trigger": TRIGGER, "ruling": "accept"});
    std::fs::write(dir.join("arbiter.jsonl"), format!("{ruling}\n")).unwrap();
    dir
}

fn plan_of(dir: &Path) -> String {
    super::super::super::once::text(&dir.join("plan.md"))
}

fn digests(plan: &str) -> Map<String, Value> {
    let all = blocks(plan).into_iter();
    all.map(|(k, b, _)| (k, json!(block_digest(&b)))).collect()
}

fn recorded(dir: &Path) -> Vec<String> {
    let all = review(dir)["blocks"].as_object().cloned();
    let keys = all.unwrap_or_default().into_iter().map(|(k, _)| k);
    keys.filter(|k| k.contains("T07")).collect()
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn no_review_gives_a_verdict_to_a_stub_under_its_task_s_details() {
    let root = scratch("plan-filed");
    let dir = with_file(&root);
    let plan = plan_of(&dir);
    assert!(plan.contains("### T07 (The gate mended)"), "{plan}");
    assert!(unwritten(&plan).contains("T07"), "{plan}");
    // the round arbiter's accept
    let got = arbiter_accept(&dir, TRIGGER, None).unwrap();
    assert!(got.tasks.is_empty() && got.blocks.is_empty(), "{got:?}");
    assert_eq!(got.unwritten, ["T07"]);
    // a review of the section itself
    let section = digest(task_sections(&plan)["T07"].as_bytes());
    let own = json!({"section_sha256": section, "decisions": []});
    let (Stop::Refused(why) | Stop::Declined(why)) =
        record_task(&dir, "T07", &own, "plan-review", None).unwrap_err();
    assert!(why.contains("T07's section is the unfilled"), "{why}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_review_of_the_plan_records_nothing_of_a_stub_under_its_task_s_details() {
    let root = scratch("plan-filed");
    let dir = with_file(&root);
    let plan = plan_of(&dir);
    // a review of the plan's blocks that was handed the stub's too, and one of the whole plan
    let named = json!({"blocks": digests(&plan), "decisions": []});
    record_blocks(&dir, &named, "spec-fidelity", None).unwrap();
    assert_eq!(review(&dir)["blocks"]["## Shared"]["verdict"], "CLEAR");
    assert_eq!(recorded(&dir), Vec::<String>::new());
    record(&dir, &current(&[], "CLEAR", &plan), "spec-fidelity", None).unwrap();
    assert_eq!(review(&dir)["blocks"]["## Shared"]["verdict"], "CLEAR");
    assert_eq!(recorded(&dir), Vec::<String>::new());
}

// Would catch F535.T14's record, left as it stands, taken for the verdict of the stub or of the section written in its place.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged, PLAN_REVIEWED_BEFORE_TICK.stub_removal_owes_nothing.
#[test]
fn a_clear_recorded_on_a_stub_answers_for_nothing_written_or_taken_out_after_it() {
    let stub = &stubs("T07")[0];
    let over = format!("### T07 (The gate mended)\n\n{}", OVER[0]);
    // the record as the accept left it: each block CLEAR, and the task
    let cleared = |plan: &str| {
        let all = blocks(plan).into_iter();
        let all: Map<String, Value> = all
            .map(|(k, b, _)| {
                let entry = json!({"sha256": block_digest(&b), "verdict": "CLEAR", "text": b});
                (k, entry)
            })
            .collect();
        let section = &task_sections(plan)["T07"];
        let task = json!({"section_sha256": digest(section.as_bytes()), "section_text": section, "verdict": "CLEAR"});
        json!({"blocks": all, "tasks": {"T07": task}})
    };
    let review = cleared(&format!("{over}{stub}"));
    let decided = |review: &Value, plan: &str| {
        let (owed, blocked) = block_status(review, plan, &BTreeSet::new(), None, "");
        let own = |k: &String| k.starts_with("### T07");
        let by_blocks = !owed.iter().chain(&blocked).any(own);
        (task_current(review, plan, "T07", None), by_blocks)
    };
    let approach =
        "<what changes, where, and how it was measured - each figure dated with its method>";
    let unfilled = |l: &&str| !l.contains('<') || l.starts_with('#');
    let bare: String = stub.split_inclusive('\n').filter(unfilled).collect();
    for left in [
        // the stub as it was, a line of it filled in, and its unfilled lines taken out
        format!("{over}{stub}"),
        format!("{over}{}", stub.replace(approach, "one latch")),
        format!("{over}{bare}"),
        // the stub taken out, the details alone left, and a section written in its place
        over.clone(),
        format!("{over}### T07 (the latch)\n\n- **Approach**: one latch on the gate.\n"),
    ] {
        assert_eq!(decided(&review, &left), (false, false), "{left}");
    }
    // a CLEAR of the section once written does stand, its details above it
    let written = format!("{over}### T07 (the latch)\n\n- **Approach**: one latch on the gate.\n");
    assert_eq!(decided(&cleared(&written), &written), (true, true));
}

// Catches a section somebody wrote taken for a stub: words of its own over the stub that open an approach or say a small change.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_section_written_over_its_stub_is_written() {
    let stub = &stubs("T07")[0];
    for own in [
        "- **Approach**: one latch on the gate.",
        "**Small change.** One latch.",
    ] {
        let block = format!("### T07 (The gate mended)\n\n{}{own}\n\n", OVER[0]);
        assert!(unwritten(&format!("{block}{stub}")).is_empty(), "{own}");
        assert!(!details_block(&block), "{own}");
    }
    for asked in OVER {
        let plan = format!("### T07 (The gate mended)\n\n{asked}{stub}");
        assert!(unwritten(&plan).contains("T07"), "{asked}");
    }
    // with no stub under them, words of any kind are the section
    assert!(unwritten("### T07 (the gate)\n\none latch.\n").is_empty());
    // but for the filed details, which are what was asked with a stub or without
    let asked = format!("### T07 (The gate mended)\n\n{}", OVER[0]);
    assert!(unwritten(&asked).contains("T07"));
}

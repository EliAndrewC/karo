// [`waits`]'s own reading of the lane's and the pool's logs: a snapshot batch formed since the last such end holds nothing, and a
// repair answered holds until `develop`'s tip has its commit.

use super::super::red::WHOLE as EVENT;
use super::{holds, last, waits, waits_by};
use crate::lines::MODE;
use serde_json::json;
use std::path::{Path, PathBuf};

// A repository with no commit, held in memory, and its git common directory: the queue's reading of a repair asks git for the tips.
fn described(tag: &str) -> (karo_gate_task_tree::told::Told, PathBuf) {
    let told = karo_gate_task_tree::told::dir(tag);
    karo_gate_core::ci::fixtures::git(&told, &["init", "-q", "-b", "main"]);
    let common = told.join(".git");
    (told, common)
}

#[test]
fn a_snapshot_batch_formed_since_the_end_holds_the_next_snapshot_no_longer() {
    let nowhere = Path::new("/nonexistent");
    let spent = json!({"event": EVENT, "batch": "lane-1", "repair": "r2"});
    // no such end on the log: nothing held
    assert!(!waits(nowhere, nowhere, (&[], EVENT), "d1"));
    // a snapshot batch after it: the end is answered, its repair never read
    let formed = json!({"event": "batch", "batch": "lane-2", "mode": MODE});
    assert!(!waits(nowhere, nowhere, (&[spent, formed], EVENT), "d1"));
}

// A repair answered by a commit `develop`'s tip lacks holds the next snapshot; one whose commit the tip has holds it no longer.
#[test]
fn a_repair_answered_on_staging_alone_holds_the_next_snapshot_until_develop_has_its_commit() {
    let (_told, common) = described("lane-spent-answered");
    let at = common.as_path();
    let spent = [json!({"event": EVENT, "batch": "lane-1", "repair": "r2"})];
    let done = json!({"utc": "u", "event": "done", "repair_of": "r2", "commit": "mend"});
    let log = at.join(karo_text::names::POOL_LOG);
    std::fs::write(log, format!("{done}\n")).unwrap();
    assert!(waits_by(at, (&spent, EVENT), &|_| false));
    assert!(!waits_by(at, (&spent, EVENT), &|c| c == "mend"));
    // a clone git cannot read holds no commit
    assert!(waits(at, at, (&spent, EVENT), "d1"));
}

// A red that named no unit ends its batch with a line of its own event: its repair open holds the next
// snapshot, and a snapshot batch formed since holds nothing.
// Asserts RED_BATCH_SEARCH.unnamed_red_not_split.
#[test]
fn the_end_of_a_red_that_names_no_unit_holds_the_next_snapshot_while_its_repair_is_open() {
    let (_told, common) = described("lane-whole-open");
    let at = common.as_path();
    let entry = crate::repairs::Entry {
        feature: "499".to_owned(),
        tasks: Vec::new(),
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: "whole-lane-1".to_owned(),
        why: karo_queue::builder_queue::repairs::staged::WHY_DEVELOP.to_owned(),
        units: Vec::new(),
        attempt: "/a/lane-1-3.log".to_owned(),
    };
    let repair = crate::repairs::file(at, "2026-12-20T00:00:00Z", &entry).unwrap();
    let whole = json!({"event": EVENT, "batch": "lane-1", "repair": repair});
    let lines = [whole.clone()];
    assert!(waits(at, at, (&lines, EVENT), "d1"));
    let formed = json!({"event": "batch", "batch": "lane-2", "mode": MODE});
    assert!(!waits(at, at, (&[whole, formed], EVENT), "d1"));
}

#[test]
fn the_last_end_holds_until_a_snapshot_batch_forms_after_it() {
    let ended = |r: &str| json!({"event": EVENT, "batch": "lane-1", "repair": r});
    let batch = |mode: &str| json!({"event": "batch", "batch": "lane-2", "mode": mode});
    assert_eq!(last(&[], EVENT), None);
    assert_eq!(last(&[batch(MODE), ended("r2")], EVENT), Some("r2"));
    assert_eq!(last(&[ended("r2"), ended("r3")], EVENT), Some("r3"));
    // a batch of another mode is no snapshot's
    assert_eq!(last(&[ended("r2"), batch("origin")], EVENT), Some("r2"));
    assert_eq!(last(&[ended("r2"), batch(MODE)], EVENT), None);
}

#[test]
fn its_repair_holds_the_next_snapshot_while_open_or_answered_off_develop() {
    let (open, closed) = (|| true, || false);
    assert!(holds(None, &open));
    // closed with no done line (`make repair-moot`)
    assert!(!holds(None, &closed));
    // answered on `staging` alone, then on `develop`
    assert!(holds(Some(false), &closed));
    assert!(!holds(Some(true), &open));
}

// Catches a snapshot formed again on a develop that an unanswered row or repair holds.
// Asserts LANDING_PROMOTES_TWICE.unowned_red_filed.
#[test]
fn an_unowned_row_and_a_repair_not_on_develop_each_hold_the_step() {
    let dir = karo_os::tempdir::TempDir::new("lane-quiet-unowned");
    let l = crate::run::bare::lane(dir.path());
    let lines = [json!({"event": "unowned", "frozen": "d"})];
    let why = super::super::quiet(&l, &lines, "d").unwrap();
    let held = why.starts_with("a first-pass row on files no change holds");
    assert!(held, "{why}");
    let done = json!({"event": "done", "repair_of": "r9", "commit": "first"});
    std::fs::write(
        dir.path().join(karo_text::names::POOL_LOG),
        format!("{done}\n"),
    )
    .unwrap();
    let lines = [json!({"event": EVENT, "repair": "r9"})];
    let why = super::super::quiet(&l, &lines, "d").unwrap();
    let held_2 = why.starts_with("the repair of a red that named no unit");
    assert!(held_2, "{why}");
}

// Catches a repair's own commit in the span that the review is not told of, and a batch line that says none or an empty list.
// Asserts WORK_COMPARED_WITH_DEVELOP.landing_from_main.
#[test]
fn a_batch_s_line_names_what_is_only_reviewed() {
    let (dir, _) = described("lane-review-only");
    let done = json!({"event": "done", "base": "staged", "repair_of": "r9", "commit": "first"});
    std::fs::write(&dir.join(karo_text::names::POOL_LOG), format!("{done}\n")).unwrap();
    assert!(super::super::review_only(&dir, &dir, "d").is_empty());
    let plain = super::super::entry("lane-1", "d", &["a"], &[]);
    assert!(plain.get(super::super::REVIEW_ONLY).is_none());
    let told = super::super::entry(
        "lane-1",
        "d",
        &["a"],
        &crate::run::bare::strings(&["first"]),
    );
    assert_eq!(told[super::super::REVIEW_ONLY], json!(["first"]));
}

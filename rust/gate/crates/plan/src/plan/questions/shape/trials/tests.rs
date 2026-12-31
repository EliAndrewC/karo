// What keeps an overhaul in its trials, over records and task files a test writes.

use std::path::Path;

use karo_records::features::shape::{Now, SHAPES};

use super::unproven;

const HEAD: &str = "| trial | piece | expected minutes | minutes | faults that count | causes |\n|---|---|---|---|---|---|\n";
const TRIALS: Now = Now {
    shape: &SHAPES[0],
    at: 2,
};

fn task(root: &Path, rel: &str) {
    let p = root.join("specs").join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, "---\ntitle: x\n---\n").unwrap();
}

// A tree with S10 open, S11 closed and T04 of feature 600 closed.
fn world() -> karo_os::tempdir::TempDir {
    let dir = karo_os::tempdir::TempDir::new("shape-trials");
    task(dir.path(), "open/standalone-tasks/S10.md");
    task(dir.path(), "closed/standalone-tasks/S11.md");
    task(dir.path(), "open/features/600-x/tasks/closed/F600.T04.md");
    dir
}

// Would catch: the trials ended after one over twice its expected time (S3324's 101 minutes among them), with no expected time, with a
// cause open on any line, or with no trial at all; and a gate that stays shut with none of these.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout.
#[test]
fn the_trials_end_only_after_a_good_one_with_its_causes_mended() {
    let dir = world();
    let said = |rows: &str| unproven(dir.path(), "600", &format!("# x\n\n{HEAD}{rows}"), TRIALS);
    for good in [
        "| 1 | S1 | 5 | 101 | 3 | S11 |\n| 2 | S2 | 5 | 10 | none | none |\n",
        "| 2 | S2 | ~5 | 9.5 (clock) | 1 | S11 (slow tests), T04, F600.T04 |\n",
        "| 2 | S2 | 5 | 4 | | |\n",
    ] {
        assert_eq!(said(good), "", "{good}");
    }
    for (bad, why) in [
        (
            "| 1 | S1 | 1.4 | 101 | 4 | none |\n",
            "the last trial, 1, took 101 minutes, more than 2 times the 1.4 expected",
        ),
        (
            "| 1 | S1 | | 101 | 4 | none |\n",
            "1, has no expected minutes",
        ),
        (
            "| 1 | S1 | 0 | 101 | 4 | none |\n",
            "1, has no expected minutes",
        ),
        ("| 1 | S1 | 5 | running | 4 | none |\n", "1, has no minutes"),
        (
            "| 1 | S1 | 5 | 9 | 4 | S10, S11 |\n| 2 | S2 | 5 | 5 | | none |\n",
            "trial 1: a known cause is not mended: S10 is open",
        ),
        (
            "| 1 | S1 | 5 | 9 | 1 | S99 |\n",
            "a known cause is not mended: ",
        ),
        (
            "| 1 | S1 | 5 | 9 | 1 | slow builds |\n",
            "`slow builds`, name no task",
        ),
        ("| 1 | S1 |\n", "1, has no expected minutes"),
        ("", "no trial is on record"),
    ] {
        assert!(said(bad).contains(why), "{bad}: {}", said(bad));
    }
    let other = "| a | b |\n|---|---|\n| 1 | 2 |\n";
    assert!(unproven(dir.path(), "600", other, TRIALS).contains("no trial is on record"));
    for (shape, at) in [(0, 1), (0, 3), (1, 2)] {
        let now = Now {
            shape: &SHAPES[shape],
            at,
        };
        assert_eq!(unproven(dir.path(), "600", "", now), "");
    }
}

// Would catch: the rollout begun with the GM's go asked for and not given.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout.
#[test]
fn a_go_asked_for_keeps_the_trials_until_it_is_written_down() {
    let dir = world();
    let said = |go: &str| {
        let text = format!("**The GM's go**: {go}\n\n{HEAD}| 1 | S1 | 5 | 5 | none | none |\n");
        unproven(dir.path(), "600", &text, TRIALS)
    };
    assert!(said("").starts_with("the GM's go is owed"));
    assert_eq!(said("2027-01-02, \"go ahead\""), "");
}

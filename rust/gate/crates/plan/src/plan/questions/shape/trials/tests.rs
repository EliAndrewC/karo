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

// The judgment of trial `n`, its evidence the file `world` writes.
fn ready(n: &str) -> String {
    format!("**Ready to roll out**: 2027-01-02, after trial {n}: no big general fault is left that would slow a fix-up; evidence: `specs/b.md`.\n")
}

// A tree with S10 open, S11 closed and T04 of feature 600 closed.
fn world() -> karo_os::tempdir::TempDir {
    let dir = karo_os::tempdir::TempDir::new("shape-trials");
    task(dir.path(), "b.md");
    task(dir.path(), "open/standalone-tasks/S10.md");
    task(dir.path(), "closed/standalone-tasks/S11.md");
    task(dir.path(), "open/features/600-x/tasks/closed/F600.T04.md");
    dir
}

// Would catch: the trials ended with no expected time, with a cause open on any line, or with no trial at all; and a gate that stays shut
// with none of these, after a slow last trial among them.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout.
#[test]
fn the_trials_end_only_after_a_good_one_with_its_causes_mended() {
    let dir = world();
    let said = |rows: &str| {
        let last = rows.lines().last().and_then(|r| r.split('|').nth(1));
        let line = ready(last.unwrap_or_default().trim());
        unproven(
            dir.path(),
            "600",
            &format!("# x\n\n{line}\n{HEAD}{rows}"),
            TRIALS,
        )
    };
    for good in [
        "| 1 | S1 | 1.4 | 101 | 4 | none |\n",
        "| 1 | S1 | 5 | 101 | 3 | S11 |\n| 2 | S2 | 5 | 10 | none | none |\n",
        "| 2 | S2 | ~5 | 9.5 (clock) | 1 | S11 (slow tests), T04, F600.T04 |\n",
        "| 2 | S2 | 5 | 4 | | |\n",
    ] {
        assert_eq!(said(good), "", "{good}");
    }
    for (bad, why) in [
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
        let line = ready("1");
        let text =
            format!("**The GM's go**: {go}\n{line}\n{HEAD}| 1 | S1 | 5 | 5 | none | none |\n");
        unproven(dir.path(), "600", &text, TRIALS)
    };
    assert!(said("").starts_with("the GM's go is owed"));
    assert_eq!(said("2027-01-02, \"go ahead\""), "");
}

// Would catch: the trials ended with no judgment written, one of an earlier trial, one that says something else, or evidence that is no
// file of the tree.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout.
#[test]
fn the_trials_end_only_on_a_judgment_of_the_last_one_with_its_evidence() {
    let dir = world();
    let said = |line: &str| {
        let rows = "| 1 | S1 | 5 | 9 | 1 | none |\n| 2 | S2 | 5 | 9 | | none |\n";
        unproven(dir.path(), "600", &format!("{line}\n{HEAD}{rows}"), TRIALS)
    };
    assert_eq!(said(&ready("2")), "");
    let good = ready("2");
    for (bad, why) in [
        (String::new(), "is empty or missing"),
        ("**Ready to roll out**:".to_owned(), "is empty or missing"),
        ("**Ready to roll out**: yes".to_owned(), "no day"),
        (good.replace("2027-01-02", "soon"), "no day"),
        (ready("1"), "does not judge the last trial, 2"),
        (
            good.replace("no big general fault is left", "all is well"),
            "does not say that no big",
        ),
        (good.replace("specs/b.md", "specs/none.md"), "no evidence"),
        (good.replace("evidence: `specs/b.md`.", ""), "no evidence"),
        (good.replace("specs/b.md", "/etc/hostname"), "no evidence"),
    ] {
        assert!(said(&bad).contains(why), "{bad}: {}", said(&bad));
        assert!(said(&bad).contains("after trial <n>"), "{}", said(&bad));
    }
}

// A `[blocking]` hand-in first in the snapshot order (`first.rs`): where the chain `develop`..`staging` holds a blocking hand-in behind other
// changes, the tier runs the prefix through it before the whole snapshot, so that what is red behind it does not hold the fix.

use serde_json::json;

use super::super::direct;
use super::direct::{bare_main, handed_in, handed_in_to, stepped, world, BLOCKING};
use super::*;

// Red where the tree lacks the blocking change's `fix.txt` (develop's own red, which only it cures) or holds `bad.txt`.
fn cured_only_by_the_fix(tree: &Path, _: &str) -> i32 {
    i32::from(!tree.join("fix.txt").exists() || tree.join("bad.txt").exists()) * 2
}

// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_blocking_hand_in_reaches_develop_and_main_before_a_red_change_behind_it() {
    let (w, origin) = world("first-cures");
    // the change before it of another feature: main takes the blocking change alone, so a pick of it must apply
    handed_in_to(&w, "78-y", "T02", "T02 an ordinary task", "x.txt");
    let b = handed_in(&w, "T01", &format!("T08 still open\n{BLOCKING}"), "fix.txt");
    handed_in(&w, "T07", "T07 another ordinary task", "bad.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    // the prefix through the blocking hand-in ran first, as the tier's first snapshot, green
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps[0]["snapshot"], b.as_str(), "{snaps:?}");
    assert_eq!(snaps[0]["first"], "77 T01");
    // main took it by the direct route at once - a pick of it alone, the change before it left to the batch, no tick commit on top
    // - and nothing after it
    let main = bare_main(&origin);
    let landed = &of(&w, direct::EVENT)[0];
    assert_eq!(main, landed["picked"].as_str().unwrap());
    assert_eq!(landed["develop"], b.as_str());
    assert_eq!(landed["pushed"], true);
    assert_eq!(landed["left"], serde_json::json!(["78 T02"]));
    // the red change behind it is one builder's, `develop` left at the fix
    assert_eq!((snaps.len(), develop_at(&w)), (2, b));
    assert_eq!(crate::repairs::read(&w.common).len(), 1);
    whole::unsearched(&w);
}

#[test]
fn a_blocking_hand_in_at_the_tip_or_alone_runs_one_snapshot_as_before() {
    let (w, _origin) = world("first-tip");
    handed_in(&w, "T02", "T02 an ordinary task", "x.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 1, "{snaps:?}");
    assert!(snaps[0]["first"].is_null());
    assert_eq!(develop_at(&w), b);
}

// Would catch `develop` moved to a prefix that holds a change the chain takes out behind it.
#[test]
fn a_prefix_holding_a_change_reverted_behind_it_is_not_taken_first() {
    let (w, _origin) = world("first-reverted");
    let bad = handed_in(&w, "T02", "T02 an ordinary task", "bad.txt");
    handed_in(&w, "T01", BLOCKING, "fix.txt");
    let side = w.root.with_file_name("hand");
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    git(&side, &["revert", "--no-edit", &bad]);
    let revert = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &revert]);
    let out = json!({"event": "revert", "branch": STAGING, "reverted": bad, "to": revert});
    let log = karo_text::names::lane_dir(&w.common).join(karo_text::names::LANE_LOG);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let had = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{had}{out}\n")).unwrap();
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    assert_eq!(of(&w, "snapshot").len(), 1);
    assert_eq!(develop_at(&w), revert);
}

// Red where the tree lacks the mend `develop` took, else as [`cured_only_by_the_fix`].
fn red_without_the_mend(tree: &Path, target: &str) -> i32 {
    if tree.join("mend.txt").exists() {
        return cured_only_by_the_fix(tree, target);
    }
    2
}

// `develop` moved by a commit of `file` that `staging` lacks, as `make promotion-fix` or a filing moves it.
fn develop_takes(w: &World, file: &str) {
    let side = w.root.with_file_name("hand");
    git(&side, &["checkout", "-q", "--detach", DEVELOP]);
    karo_gate_core::ci::fixtures::put(&side, file, "x\n");
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", &format!("develop takes {file}")]);
    git(
        &w.root,
        &["update-ref", DEVELOP, &git(&side, &["rev-parse", "HEAD"])],
    );
}

// `develop` merged into `staging`, the merge.
fn staging_takes_develop(w: &World) -> String {
    let side = w.root.with_file_name("hand");
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    git(
        &side,
        &["merge", "-q", "--no-ff", "-m", "take develop", DEVELOP],
    );
    let merge = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &merge]);
    merge
}

// Would catch the prefix run without the mend `develop` holds, red again on what was mended (check-5111, 2026-12-31).
#[test]
fn a_prefix_lacking_a_mend_of_develop_runs_on_to_the_commit_that_took_it() {
    let (w, _origin) = world("first-mend");
    handed_in(&w, "T01", &format!("T08 still open\n{BLOCKING}"), "fix.txt");
    handed_in(&w, "T02", "T02 an ordinary task", "x.txt");
    develop_takes(&w, "mend.txt");
    let merge = staging_takes_develop(&w);
    handed_in(&w, "T07", "T07 another ordinary task", "bad.txt");
    assert!(stepped(&w, &red_without_the_mend, &direct::push, &|_| Ok(
        ()
    )));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps[0]["snapshot"], merge.as_str(), "{snaps:?}");
    assert_eq!(snaps[0]["first"], "77 T01");
    // green with the mend, so `develop` and main have the fix, the red change behind it left
    assert_eq!((snaps.len(), develop_at(&w)), (2, merge));
    assert_eq!(of(&w, direct::EVENT)[0]["pushed"], true);
}

// Would catch the same where `staging` took the mend at its tip, as the promotion's repair leaves it.
#[test]
fn a_mend_taken_in_at_the_tip_leaves_the_whole_snapshot_alone_to_run() {
    let (w, _origin) = world("first-mend-tip");
    handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T02", "T02 an ordinary task", "x.txt");
    develop_takes(&w, "mend.txt");
    let merge = staging_takes_develop(&w);
    assert!(stepped(&w, &red_without_the_mend, &direct::push, &|_| Ok(
        ()
    )));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 1, "{snaps:?}");
    assert!(snaps[0]["first"].is_null());
    assert_eq!(develop_at(&w), merge);
}

// Would catch a filing on `develop`, which every hour brings, holding a blocking hand-in back behind the changes after it.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_prefix_lacking_a_filing_alone_is_taken_first_as_it_stands() {
    let (w, _origin) = world("first-filing");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T02", "T02 an ordinary task", "x.txt");
    develop_takes(&w, "specs/open/features/78-y/note.md");
    staging_takes_develop(&w);
    handed_in(&w, "T07", "T07 another ordinary task", "bad.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps[0]["snapshot"], b.as_str(), "{snaps:?}");
    assert_eq!(of(&w, "moved")[0]["snapshot"], b.as_str());
}

// Would catch a blocking hand-in whose prefix ran red taken first again at every step.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_prefix_that_ran_red_is_not_taken_first_again() {
    let (w, _origin) = world("first-tried");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    let s = handed_in(&w, "T02", "T02 an ordinary task", "x.txt");
    let d = develop_at(&w);
    let first =
        |own: &[&Value]| crate::snapshot::first::blocking(&w.common, &w.root, own, &d, &s).unwrap();
    assert_eq!(first(&[]), Some((b.clone(), "77 T01".to_owned())));
    let red = json!({"event": "run", "snapshot": b, "code": 2});
    assert_eq!(first(&[&red]), None);
}

// Would catch a second run of what another writer put onto `develop` while the prefix went to main.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
// SLOW: a whole step of the tier is run on a repository in memory, since what is asked is where the branches end up
#[test]
fn develop_moved_to_the_tip_meanwhile_ends_the_step_after_the_prefix() {
    let (w, _origin) = world("first-moved");
    let b = handed_in(&w, "T01", &format!("T08 still open\n{BLOCKING}"), "fix.txt");
    let s = handed_in(&w, "T02", "T02 an ordinary task", "x.txt");
    let push = |_: &Path, _: &str| {
        git(&w.root, &["update-ref", DEVELOP, &s]);
        Ok(())
    };
    assert!(stepped(&w, &cured_only_by_the_fix, &push, &|_| Ok(())));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 1, "{snaps:?}");
    assert_eq!(snaps[0]["snapshot"], b.as_str());
    assert_eq!(develop_at(&w), s);
}

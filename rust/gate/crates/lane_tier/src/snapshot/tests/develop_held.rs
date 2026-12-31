// `develop`'s present code in what promotion runs (`develop_held.rs`): taken into `staging` before a snapshot, and asked before a repair.

use super::direct::{handed_in, stepped, with_origin};
use super::*;
use crate::tier::LACKS;

// `branch` moved by a commit of `file` with `text`.
fn takes(w: &World, branch: &str, file: &str, text: &str) {
    let side = w.root.with_file_name("hand");
    git(&side, &["checkout", "-q", "--detach", branch]);
    karo_gate_core::ci::fixtures::put(&side, file, text);
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", &format!("{branch} takes {file}")]);
    let to = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", branch, &to]);
}

fn with_hand_in(tag: &str) -> World {
    let (w, _origin) = with_origin(World::real(tag));
    handed_in(&w, "T01", "T01 an ordinary task", "x.txt");
    w
}

fn step_with(w: &World, make: &dyn Fn(&Path, &str) -> i32) -> bool {
    stepped(w, make, &no_push, &no_mirror)
}

// Red where the tree lacks the mend.
fn unmended(tree: &Path, _: &str) -> i32 {
    i32::from(!tree.join("mend.txt").exists()) * 2
}

fn repairs(w: &World) -> usize {
    crate::repairs::read(&w.common).len()
}

// Would catch a snapshot without the repair that moved `develop` just before it (check-5111, 2026-12-31).
#[test]
fn a_develop_moved_by_a_repair_just_before_a_snapshot_is_in_that_snapshot() {
    let w = with_hand_in("held-before");
    takes(&w, DEVELOP, "mend.txt", "x\n");
    assert!(step_with(&w, &unmended));
    let snaps = of(&w, "snapshot");
    let s = snaps[0]["snapshot"].as_str().unwrap();
    assert!(holds(&w, s, "mend.txt") && holds(&w, s, "x.txt"));
    assert_eq!((snaps.len(), repairs(&w)), (1, 0));
    assert_eq!(
        (develop_at(&w), staging_at(&w)),
        (s.to_owned(), s.to_owned())
    );
}

// Would catch a check run without the mend, or a promotion that stands with nobody told, where the two do not merge.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_mend_that_does_not_merge_holds_the_snapshot_for_one_builder_with_no_check_run() {
    let w = with_hand_in("held-clash");
    takes(&w, STAGING, "mend.txt", "ours\n");
    takes(&w, DEVELOP, "mend.txt", "theirs\n");
    let at = staging_at(&w);
    assert!(step_with(&w, &|_, _| panic!("a check was run")));
    let run = &of(&w, "run")[0];
    assert_eq!(run["red"], serde_json::json!([LACKS]));
    let said = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    assert!(
        said.contains("merge develop into the tree by hand"),
        "{said}"
    );
    assert_eq!((repairs(&w), staging_at(&w)), (1, at));
}

// Would catch a builder started for a red whose mend `develop` took while the checks ran.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_red_that_develop_mended_during_the_run_starts_no_repair_and_the_next_snapshot_holds_it() {
    let w = with_hand_in("held-during");
    let make = |tree: &Path, target: &str| {
        if of(&w, "run").is_empty() {
            takes(&w, DEVELOP, "mend.txt", "x\n");
        }
        unmended(tree, target)
    };
    assert!(step_with(&w, &make));
    let row = &of(&w, "asked-mended")[0];
    assert_eq!((&row["passed"], repairs(&w)), (&Value::Bool(true), 0));
    assert_eq!(row["develop"], develop_at(&w).as_str());
    assert!(step_with(&w, &unmended));
    assert_eq!((of(&w, "snapshot").len(), repairs(&w)), (2, 0));
    assert!(holds(&w, DEVELOP, "mend.txt") && holds(&w, DEVELOP, "x.txt"));
}

// Would catch a real red dropped: one that `develop`'s new code does not mend, or that could not be asked with it.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_red_that_develop_s_new_code_does_not_mend_is_its_builder_s() {
    for (tag, file, asked) in [
        ("held-other", "other.txt", 1),
        ("held-stops", "x.txt", 0),
        ("held-filing", "specs/open/features/78-y/note.md", 0),
    ] {
        let w = with_hand_in(tag);
        let make = |_: &Path, _: &str| {
            if of(&w, "run").is_empty() {
                takes(&w, DEVELOP, file, "theirs\n");
            }
            2
        };
        assert!(step_with(&w, &make));
        assert_eq!(
            (of(&w, "asked-mended").len(), repairs(&w)),
            (asked, 1),
            "{tag}"
        );
    }
}

// Would catch a red that stands for good, neither repaired nor run on, where the runner is killed while it is asked again.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_runner_killed_while_a_red_is_asked_again_goes_on_with_the_next_snapshot() {
    let w = with_hand_in("held-killed");
    let make = |_: &Path, _: &str| {
        assert!(of(&w, "run").is_empty(), "killed");
        takes(&w, DEVELOP, "mend.txt", "x\n");
        2
    };
    let killed = std::panic::AssertUnwindSafe(|| step_with(&w, &make));
    assert!(std::panic::catch_unwind(killed).is_err());
    assert_eq!((of(&w, "run").len(), of(&w, "asked-mended").len()), (1, 0));
    assert!(step_with(&w, &unmended));
    assert_eq!((of(&w, "snapshot").len(), repairs(&w)), (2, 0));
    assert!(holds(&w, DEVELOP, "mend.txt") && holds(&w, DEVELOP, "x.txt"));
}

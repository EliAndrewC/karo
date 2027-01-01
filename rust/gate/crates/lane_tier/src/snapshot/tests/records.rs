// `staging` ahead of `develop` by records alone: `develop` moves with no snapshot and no check, but where a batch has something to say.

use serde_json::json;

use super::direct::{handed_in, stepped};
use super::*;

const LOOKS: &str = "docs/process/SOME_RULE/measurements/looks.jsonl";

fn events(w: &World) -> Vec<String> {
    let own = lines(&w.common);
    let of = own.iter().filter_map(|l| l["event"].as_str());
    of.map(str::to_owned).collect()
}

// `files` handed in as feature 77's `task`: a commit on `staging` and its `done` line.
fn hand(w: &World, task: &str, files: &[(&str, &str)]) -> String {
    let detail = format!("77 {task}");
    let side = w.root.with_file_name("hand");
    if !side.is_dir() {
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
        );
    }
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    for (f, text) in files {
        std::fs::create_dir_all(side.join(f).parent().unwrap()).unwrap();
        std::fs::write(side.join(f), text).unwrap();
    }
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", &format!("{detail}: a hand-in")]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let line = json!({"utc": karo_gate_core::record::repo::utc_now(), "event": "done", "tree": "t", "detail": detail,
        "commit": sha, "base": "staged", "handed_in": true});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    text.push_str(&line.to_string());
    text.push('\n');
    std::fs::write(&log, text).unwrap();
    sha
}

fn step_once(w: &World) -> bool {
    stepped(w, &|_, _| 0, &|_, _| Ok(()), &|_| Ok(()))
}

// The world with feature 77's tasks file on `staging` and `develop`, so a hand-in's box reads; `main` lacks it, as nothing has landed.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    handed_in(&w, "T01", "T01 a task", "");
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    w
}

// The faults of check-4926 to 4929: a merge that changes nothing, and rows of looks, each took a batch.
// Asserts FILING_STRAIGHT_TO_DEVELOP.records_start_no_batch.
#[test]
fn records_and_a_merge_that_changes_nothing_move_develop_with_no_batch() {
    let w = world("records-laid");
    let row = w.hand_in(LOOKS);
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), row);
    // a commit of develop's own tree, as the merge that follows a filing leaves
    let tree = git(&w.root, &["rev-parse", &format!("{row}^{{tree}}")]);
    let merge = git(
        &w.root,
        &["commit-tree", &tree, "-p", &row, "-m", "develop's taken"],
    );
    git(&w.root, &["update-ref", STAGING, &merge]);
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), merge);
    assert_eq!(events(&w), ["laid", "laid"]);
    assert!(!step_once(&w), "nothing is left");
}

// Catches a code change passed over with the records beside it, and a hand-in's promotion left untold.
// Asserts FILING_STRAIGHT_TO_DEVELOP.records_start_no_batch.
#[test]
fn a_file_beside_the_records_or_a_hand_in_among_them_is_run_as_a_batch() {
    let w = world("records-code");
    w.hand_in(LOOKS);
    let code = w.hand_in("a.rs");
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), code);
    let done = hand(&w, "T05", &[(".tooling/logs/x.jsonl", "{}\n")]);
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), done);
    let ran = events(&w).iter().filter(|e| *e == "snapshot").count();
    assert_eq!(ran, 2, "{:?}", events(&w));
}

// Catches a feature closed with work owed laid on `develop` unasked, and the cure of a held snapshot passed over by it, which would leave
// the status line stuck on a hold that is over.
// Asserts FILING_STRAIGHT_TO_DEVELOP.records_start_no_batch.
#[test]
fn a_tip_the_runner_would_hold_and_its_cure_are_snapshots() {
    let spec = "specs/open/features/448-y/spec.md";
    let w = world("records-held");
    let open = w.hand_in_files(&[(spec, "# Y\n\n**Status**: Open\n")]);
    git(&w.root, &["update-ref", DEVELOP, &open]);
    w.hand_in_files(&[(spec, "# Y\n\n**Status**: Done 2026-12-22 (449 T1)\n")]);
    step_once(&w);
    assert_eq!(w.tip(DEVELOP), open, "{:?}", events(&w));
    w.answered("r1");
    let cure = w.hand_in_files(&[(spec, "# Y\n\n**Status**: Open again\n")]);
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), cure);
    let ran = events(&w);
    assert!(!ran.contains(&"laid".to_owned()), "{ran:?}");
    assert_eq!(ran.iter().filter(|e| *e == "snapshot").count(), 2);
}

// Catches `develop` taken back from another writer that moved it as the records were read.
// Asserts FILING_STRAIGHT_TO_DEVELOP.records_start_no_batch.
#[test]
fn a_develop_moved_meanwhile_is_left_where_it_stands() {
    let w = world("records-moved");
    let d = w.tip(DEVELOP);
    let s = w.hand_in(LOOKS);
    git(&w.root, &["checkout", "-q", "--detach", &d]);
    commit(&w.root, "other.rs", "x\n");
    let other = git(&w.root, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", DEVELOP, &other]);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &[],
        tree: &|c: &str| brought(&w.common, c),
        make: &|_: &Path, _: &str, _: &Path| 0,
        together: None,
        push: &|_: &Path, _: &str| Ok(()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    let laid = crate::snapshot::records::laid(&tier, &w.root, &[], (&s, &d));
    assert_eq!(laid, Ok(false));
    assert_eq!(w.tip(DEVELOP), other);
    assert!(events(&w).is_empty(), "{:?}", events(&w));
}

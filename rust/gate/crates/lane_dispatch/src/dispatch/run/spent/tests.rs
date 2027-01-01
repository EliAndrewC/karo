// Would catch the work run out with the session told nothing, told at every sweep, told while a builder is at work or promotion runs, or
// not told when it runs out anew; and the GM told that work runs short before the session has checked their goals.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_gate_task_base::testkit::OPEN_SPEC;
use karo_gate_task_brief::pool_hold::goals::{self, Goals};
use karo_lane::lane_wake::take_unread;
use karo_lane::pool_hold;
use karo_lane::tiers::{set, BUILDER_COUNT, RUN_DISPATCH};
use karo_text::builder_pool::{self, Tree};
use serde_json::json;

use super::super::handouts;
use super::super::several::NO_PICK;
use super::super::tests::{designate, moves_named, BY};
use super::{check, said, Check, OPENS, OUT};
use crate::dispatch::stand::{git, repo, Stand};
use crate::{log, moves};

const NOW: &str = "2026-12-31T05:32:00Z";
const LATER: &str = "2026-12-31T06:00:00Z";

// A clone of two builders whose one task is held for the GM, its trees b1 and b2 free.
fn world(tag: &str) -> (Stand, PathBuf) {
    let (t, common) = repo(tag);
    let dir = "specs/open/features/451-x";
    karo_gate_core::ci::fixtures::tasks(t.path(), dir, &["T1 docs/f1.md"]);
    put(t.path(), &format!("{dir}/spec.md"), OPEN_SPEC);
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-qm", "tasks"]);
    git(t.path(), &["branch", "-f", "staging"]);
    set(t.path(), BUILDER_COUNT, "2", BY).unwrap();
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    pool(&t, &common, 0);
    hold(&common);
    (t, common)
}

fn hold(common: &Path) {
    pool_hold::set(common, &["451 T1".to_owned()], "the GM's talk", NOW).unwrap();
}

// The first `held` of the two trees at work, each at a task with no box.
fn pool(t: &Stand, common: &Path, held: usize) {
    let trees = (1..=2).map(|n| {
        let tree = t.path().join(format!("b{n}"));
        std::fs::create_dir_all(&tree).unwrap();
        let word = |w: &str| {
            if n <= held {
                w.to_owned()
            } else {
                String::new()
            }
        };
        Tree {
            tree,
            feature: word("451-x"),
            tasks: if n <= held {
                vec![format!("T5{n}")]
            } else {
                Vec::new()
            },
            since: word("2026-12-31T04:00:00Z"),
        }
    });
    builder_pool::write(common, &trees.collect::<Vec<_>>()).unwrap();
}

// The line a sweep that picked nothing for `open` places says, if any.
fn sweep(common: &Path, open: usize) -> Option<String> {
    let made = said(common, NOW, (NO_PICK, open), false);
    made.iter()
        .find_map(|l| l["line"].as_str().map(str::to_owned))
}

// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn work_run_out_is_said_once_and_again_only_after_new_work() {
    let (t, common) = world("s3310-all");
    // a task that can start is no end of the work
    pool_hold::clear_all(&common, "a test").unwrap();
    assert_eq!(sweep(&common, 2), None);
    hold(&common);
    let line = sweep(&common, 2).unwrap();
    assert!(line.starts_with(OPENS), "{line}");
    let held = line.contains("no builder is at work") && line.contains(goals::PAGE);
    assert!(held, "{line}");
    assert!(take_unread(&common).iter().any(|l| l.starts_with(OPENS)));
    assert_eq!(sweep(&common, 2), None);
    // a builder at work says nothing more, and its end is told anew
    pool(&t, &common, 1);
    assert_eq!(sweep(&common, 1), None);
    assert_eq!(sweep(&common, 1), None);
    pool(&t, &common, 0);
    assert!(sweep(&common, 2).is_some());
    assert_eq!(sweep(&common, 2), None);
}

// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn places_empty_beside_a_builder_are_said_once_till_the_work_has_run_out_whole() {
    let (t, common) = world("s3310-part");
    pool(&t, &common, 1);
    let line = sweep(&common, 1).unwrap();
    let held = line.contains("in part - 1 of 2 builders' places stand empty");
    assert!(held, "{line}");
    assert_eq!(sweep(&common, 1), None);
    // every place filled, then one empty again
    let filled_and_one_ends = || {
        pool(&t, &common, 2);
        assert_eq!(sweep(&common, 0), None);
        pool(&t, &common, 1);
        sweep(&common, 1)
    };
    assert_eq!(filled_and_one_ends(), None);
    // the last builder's end is said, and then a part again once all were filled
    pool(&t, &common, 0);
    assert!(sweep(&common, 2).unwrap().contains("no builder is at work"));
    pool(&t, &common, 1);
    assert_eq!(sweep(&common, 1), None);
    assert!(filled_and_one_ends().unwrap().contains("in part"));
}

// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn a_pause_a_promotion_or_a_sweep_that_did_not_look_says_nothing() {
    let (_t, common) = world("s3310-quiet");
    assert!(said(&common, NOW, ("no room in memory", 2), false).is_empty());
    assert_eq!(sweep(&common, 0), None);
    pool_hold::pause(&common, "the GM", NOW).unwrap();
    assert_eq!(sweep(&common, 2), None);
    pool_hold::resume(&common).unwrap();
    let batch = json!({"batch": "461-1"});
    log::append(&common, NOW, "batch", &batch).unwrap();
    assert_eq!(sweep(&common, 2), None);
    log::append(&common, NOW, "landed", &batch).unwrap();
    assert!(sweep(&common, 2).is_some());
}

// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn the_gm_hears_that_work_runs_short_once_the_goals_are_checked() {
    let (t, common) = world("s3310-held");
    designate(&common, &["451 T1"], "d1");
    let short = || moves_named(&common, super::super::short::SHORT).len();
    let _ = handouts(&common, &|_| None, NOW);
    assert_eq!((moves_named(&common, OUT).len(), short()), (1, 0));
    let answer = Goals {
        checked: LATER.to_owned(),
        none: "the talk alone is left".to_owned(),
        ..Goals::default()
    };
    goals::write(&common, &answer).unwrap();
    let _ = handouts(&common, &|_| None, LATER);
    assert_eq!((moves_named(&common, OUT).len(), short()), (1, 1));
    let told = take_unread(&common);
    let told = told
        .iter()
        .find(|l| l.contains("the designated work runs short"))
        .unwrap();
    assert!(told.contains("the talk alone is left"), "{told}");
    // a builder started since asks for a new check
    let begun = json!({"move": super::DISPATCHED, "task": "451 T1", "agent_log": "x"});
    log::append(&common, "2026-12-31T06:30:00Z", moves::MOVE, &begun).unwrap();
    assert_eq!(stands(&t, &common), Check::Free);
}

// Would catch the notice held for good in the other project worked, whose sweeps make one start each and are asked for by this one's runner.
// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn a_sweep_of_one_start_asks_for_the_check_its_notice_waits_for() {
    let (_t, common) = world("s3310-bound");
    designate(&common, &["451 T1"], "d1");
    let one = |now: &str| {
        let _ = super::super::other::one(&common, &|_| None, now);
        let short = moves_named(&common, super::super::short::SHORT).len();
        (moves_named(&common, OUT).len(), short)
    };
    assert_eq!(one(NOW), (1, 0));
    let answer = Goals {
        checked: LATER.to_owned(),
        none: "seen".to_owned(),
        ..Goals::default()
    };
    goals::write(&common, &answer).unwrap();
    assert_eq!(one(LATER), (1, 1));
    // a pool with no tree has no place to be empty, and is asked nothing
    let (t, common) = world("s3310-treeless");
    builder_pool::write(&common, &[]).unwrap();
    assert_eq!(stands(&t, &common), Check::Free);
}

// How the check stands by the ranking as it is now.
fn stands(t: &Stand, common: &Path) -> Check {
    let r = karo_queue::builder_queue::policy::ranked(t.path(), "");
    check(common, t.path(), &r)
}

// Would catch the GM told nothing, for want of a check nobody was asked for, while some tasks can start or before a place is empty.
// Asserts POOL_TREES_KEPT_BUSY.designated_short_said, POOL_TREES_KEPT_BUSY.dry_list_said.
#[test]
fn a_notice_waits_for_a_check_that_is_owed_and_for_no_other() {
    let (t, common) = world("s3310-free");
    // nothing can start and no builder is at work: a sweep is sure to ask, as after a promotion
    assert_eq!(stands(&t, &common), Check::Owed);
    // every place filled: said ahead of the empty place
    pool(&t, &common, 2);
    assert_eq!(stands(&t, &common), Check::Free);
    // one place empty beside a builder is asked for; once asked it waits for the answer, whatever can start since
    pool(&t, &common, 1);
    assert_eq!(stands(&t, &common), Check::Owed);
    assert!(sweep(&common, 1).is_some());
    pool_hold::clear_all(&common, "a test").unwrap();
    assert_eq!(stands(&t, &common), Check::Owed);
    let answer = Goals {
        checked: LATER.to_owned(),
        none: "seen".to_owned(),
        ..Goals::default()
    };
    goals::write(&common, &answer).unwrap();
    assert!(matches!(stands(&t, &common), Check::Found(f) if f.contains("seen")));
    // a task of two places can start, and none was ever asked
    let (t, common) = world("s3310-one");
    pool_hold::clear_all(&common, "a test").unwrap();
    designate(&common, &["451 T1"], "d1");
    assert_eq!(stands(&t, &common), Check::Free);
    let _ = handouts(&common, &|_| None, NOW);
    let short = moves_named(&common, super::super::short::SHORT).len();
    assert_eq!((moves_named(&common, OUT).len(), short), (0, 1));
}

// Would catch the goals unasked for where the session starts the builders itself, the line said while it has a stopped task to brief
// again, and a builder the runner started before the setting moved, its end read by nobody, taken for one at work for good.
// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn the_session_that_starts_the_builders_is_asked_too() {
    let (t, common) = world("s3320-session");
    set(t.path(), RUN_DISPATCH, "session", BY).unwrap();
    let one_task = |n: usize| {
        pool(&t, &common, n);
        let mut trees = builder_pool::read(&common);
        for tree in trees.iter_mut().filter(|t| !t.free()) {
            tree.feature = "451".to_owned();
            tree.tasks = vec!["T1".to_owned()];
        }
        builder_pool::write(&common, &trees).unwrap();
    };
    let outs = || {
        let _ = handouts(&common, &|_| None, NOW);
        moves_named(&common, OUT).len()
    };
    // a wind-down, and a task that can start, are no end of the work
    let hold_all = karo_lane::lane_hold::Hold {
        utc: NOW.to_owned(),
        reason: "a test".to_owned(),
        who: "the GM".to_owned(),
        wind_down: true,
    };
    karo_lane::lane_hold::write(&common, &hold_all).unwrap();
    assert_eq!(outs(), 0);
    karo_lane::lane_hold::remove(&common).unwrap();
    pool_hold::clear_all(&common, "a test").unwrap();
    assert_eq!(outs(), 0);
    // its builder stopped short: the task is the session's to brief again
    one_task(1);
    let tree = t.path().join("b1");
    let brief = json!({"utc": "2026-12-31T04:00:00Z", "event": "brief", "tree": tree, "hand": true, "kind": "fix"});
    let log_at = common.join(karo_text::names::POOL_LOG);
    std::fs::write(&log_at, format!("{brief}\n")).unwrap();
    assert_eq!(outs(), 0);
    // on hold it is no one's, and a start of the runner's with no end read is no builder
    hold(&common);
    let begun =
        json!({"move": super::DISPATCHED, "task": "451 T1", "agent_log": "x", "builder": tree});
    log::append(&common, NOW, moves::MOVE, &begun).unwrap();
    assert_eq!((outs(), outs()), (1, 1));
    let told = take_unread(&common);
    let told = told.iter().filter(|l| l.starts_with(OPENS));
    let told: Vec<_> = told.collect();
    assert!(told.len() == 1 && told[0].contains(goals::PAGE), "{told:?}");
    // told anew only once a builder has worked since
    std::fs::write(&log_at, "").unwrap();
    assert_eq!((outs(), outs()), (2, 2));
    one_task(0);
    assert_eq!((outs(), outs()), (3, 3));
}

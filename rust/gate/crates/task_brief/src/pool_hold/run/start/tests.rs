use karo_gate_core::ci::fixtures::{put, task_files};
use karo_lane::pool_hold::{self, designated, Pause};
use karo_lane::tiers;

use super::run;
use crate::told::layout_world;
use crate::world::common_of;

const UTC: &str = "2026-12-30T16:11:00Z";
const GM: &str = "start individual tasks even above the threshold";

fn soft() -> Pause {
    Pause {
        start: Vec::new(),
        reason: "the weekly soft cap is reached".to_owned(),
        utc: UTC.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "s3088-none".to_owned(),
            usage: 100.0,
            cap: 100.0,
            resets: None,
        }),
    }
}

fn world(tag: &str) -> (crate::told::Told, std::path::PathBuf) {
    let (dir, root) = layout_world(tag);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 after T02\n- [x] T09 done\n",
    );
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n",
    );
    (dir, root)
}

// The lane's runner hands the tasks out.
fn runner(root: &std::path::Path) {
    let by = tiers::By {
        why: "the trial of S3088",
        who: "test",
        utc: UTC,
    };
    tiers::set(root, tiers::RUN_DISPATCH, "runner", by).unwrap();
}

// Catches a refusal that lifts a hold or starts a task all the same.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn what_cannot_be_started_is_refused_and_changes_nothing() {
    let (_dir, root) = world("pool-start-no");
    let common = common_of(&root);
    let held = ["9001 T01".to_owned()];
    pool_hold::set(&common, &held, "wait for the go", "t").unwrap();
    let no = |words: &str, gm: &str, why: &str| {
        let r = run(&root, (words, gm, false), UTC);
        assert_eq!(r.code, 2, "{}", r.stdout);
        assert!(r.stderr.contains(why), "{}", r.stderr);
    };
    no("9001 T01", GM, "no pause of the weekly soft cap");
    pool_hold::pause(&common, "the GM's stop", UTC).unwrap();
    no("9001 T01", GM, "no pause of the weekly soft cap");
    pool_hold::pause_as(&common, &soft()).unwrap();
    no("9001 T01", " ", "GM=");
    no("9001", GM, "9001 is no task");
    no("9001 T09", GM, "9001 T09 is done");
    no("9001 T01 T77", GM, "9001 T77 has no open box");
    assert_eq!(pool_hold::recorded(&common).len(), 1);
    assert!(pool_hold::paused(&common).unwrap().start.is_empty());
}

// Catches a named task still held, or left outside the designated work or the run list, where the runner would never be offered it.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn a_named_task_is_let_go_and_taken_in_where_only_some_work_is_offered() {
    let (_dir, root) = world("pool-start-in");
    let common = common_of(&root);
    runner(&root);
    let ask = |words: &str, clear| {
        let r = run(&root, (words, GM, clear), UTC);
        assert_eq!(r.code, 0, "{}", r.stderr);
        r.stdout
    };
    pool_hold::pause_as(&common, &soft()).unwrap();
    assert!(ask("", false).contains("no task is started"));
    let held = ["9001 T01".to_owned()];
    pool_hold::set(&common, &held, "wait for the go", "t").unwrap();
    let d = designated::Designated {
        last: vec!["9001 T01".to_owned()],
        ..designated::Designated::default()
    };
    designated::change(&common, |was| *was = Some(d)).unwrap();
    let said = ask("9001 T01", false);
    assert!(said.contains("9001 T01 lifted from"), "{said}");
    assert!(said.contains("9001 T01 - the runner starts it"), "{said}");
    let d = designated::read(&common).unwrap();
    assert_eq!((d.names, d.last), (vec!["9001 T01".to_owned()], Vec::new()));
    assert!(ask("", false).contains("9001 T01 - the runner starts it"));
    // under a run list it goes to the head; one that waits on another is said to
    designated::change(&common, |was| *was = None).unwrap();
    let list = [("9001 T02".to_owned(), None)];
    pool_hold::run::set(&common, &list, ("the run", UTC), (false, 2, 10)).unwrap();
    let said = ask("9001 T01 T03", false);
    assert!(said.contains("9001 T03 - not offered now: "), "{said}");
    let tasks = pool_hold::run::list(&common).unwrap().tasks;
    assert_eq!(tasks, ["9001 T01", "9001 T03", "9001 T02"]);
    // one done since is said so, and all are taken off at once
    let dir = root.join("specs/open/features/9001-x");
    task_files(&dir, "- [x] T01 one\n- [ ] T02 two\n- [ ] T03 after T02\n");
    assert!(ask("", false).contains("9001 T01 - done"));
    assert!(ask("", true).contains("no task is started"));
    assert!(pool_hold::paused(&common).unwrap().start.is_empty());
    // with neither standing there is nothing to take it into
    pool_hold::run::clear(&common).unwrap();
    let said = ask("9001 T02", false);
    assert!(said.contains("9001 T02 - the runner starts it"), "{said}");
}

// Catches a start promised of a task the runner's walk leaves, which would then wait with nobody told.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn a_task_the_runner_leaves_is_said_not_to_be_started() {
    let (_dir, root) = world("pool-start-left");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 one\n- [ ] T02 [kind: docs/map] the wells\n- [ ] T03 tick T09 (make tick)\n",
    );
    pool_hold::pause_as(&common_of(&root), &soft()).unwrap();
    let ask = || run(&root, ("9001 T01 T02 T03", GM, false), UTC).stdout;
    let said = ask();
    let by_hand = said.matches("the session hands tasks out").count();
    assert_eq!(by_hand, 3, "{said}");
    runner(&root);
    let said = ask();
    assert!(said.contains("9001 T01 - the runner starts it"), "{said}");
    let held = said.contains("9001 T02 - not started by this: research");
    assert!(held, "{said}");
    let held_2 = said.contains("9001 T03 - not started by this: it only ticks");
    assert!(held_2, "{said}");
}

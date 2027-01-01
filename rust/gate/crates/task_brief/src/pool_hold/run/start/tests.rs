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
        one_by_one: false,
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
    no("9001 T01", " ", "GM=");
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

// Catches tasks put first in another order than the GM gave, one left held or outside the designated work, and one named where no list stands.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn with_no_pause_the_tasks_go_to_the_front_of_the_queue_in_the_order_given() {
    let (_dir, root) = world("pool-start-front");
    let common = common_of(&root);
    let held = ["9001 T02".to_owned()];
    pool_hold::set(&common, &held, "wait for the go", "t").unwrap();
    let ask = |words: &str| {
        let r = run(&root, (words, GM, false), UTC);
        assert_eq!(r.code, 0, "{}", r.stderr);
        r.stdout
    };
    let said = ask("9001 T02 T01");
    let last = "at the front of the queue, in this order: 9001 T02, 9001 T01\n";
    assert!(said.ends_with(last), "{said}");
    assert_eq!(
        pool_hold::run::standing_priority(&common),
        ["9001 T02", "9001 T01"]
    );
    assert!(pool_hold::recorded(&common).is_empty());
    let marks = pool_hold::named::read(&common);
    assert!(marks.len() == 2 && marks.iter().all(|m| m.words == GM));
    // under a run list they are its head
    let list = ["9001 T03", "9001 T01"].map(|n| (n.to_owned(), None));
    pool_hold::run::set(&common, &list, ("the run", UTC), (false, 2, 10)).unwrap();
    ask("9001 T02 T01");
    let tasks = pool_hold::run::list(&common).unwrap().tasks;
    assert_eq!(tasks, ["9001 T02", "9001 T01", "9001 T03"]);
    pool_hold::run::clear(&common).unwrap();
    // beside designated work they join it, since nothing outside it is offered
    designated::change(&common, |was| {
        *was = Some(designated::Designated::default());
    })
    .unwrap();
    ask("9001 T01");
    assert_eq!(designated::read(&common).unwrap().names, ["9001 T01"]);
    // what make prioritize refuses is the answer, and nothing is said to start
    std::fs::remove_file(common.join(pool_hold::run::PRIORITY_FILE)).ok();
    std::fs::create_dir(common.join(pool_hold::run::PRIORITY_FILE)).unwrap();
    let r = run(&root, ("9001 T01", GM, false), UTC);
    assert_eq!(r.code, 2, "{}", r.stdout);
    assert!(r.stderr.contains("not written"), "{}", r.stderr);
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

// Catches a task told to wait for a builder that no wait will start: one its brief refuses as built already, and any while every handout is
// refused for the clone itself.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn a_task_built_already_and_a_clone_refused_every_handout_each_say_so() {
    let (_dir, root) = world("pool-start-built");
    let common = common_of(&root);
    runner(&root);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 one: red on key ff8983905809d86d\n- [ ] T02 two\n",
    );
    put(
        &root,
        ".tooling/logs/guard-messages.tsv",
        "key\tverdict\tchars\tguard\tkind\tby\tover\thead\nff8983905809d86d\tPASS\t387\tx\trefuse\tad2f28\t\tBLOCKED\n",
    );
    let names = ["9001 T01", "9001 T02"].map(str::to_owned);
    let why = || super::kept_back(&root, &common, &names);
    let said = why();
    let built = said[0].as_deref().unwrap_or_default();
    assert!(built.contains("built already (9001 T01"), "{said:?}");
    assert_eq!(said[1], None);
    karo_lane::clone_refused::record(&common, "builder-tree: no staging").unwrap();
    let said = why();
    let every = said[1].as_deref().unwrap_or_default();
    let held = every.contains("refuses every take") && every.contains("no staging");
    assert!(held, "{said:?}");
}

use karo_gate_core::ci::fixtures::{put, task_files};
use karo_lane::pool_hold::mode::{read, Mode};
use karo_lane::pool_hold::{self, designated, Pause};

use super::run;
use crate::told::layout_world;
use crate::world::common_of;

const UTC: &str = "2026-12-31T16:11:00Z";
const GM: &str = "back to the backlog";

fn world(tag: &str) -> (crate::told::Told, std::path::PathBuf) {
    let (dir, root) = layout_world(tag);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 one\n- [x] T09 done\n",
    );
    let spec = "# X\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n";
    put(&root, "specs/open/features/9001-x/spec.md", spec);
    (dir, root)
}

// Catches a mode changed with no word of the GM's, and a refused change that ends the run list all the same.
// Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
#[test]
fn a_refused_change_says_why_and_sets_nothing() {
    let (_dir, root) = world("work-mode-no");
    let common = common_of(&root);
    let list = [("9001 T01".to_owned(), None)];
    pool_hold::run::set(&common, &list, ("the run", UTC), (false, 2, 10)).unwrap();
    let unset = |_: &str| None::<String>;
    assert_eq!(unset("WORK_MODE_SET"), None);
    let no = |set: &str, work: &str, gm: &str, why: &str| {
        let r = run(&root, (set, work, gm), &unset, UTC);
        assert_eq!(r.code, 2, "{}", r.stdout);
        assert!(r.stderr.contains(why), "{}", r.stderr);
        assert!(pool_hold::run::list(&common).is_some());
    };
    no("critical", "", GM, "is no mode");
    no("", "", GM, "is no mode");
    no("BACKLOG", "", "", "GM=");
    no("BACKLOG", "9001 T01", GM, "WORK= names the work");
    no("DESIGNATED", "", GM, "nothing is designated");
    no("DESIGNATED", "9001 T09", GM, "9001 T09 is done");
}

fn ask(root: &std::path::Path, set: &str, work: &str, gm: &str) -> String {
    let r = run(root, (set, work, gm), &|_| None, UTC);
    assert_eq!(r.code, 0, "{}", r.stderr);
    r.stdout
}

// Catches a mode set that leaves what the last one stood on.
// Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
#[test]
fn a_mode_set_is_the_mode_that_stands() {
    let (_dir, root) = world("work-mode");
    let common = common_of(&root);
    let ask = |set: &str, work: &str, gm: &str| ask(&root, set, work, gm);
    assert!(ask("", "", "").starts_with("MODE OF WORK: BACKLOG"));
    let list = [("9001 T01".to_owned(), None)];
    pool_hold::run::set(&common, &list, ("the run", UTC), (false, 2, 10)).unwrap();
    let set = ask("DESIGNATED", "9001 T01", GM);
    let held = set.contains("\nMODE OF WORK: DESIGNATED - only the designated");
    assert!(held, "{set}");
    assert!(pool_hold::run::list(&common).is_none());
    // the designation stands under ONE BY ONE, and is there again after it
    assert!(ask("one by one", "", GM).contains("(the GM set it)"));
    let resumed = super::super::resume(&root).stdout;
    let held_2 = resumed.contains("no pause stands but the mode ONE BY ONE");
    assert!(held_2, "{resumed}");
    ask("DESIGNATED", "", GM);
    assert_eq!(designated::read(&common).unwrap().names, ["9001 T01"]);
    assert!(pool_hold::paused(&common).is_none());
}

// Catches the cap's pause or the GM's stop ended by a mode set beneath it, and that mode said to stand.
// Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
#[test]
fn a_mode_set_under_a_pause_waits_for_its_end() {
    let (_dir, root) = world("work-mode-under");
    let common = common_of(&root);
    designated::change(&common, |d| *d = Some(designated::Designated::default())).unwrap();
    let soft = Pause {
        reason: "the cap".to_owned(),
        utc: UTC.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "s3441-none".to_owned(),
            usage: 100.0,
            cap: 100.0,
            resets: None,
        }),
        start: Vec::new(),
        one_by_one: false,
    };
    pool_hold::pause_as(&common, &soft).unwrap();
    let under = ask(&root, "BACKLOG", "", GM);
    let held = under.contains("BACKLOG is set beneath the soft cap's pause");
    assert!(held, "{under}");
    assert!(under.contains("MODE OF WORK: ONE BY ONE"), "{under}");
    // nor does a way through ONE BY ONE lose the cap's pause
    ask(&root, "ONE BY ONE", "", GM);
    ask(&root, "BACKLOG", "", GM);
    assert!(pool_hold::paused(&common).unwrap().soft_cap.is_some());
    pool_hold::pause(&common, "the GM's stop", UTC).unwrap();
    assert!(ask(&root, "BACKLOG", "", GM).contains("The pool is paused (the GM's stop)"));
    assert_eq!(read(&common), Mode::Backlog);
    assert!(designated::recorded(&common).is_none());
}

// Would catch a mode set over designated work that could not be written.
// Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
#[test]
fn a_designation_that_cannot_be_written_refuses_the_mode() {
    let (_dir, root) = world("work-mode-unwritten");
    let common = common_of(&root);
    std::fs::create_dir_all(
        common
            .join(karo_lane::pool_hold::designated::FILE)
            .join("x"),
    )
    .unwrap();
    let env = |_: &str| None::<String>;
    assert_eq!(env("WORK_MODE_SET"), None);
    let r = run(&root, ("DESIGNATED", "9001 T01", GM), &env, UTC);
    assert_eq!(r.code, 2, "{}", r.stdout);
}

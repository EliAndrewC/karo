// TWO PROJECTS WORKED AT ONCE, EACH WITH A PROMOTION OF ITS OWN: the same task handed in and the same branch names in both. Each has its
// branches, repairs, hold, runner and log in its own git directory, so what stops one's promotion leaves the other's landing.

use karo_gate_lane_base::check_lock;
use karo_lane::lane_hold::{self, Hold};
use karo_queue::builder_queue::repairs;

use super::{ask, handed, World, DEVELOP, STAGING};
use crate::run::bare::fake;

// `f` the project that holds the tools and `o` the other one worked, by the list in `f`'s tree.
fn worked(f: &World, o: &World) {
    let row = |n: &str, w: &World| {
        let at = w.root.display();
        format!("[projects.{n}]\npath = \"{at}\"\nfolder = \"{n}\"\n")
    };
    let (own, other) = (row("f", f), row("o", o));
    let list = format!("shared = \"/host\"\nfactory = \"f\"\nother = \"o\"\n{own}{other}");
    let clone = karo_lane_facts::knobs::clone_of(&f.common);
    let at = ".settings/project/projects.toml";
    karo_gate_core::ci::fixtures::put(&clone, at, &list);
    let pair = karo_lane::pair::of(&f.common).unwrap();
    assert!(pair.is_other(&o.common) && !pair.is_other(&f.common));
}

// The promotion of `bad` goes red and its lane is wound down, then its runner is stopped at once while `good`'s check runs.
fn one_stands_and_the_other_lands(bad: &World, good: &World) {
    for w in [bad, good] {
        handed(&w.hand_in());
        fake(&w.common, check_lock::LOCK);
    }
    let before = bad.tip(DEVELOP);
    assert!(bad.promote_by(&|_, _| 1));
    assert_eq!(bad.tip(DEVELOP), before);
    assert_eq!(repairs::open(&bad.common).len(), 1);
    assert!(
        repairs::open(&good.common).is_empty(),
        "a red charged to the other"
    );
    let hold = Hold {
        utc: "2026-12-31T05:00:00Z".to_owned(),
        reason: "its red is looked at".to_owned(),
        who: "t".to_owned(),
        wind_down: true,
    };
    lane_hold::write(&bad.common, &hold).unwrap();
    let was = crate::log::read(&bad.common).len();
    let stopped = || {
        let said = ask(&["stop", "--now", "--tier", "check"], &bad.root);
        assert_eq!(said.code, 0, "{}", said.stderr);
    };
    assert!(good.promote_during(&stopped));
    assert!(check_lock::holder(&bad.common).is_none());
    assert!(
        check_lock::holder(&good.common).is_some(),
        "both runners stopped"
    );
    assert_eq!(good.tip(DEVELOP), good.tip(STAGING));
    assert_eq!(bad.tip(DEVELOP), before);
    // the landing is written on its own project's log alone: the other's has its stop's line
    let lines = crate::log::read(&bad.common);
    assert!(lines[was..].iter().all(|l| l["event"] == "stop"));
    let lands = |w: &World| {
        crate::log::read(&w.common)
            .iter()
            .any(|l| l["event"] == "moved")
    };
    assert!(lands(good) && !lands(bad));
    let _ = ask(&["stop", "--now", "--tier", "check"], &good.root);
}

// Would catch a project's red, hold or stopped runner read by the other's promotion, and either's log or repairs written by the other.
// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
#[test]
fn a_red_a_hold_or_a_stopped_run_in_one_project_leaves_the_other_s_landing() {
    for (n, factory_stands) in [("factory", true), ("other", false)] {
        let f = World::new(&format!("flow-two-{n}-f"));
        let o = World::new(&format!("flow-two-{n}-o"));
        worked(&f, &o);
        let (bad, good) = if factory_stands { (&f, &o) } else { (&o, &f) };
        one_stands_and_the_other_lands(bad, good);
    }
}

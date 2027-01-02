use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use karo_lane::pool_hold::category::Covers;
use karo_lane::pool_hold::Held;
use karo_queue::builder_queue::policy::held::Crates;
use karo_queue::builder_queue::Entry;

use crate::turns::said::Theirs;

use super::{pieces, Ground, Kept, Moment, Told};

const HELD_AT: &str = "2026-12-28T05:00:00Z";

fn hold(name: &str, reason: &str) -> Held {
    Held {
        name: name.to_owned(),
        reason: reason.to_owned(),
        utc: HELD_AT.to_owned(),
        until: None,
        on: Vec::new(),
        covers: None,
        was: Vec::new(),
    }
}

fn kept(ground: &Ground, line: &str, open: &[&str], urgent: bool) -> Option<Kept> {
    let held = Entry {
        paths: vec!["scripts/make/lane.mk".to_owned()],
        ..Entry::default()
    };
    let m = Moment {
        at: karo_os::iso::epoch("2026-12-28T06:00:00Z"),
        open: &open.iter().copied().collect::<BTreeSet<_>>(),
        held: &held,
    };
    let lines = BTreeMap::from([("503 T8".to_owned(), line.to_owned())]);
    let why = ground.kept("503 T8", &lines, &m, urgent);
    // what is told of it says so of each thing that excused nothing, and of nothing that did
    let told = ground.told("503 T8", &lines, &m, urgent);
    assert!(why.is_none() || told.iter().all(|(by, _)| *by != Told::Nothing));
    why
}

// [`ground`] with the task filed as `line`.
fn filed(holds: Vec<Held>, line: &str) -> Ground {
    Ground {
        filed: BTreeMap::from([("503 T8".to_owned(), line.to_owned())]),
        ..ground(holds)
    }
}

// The hold that a switch makes, which names the tasks open now alone.
fn switch(name: &str) -> Held {
    let mut kind = hold(name, "it is off");
    kind.covers = Some(Covers {
        tasks: BTreeSet::new(),
        goes_on: false,
        lifts: String::new(),
    });
    kind
}

fn ground(holds: Vec<Held>) -> Ground {
    Ground {
        holds,
        crates: Crates::default(),
        named: RefCell::default(),
        pieces: BTreeSet::new(),
        filed: BTreeMap::new(),
        messages: Vec::new(),
        heard: RefCell::default(),
    }
}

// Catches a piece of an overhaul counted as passed over while the trials run, and the trial itself said to wait.
// Asserts BUILDER_SCHEDULING_POLICY.wait_never_passed.
#[test]
fn a_piece_waits_for_the_trials_of_its_overhaul() {
    let dir = karo_os::tempdir::TempDir::new("passed-over-pieces");
    let d = dir.join("specs/open/features/503-x");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("spec.md"), "**Shape**: Overhaul\n").unwrap();
    std::fs::write(d.join("shape.md"), "**Trial**: T9\n").unwrap();
    let line = "[shape: Overhaul, rollout] a";
    let lines = ["503 T8", "503 T9"].map(|n| (n.to_owned(), line.to_owned()));
    let mut g = filed(Vec::new(), line);
    assert_eq!(kept(&g, line, &[], false), None);
    g.pieces = pieces(dir.path(), &BTreeMap::from(lines));
    assert_eq!(g.pieces, BTreeSet::from(["503 T8".to_owned()]));
    assert_eq!(kept(&g, line, &[], true), Some(Kept::Waits));
}

// Catches a task counted as passed over that could not have started, and one said to wait on work that is done.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_wait_and_a_held_file_keep_a_task_from_starting() {
    for (line, open, want) in [
        ("[touches: none] a", vec![], None),
        ("(waits: T3 lands) a", vec!["503 T3"], Some(Kept::Waits)),
        ("(waits: T3 lands) a", vec!["502 T3"], None),
        // a date is a hold by another name
        ("(waits: 2026-12-28T07:00Z) a", vec![], None),
        (
            "[waits-on: S12] a",
            vec!["standalone S12"],
            Some(Kept::Waits),
        ),
        ("[waits-on: F502.T04] a", vec!["502 T4"], Some(Kept::Waits)),
        ("[waits-on: F502] a", vec!["502 T9"], Some(Kept::Waits)),
        ("[waits-on: F502] a", vec!["501 T9"], None),
        (
            "[touches: scripts/make/lane.mk] a",
            vec![],
            Some(Kept::Files),
        ),
        ("[touches: scripts/make/gm.mk] a", vec![], None),
        (
            "a\n      research: sources, physical",
            vec![],
            Some(Kept::PutOff),
        ),
        ("a\n      research: rendering", vec![], None),
        ("[kind: local/map] a", vec![], Some(Kept::PutOff)),
        ("[kind: docs/map] a", vec![], None),
    ] {
        let off = || vec![switch("research"), switch("map")];
        let got = kept(&filed(off(), line), line, &open, false);
        assert_eq!(got, want, "{line}");
        // the same words written after the filing excuse nothing
        assert_eq!(kept(&filed(off(), "a"), line, &open, false), None, "{line}");
        // nor does any while the filing is not known
        assert_eq!(kept(&ground(off()), line, &open, false), None, "{line}");
    }
    // a search is put off while its switch is off alone
    let search = "a\n      research: sources";
    assert_eq!(kept(&filed(Vec::new(), search), search, &[], false), None);
    let g = filed(Vec::new(), "[touches: scripts/make/lane.mk] a");
    // work that blocks others is started beside a held file
    assert_eq!(
        kept(&g, "[touches: scripts/make/lane.mk] a", &[], true),
        None
    );
    let none = BTreeMap::new();
    let open = BTreeSet::new();
    let m = Moment {
        at: 0.0,
        open: &open,
        held: &Entry::default(),
    };
    assert_eq!(g.kept("503 T8", &none, &m, false), None);
    assert!(g.told("503 T8", &none, &m, false).is_empty());
}

// Catches a way out that excused nothing left unsaid, so that a wrong one could not be seen.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_thing_that_excused_nothing_is_told() {
    let held = Entry {
        paths: vec!["scripts/make/lane.mk".to_owned()],
        ..Entry::default()
    };
    let open = BTreeSet::from(["503 T3"]);
    let m = Moment {
        at: karo_os::iso::epoch("2026-12-28T06:00:00Z"),
        open: &open,
        held: &held,
    };
    let told = |holds: Vec<Held>, line: &str| {
        let lines = BTreeMap::from([("503 T8".to_owned(), line.to_owned())]);
        filed(holds, "a").told("503 T8", &lines, &m, false)
    };
    for (line, want) in [
        ("(waits: 2026-12-28T07:00Z) a", "its wait until a date"),
        ("(waits: T3 lands) a", "its wait on a task"),
        ("a\n      research: sources", "its `research: sources`"),
        (
            "[touches: scripts/make/lane.mk] a",
            "the file that a builder held",
        ),
    ] {
        let said = told(Vec::new(), line);
        let held_2 = said.len() == 1 && said[0].0 == Told::Nothing && said[0].1.starts_with(want);
        assert!(held_2, "{said:?}");
    }
    assert!(told(Vec::new(), "(waits: 2026-12-28T05:30Z) a").is_empty());
    let said = told(vec![hold("503 T8", "the desk is not ready")], "a");
    let want = format!("held {HELD_AT} for \"the desk is not ready\": it quotes no words of the GM's with their day");
    assert_eq!(said, [(Told::Own, want)]);
}

// Catches a hold of the session's own that makes the figure good, one that cites the GM and a day among them, and one they asked for that
// makes it bad.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the first of a run to ask builds the forms of an ask, large patterns
#[test]
fn only_a_hold_that_the_gm_asked_for_excuses_a_task() {
    let theirs = "the GM, 2026-12-28: let feature 503 wait";
    let own = "after the token savings the GM 2026-12-28 put first";
    let at = karo_os::iso::epoch("2026-12-28T06:00:00Z");
    let put_off = |h: Held| {
        let mut g = filed(vec![h], "a");
        g.messages = vec![Theirs {
            at: at - 7200.0,
            said: "Let feature 503 wait.".to_owned(),
            answers: String::new(),
        }];
        (
            kept(&g, "a", &[], false) == Some(Kept::PutOff),
            g.session_holds("503 T8", at),
        )
    };
    assert_eq!(put_off(hold("503 T08", theirs)), (true, false));
    assert_eq!(put_off(hold("503", theirs)), (true, false));
    assert_eq!(put_off(hold("503 T08", own)), (false, true));
    assert_eq!(put_off(hold("503 T9", theirs)), (false, false));
    let mut later = hold("503 T8", theirs);
    later.utc = "2026-12-28T07:00:00Z".to_owned();
    assert_eq!(put_off(later), (false, false));
    // a category that the session holds is a hold as any other
    let mut kind = switch("/docs");
    kind.covers.as_mut().unwrap().tasks = BTreeSet::from(["503 T08".to_owned()]);
    assert_eq!(put_off(kind.clone()), (false, true));
    kind.reason = theirs.to_owned();
    assert_eq!(put_off(kind), (true, false));
}

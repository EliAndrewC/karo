// Would catch a sweep that leaves a builder's place empty and says nothing, one that writes the same line at every poll, a reason
// that is not the one that ended the sweep, and "no task can start" said of a place no pick has looked at.

use karo_lane::tiers::{set, BUILDER_COUNT, RUN_DISPATCH, START_ROOM_MIB};
use karo_queue::builder_queue::policy::{designated, run, Passed, Ranking};
use karo_text::builder_pool::{self, Tree};
use serde_json::json;

use super::super::several::{fill, NO_MEMORY, NO_PICK, USED_UP};
use super::super::tests::{moves_named, run_list, BY};
use super::super::{handouts, CGROUP};
use super::{counted, said, FREED, PLACES};
use crate::dispatch::stand::repo;
use crate::dispatch::PROGRAM;

const NOW: &str = "2026-12-26T02:28:13Z";

// `n` trees of `common`'s pool, the first `held` of them held.
fn pool(common: &std::path::Path, n: usize, held: usize) {
    let at = |i: usize| {
        let tree = common.parent().unwrap().join(format!(".worktrees/b{i}"));
        std::fs::create_dir_all(&tree).unwrap();
        let on = i <= held;
        Tree {
            tree,
            feature: if on { "900" } else { "" }.to_owned(),
            tasks: on.then(|| format!("T{i}")).into_iter().collect(),
            since: NOW.to_owned(),
        }
    };
    builder_pool::write(common, &(1..=n).map(at).collect::<Vec<_>>()).unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn places_left_empty_are_said_once_with_their_reason_and_once_when_filled() {
    let (t, common) = repo("s1815-places");
    set(t.path(), BUILDER_COUNT, "3", BY).unwrap();
    let line = |why: &str| {
        let made = said(&common, NOW, (why, 3, &[]), false);
        made.first().map(|l| {
            (
                l["empty"].as_u64().unwrap(),
                l["why"].as_str().unwrap().to_owned(),
            )
        })
    };
    // no pool, then every place filled
    assert_eq!(line(NO_PICK), None);
    pool(&common, 3, 3);
    assert_eq!(line(NO_PICK), None);
    pool(&common, 3, 1);
    assert_eq!(line(NO_MEMORY), Some((2, NO_MEMORY.to_owned())));
    assert_eq!(line(NO_MEMORY), None);
    let (n, why) = line(NO_PICK).unwrap();
    assert!(n == 2 && why.starts_with("no task can start"), "{why}");
    // no tree on disk and as many as the count: none may be made
    for i in 1..=3 {
        std::fs::remove_dir_all(t.path().join(format!(".worktrees/b{i}"))).unwrap();
    }
    assert_eq!(
        line(NO_PICK).unwrap().1,
        "no tree is free and the pool may make none"
    );
    // a tree free again, and every handout refused: no task is at fault
    pool(&common, 3, 1);
    karo_lane::clone_refused::record(&common, "builder-tree: no staging").unwrap();
    let why = line(NO_PICK).unwrap().1;
    assert!(why.starts_with("every handout is refused"), "{why}");
    karo_lane::pool_hold::pause(&common, "the GM", NOW).unwrap();
    assert_eq!(line(NO_PICK).unwrap().1, "the pool is paused");
    pool(&common, 3, 3);
    assert_eq!(line(NO_PICK), Some((0, String::new())));
    assert_eq!(moves_named(&common, PLACES).len(), 6);
}

// Builders that hand in while the sweep goes on past its last pick: their places are not said to have no task.
// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn a_place_freed_after_the_last_pick_is_not_said_to_have_no_task() {
    let (t, common) = repo("s2725-freed");
    set(t.path(), BUILDER_COUNT, "3", BY).unwrap();
    run_list(&common, &["900 T9"], NOW);
    // `held` trees at work as the pick finds nothing, `after` once the sweep says what it left
    let sweep = |held: usize, after: usize| {
        pool(&common, 3, held);
        let pick = |_: &[String], _: &[String]| {
            pool(&common, 3, after);
            None
        };
        let filled = fill(&common, &|_| None, (NOW, 60.0), &pick, (1, None));
        assert_eq!((filled.why.as_str(), filled.open), (NO_PICK, 3 - held));
        let made = said(
            &common,
            NOW,
            (&filled.why, filled.open, &filled.back),
            false,
        )
        .remove(0);
        let why = made["why"].as_str().unwrap().to_owned();
        (made["empty"].as_u64().unwrap(), why)
    };
    assert_eq!(sweep(3, 1), (2, FREED.to_owned()));
    // one stood open at the pick and one was freed since: the first alone had no task
    let (n, why) = sweep(2, 1);
    assert!(n == 1 && why.starts_with("no task can start"), "{why}");
    // a count raised while the pick looks gives a place it never saw (2027-01-01T02:51:57Z, S3511)
    pool(&common, 3, 3);
    let pick = |_: &[String], _: &[String]| {
        set(t.path(), BUILDER_COUNT, "4", BY).unwrap();
        None
    };
    let filled = fill(&common, &|_| None, (NOW, 60.0), &pick, (1, None));
    assert_eq!((filled.why.as_str(), filled.open), (NO_PICK, 0));
}

// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn a_sweep_s_fill_says_why_it_began_no_more() {
    let (t, common) = repo("s1815-fill");
    let why = |env: &(dyn Fn(&str) -> Option<String> + Sync), cmd: &str, most: usize| {
        let pick = |back: &[String], _: &[String]| {
            back.is_empty()
                .then(|| ("900 T1".to_owned(), cmd.to_owned()))
        };
        fill(&common, env, (NOW, 60.0), &pick, (most, None)).why
    };
    // a start asks for its program first, on its own thread, which then has the described git the held-back heads are read from
    let share = t.sharing();
    let env = |k: &str| {
        (k == PROGRAM).then(|| {
            share();
            "true".to_owned()
        })
    };
    // no list and no stand-in for one
    assert_eq!(why(&env, "exit 2", 1), NO_PICK);
    run_list(&common, &["900 T1"], NOW);
    assert_eq!(why(&env, "exit 2", 0), USED_UP);
    let refused = why(&env, "echo 'builder-tree: refused - no disk'; exit 2", 2);
    let brief = refused.starts_with("900 T1 started no builder: refused: ");
    assert!(brief && refused.contains("no disk"), "{refused}");
    // the refused task is held back, so there is no pick
    assert_eq!(why(&env, "exit 2", 2), NO_PICK);
    let held = fill(&common, &env, (NOW, 60.0), &|_, _| None, (1, None)).back;
    assert_eq!(held, ["900 T1"]);
    set(t.path(), START_ROOM_MIB, "100", BY).unwrap();
    let cg = t.path().join("cg");
    std::fs::create_dir_all(&cg).unwrap();
    for (name, text) in [
        ("memory.max", "104857600\n"),
        ("memory.stat", "anon 104857600\n"),
    ] {
        std::fs::write(cg.join(name), text).unwrap();
    }
    let full = |k: &str| (k == CGROUP).then(|| cg.to_string_lossy().into_owned());
    assert_eq!(why(&full, "exit 2", 2), NO_MEMORY);
}

// Catches the notices of a pass said with a place come free since its last pick, which waits for them all (S3377): the next pass says them.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_place_freed_since_the_last_pick_is_filled_before_the_notices() {
    let (t, common) = repo("s3377-notices");
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    set(t.path(), BUILDER_COUNT, "2", BY).unwrap();
    set(t.path(), START_ROOM_MIB, "100", BY).unwrap();
    run_list(&common, &["900 T9"], NOW);
    pool(&common, 2, 2);
    let cg = t.path().join("cg");
    std::fs::create_dir_all(&cg).unwrap();
    std::fs::write(cg.join("memory.max"), "104857600\n").unwrap();
    std::fs::write(cg.join("memory.stat"), "anon 104857600\n").unwrap();
    // the memory is asked for the notice of it, then for the first start, as which a builder hands in
    let asks = std::sync::atomic::AtomicUsize::new(0);
    let env = |k: &str| {
        (k == CGROUP).then(|| {
            if asks.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1 {
                pool(&common, 2, 1);
            }
            cg.to_string_lossy().into_owned()
        })
    };
    let _ = handouts(&common, &env, NOW);
    assert!(moves_named(&common, PLACES).is_empty());
    let _ = handouts(&common, &env, NOW);
    assert_eq!(moves_named(&common, PLACES)[0]["why"], NO_MEMORY);
}

// The sweep itself says it, under a wind-down too.
// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn a_sweep_says_the_places_it_left_and_a_wind_down_says_its_own_reason() {
    let (t, common) = repo("s1815-sweep");
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    set(t.path(), BUILDER_COUNT, "2", BY).unwrap();
    pool(&common, 2, 1);
    let _ = handouts(&common, &|_| None, NOW);
    let last = || {
        moves_named(&common, PLACES).pop().unwrap()["why"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(last().starts_with("no task can start"), "{}", last());
    let hold = karo_lane::lane_hold::Hold {
        utc: NOW.to_owned(),
        reason: "winding".to_owned(),
        who: "test".to_owned(),
        wind_down: true,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    let _ = handouts(&common, &|_| None, NOW);
    assert!(last().starts_with("the lane is wound down"), "{}", last());
}

// Would catch: a task counted under what another stands on, one at work or a light builder's counted as left, and a list's count that takes in the
// work outside it; and a task offered and not picked counted as one whose start failed (S3511).
// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn each_task_left_is_counted_by_what_it_stands_on() {
    let passed = |name: &str, why: &str| Passed {
        name: name.to_owned(),
        why: why.to_owned(),
    };
    let place = json!({"Unlisted": 0});
    let offered = json!({"class": null, "form": "Share", "key": [0, null, 0, false, "", place], "why": "", "short": "", "work": {
        "key": "900", "tasks": ["T6", "T7"], "source": place, "command": "", "perf": false, "bugfix": false, "blocking": false}});
    let ranking = Ranking {
        work: vec![serde_json::from_value(offered).unwrap()],
        held: vec![Tree {
            tree: "/b1".into(),
            feature: "900".to_owned(),
            tasks: vec!["T1".to_owned()],
            since: String::new(),
        }],
        passed: vec![
            passed("900 T1", "not told"),
            passed("900 T2", "overlaps 900 T1's held tree at docs/a.md"),
            passed("900 T3,T4", "it waits on T6"),
            passed("900 T5", "held for the GM's go, make pool-hold (his)"),
            passed("900 T8", "it waits on the time its line gives"),
            passed("900 T9", designated::LAST),
        ],
        ..Ranking::default()
    };
    let of = |n: [usize; 6]| json!({"overlaps": n[0], "waits": n[1], "gm": n[2], "held": n[3], "refused": n[4], "offered": n[5]});
    assert_eq!(
        counted(&ranking, &[], &|_, _| false),
        of([1, 3, 1, 1, 0, 2])
    );
    // one whose start was refused is held back from the pick, and is no offered one
    let back = ["900 T6".to_owned(), "900 T2".to_owned()];
    assert_eq!(
        counted(&ranking, &back, &|_, _| false),
        of([1, 3, 1, 1, 1, 1])
    );
    // a light builder's task is no work for a place
    let light = |_: &str, tasks: &[String]| tasks == ["T7"];
    assert_eq!(counted(&ranking, &back, &light), of([1, 3, 1, 1, 1, 0]));
    let list = run::State {
        run: karo_lane::pool_hold::run::Run::default(),
        left: ["900 T1", "900 T2", "900 T5"].map(str::to_owned).to_vec(),
        members: Vec::new(),
    };
    let listed = Ranking {
        run: Some(list),
        ..ranking
    };
    assert_eq!(counted(&listed, &[], &light), of([1, 0, 1, 0, 0, 0]));
}

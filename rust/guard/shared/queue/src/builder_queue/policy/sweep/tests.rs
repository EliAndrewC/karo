use super::super::kept;
use super::super::tests::{names, sweep_world, tree};
use super::*;

// Would catch: a sweep that ranks again for each tree it fills, that starts a task beside a tree it took which its line overlaps, or that
// gives its ranking to whoever asks after it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_sweep_fills_every_place_from_one_ranking_less_what_it_took() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let made = std::cell::Cell::new(0);
    let ask = || {
        let logs = Reading::new(common.clone());
        let r = ranked(&clone, &logs, || {
            made.set(made.get() + 1);
            super::super::ranked_in(&clone, "", &logs)
        });
        (names(&r.work), r)
    };
    let at = |b: &str| clone.join(b).to_string_lossy().into_owned();
    let take = |taken: &[Tree]| karo_text::builder_pool::write(&common, taken).unwrap();
    take(&[tree(&at("b0"), "", &[]), tree(&at("b1"), "", &[])]);
    let sweep = Sweep::begin();
    let (first, _) = ask();
    for own in ["462 T1", "462 T2", "462 T3", "462 T4", "462 T5"] {
        assert!(first.contains(&own.to_owned()), "{own}: {first:?}");
    }
    assert_eq!(ask().0, first, "nothing taken");
    // T1's tree and T4's: T2 names T1's crate, T5 T4's file
    take(&[
        tree(&at("b0"), "462", &["T1"]),
        tree(&at("b1"), "462", &["T4"]),
    ]);
    let (second, r) = ask();
    assert_eq!(second, ["462 T3"]);
    assert_eq!(r.held.len(), 2);
    let why = |n: &str| r.passed.iter().find(|p| p.name == n).unwrap().why.clone();
    assert!(why("462 T2").starts_with("overlaps 462 T1's held tree at "));
    assert!(why("462 T5").starts_with("overlaps 462 T4's held tree at "));
    assert_eq!(made.get(), 1);
    // a ranking past its bound is made again, and none outlives its sweep
    dated(|made| {
        let back = std::time::Duration::from_secs(kept::HELD_SECS);
        made.at = made.at.checked_sub(back).unwrap();
    });
    assert_eq!((ask().0, made.get()), (second, 2));
    drop(sweep);
    let _ = (ask(), ask());
    assert_eq!(made.get(), 4);
}

// Would catch: the starts of a pass ending the ranking its notices are still to read, each of which then made its own.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_sweep_inside_another_shares_its_ranking_and_leaves_it_standing() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let made = std::cell::Cell::new(0);
    let ask = || {
        let logs = Reading::new(common.clone());
        let _ = ranked(&clone, &logs, || {
            made.set(made.get() + 1);
            super::super::ranked_in(&clone, "", &logs)
        });
        made.get()
    };
    let pass = Sweep::begin();
    let starts = Sweep::begin();
    assert_eq!(ask(), 1);
    drop(starts);
    assert_eq!(ask(), 1);
    drop(pass);
    assert_eq!(ask(), 2);
}

// Would catch: work filed, landed, held or put first, or a repair owed, while a sweep fills its trees, passed over for the picks of a ranking
// made before it; or a ranking made again only because a tree took the repair.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn work_filed_held_put_first_or_owed_during_a_sweep_is_ranked_at_the_next_pick() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let made = std::cell::Cell::new(0);
    let rankings = || {
        let logs = Reading::new(common.clone());
        let _ = ranked(&clone, &logs, || {
            made.set(made.get() + 1);
            super::super::ranked_in(&clone, "", &logs)
        });
        made.get()
    };
    let git = |args: &[&str]| crate::testkit::git(&clone, args);
    let commit = ["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q"];
    let _sweep = Sweep::begin();
    assert_eq!((rankings(), rankings()), (1, 1), "nothing moved");
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!((rankings(), rankings()), (2, 2), "staging");
    git(&[&commit[..], &["--allow-empty", "-m", "filed"]].concat());
    assert_eq!((rankings(), rankings()), (3, 3), "the coordinator's HEAD");
    std::fs::write(common.join("pool-priority.json"), "{}").unwrap();
    assert_eq!((rankings(), rankings()), (4, 4), "a priority");
    std::fs::write(common.join("pool-hold.json"), "{}").unwrap();
    assert_eq!((rankings(), rankings()), (5, 5), "a hold");
    std::fs::write(common.join("pool-designated.json"), "{}").unwrap();
    assert_eq!((rankings(), rankings()), (6, 6), "a designation");
    // what a start writes is no new work
    std::fs::write(common.join("task-starts.jsonl"), "").unwrap();
    assert_eq!(rankings(), 6, "a start");
    // the world's lane log holds its eject line
    let entry = r#"{"repair": "r1", "feature": "462-efficiency-backlog", "tasks": ["T5"], "kind": "fix", "batch": "462-1", "why": "unplaced", "units": [], "attempt": "a.log"}"#;
    std::fs::write(common.join("karo-lane/repairs.jsonl"), format!("{entry}\n")).unwrap();
    assert_eq!((rankings(), rankings()), (7, 7), "a repair");
    let at = clone.join("b9").to_string_lossy().into_owned();
    let mut trees = karo_text::builder_pool::read(&common);
    trees.push(tree(&at, "462", &["T5"]));
    karo_text::builder_pool::write(&common, &trees).unwrap();
    assert_eq!(rankings(), 7, "the repair taken");
}

// Would catch: a task whose builder ended too early while a sweep filled its trees, given to the next tree by the ranking made before its
// hold (S1929, 2026-12-26), or a hold lifted meanwhile that keeps its task from the picks.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_task_held_off_during_a_sweep_is_no_later_pick_of_it() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let picks = || {
        let logs = Reading::new(common.clone());
        let r = ranked(&clone, &logs, || super::super::ranked_in(&clone, "", &logs));
        names(&r.work)
    };
    let has = || picks().contains(&"462 T3".to_owned());
    let _sweep = Sweep::begin();
    assert!(has());
    let now = "2026-12-26T14:11:51Z";
    let mv = serde_json::json!({"move": super::super::early::EARLY, "task": "462 T3", "why": "too early", "until": "2999-01-01T00:00:00Z"});
    karo_lane::lane_log::write::append(&common, now, "move", &mv).unwrap();
    assert!(!has(), "held off");
    let lifted = super::super::early::clear(&common, &clone, &|n| n == "462 T3", now);
    assert_eq!(lifted, ["462 T3"]);
    assert!(has(), "lifted");
}

// Catches a hand-in, which moves `staging` in the second it frees its tree, that ends the kept ranking and has the freed place wait for
// another; one that leaves a closed task to be picked; and one kept over a task edited since.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_hand_in_that_only_closes_its_task_keeps_the_ranking_less_that_task() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let git = |args: &[&str]| crate::testkit::git(&clone, args);
    let commit = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qam",
    ];
    let tasks = clone.join("specs/open/features/462-efficiency-backlog/tasks");
    git(&["add", "-A", "specs"]);
    git(&[&commit[..], &["the tasks"]].concat());
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let held = |t: &[&str]| {
        let key = if t.is_empty() { "" } else { "462" };
        let at = clone.join("b0").to_string_lossy().into_owned();
        karo_text::builder_pool::write(&common, &[tree(&at, key, t)]).unwrap();
    };
    let made = std::cell::Cell::new(0);
    let ask = || {
        let logs = Reading::new(common.clone());
        let r = ranked(&clone, &logs, || {
            made.set(made.get() + 1);
            super::super::ranked_in(&clone, "", &logs)
        });
        (names(&r.work), made.get())
    };
    held(&["T3"]);
    let _sweep = Sweep::begin();
    let (work, n) = ask();
    assert!(work.contains(&"462 T1".to_owned()) && n == 1, "{work:?}");
    // T3 handed in and T1 withdrawn, on staging alone: the coordinator's tree follows develop
    std::fs::create_dir_all(tasks.join("closed")).unwrap();
    for t in ["F462.T3.md", "F462.T1.md"] {
        std::fs::rename(tasks.join(t), tasks.join("closed").join(t)).unwrap();
    }
    git(&["add", "-A", "specs"]);
    let staged = |tree: String| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let made = ["commit-tree", "-p", "staging", "-m", "x", tree.trim()];
        let made = git_ok(&clone, &[&who[..], &made].concat()).unwrap();
        git(&["update-ref", "refs/heads/staging", made.trim()]);
    };
    staged(git_ok(&clone, &["write-tree"]).unwrap());
    held(&[]);
    let left: Vec<String> = work.into_iter().filter(|w| w != "462 T1").collect();
    assert_eq!(ask(), (left, 1));
    std::fs::write(tasks.join("F462.T2.md"), "edited").unwrap();
    git(&["add", "-A", "specs"]);
    staged(git_ok(&clone, &["write-tree"]).unwrap());
    assert_eq!(ask().1, 2);
}

// Catches a kept ranking given over a priority set or ended since; and one that hides what a hand-in let start: a task that waited for the
// one closed or overlapped its tree, or a task whose tree was freed with it still open.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_kept_ranking_ends_where_a_priority_moved_or_a_passed_task_may_start() {
    let first = |tasks: &[&str]| Asked {
        head: None,
        tips: Vec::new(),
        first: Some(serde_json::json!({ "tasks": tasks })),
        files: Vec::new(),
        repairs: Vec::new(),
        early: Vec::new(),
    };
    let stands = |was: &[&str], now: &[&str]| first(was).closed(&first(now), Path::new("/no"));
    assert_eq!(stands(&["462 T1"], &["462 T1"]), Some(BTreeSet::new()));
    assert_eq!(stands(&["462 T1"], &[]), None);
    assert_eq!(stands(&[], &["462 T1"]), None);

    let (_dir, clone) = sweep_world();
    let mut r = super::super::ranked_in(&clone, "", &Reading::new(clone.join(".git")));
    let t4 = tree("/b0", "462", &["T4"]);
    let shut = BTreeSet::from(["462 T4".to_owned()]);
    r.held = vec![t4.clone()];
    r.passed.clear();
    assert!(!frees(&r, &[t4], &BTreeSet::new()));
    assert!(frees(&r, &[], &BTreeSet::new()));
    assert!(!frees(&r, &[], &shut));
    for (why, may) in [
        ("overlaps 462 T4's held tree at docs/a.md", true),
        ("waits on T4", true),
        ("waits on T40", false),
        (super::super::designated::LAST, true),
    ] {
        r.passed = vec![super::super::Passed {
            name: "462 T5".to_owned(),
            why: why.to_owned(),
        }];
        assert_eq!(frees(&r, &[], &shut), may, "{why}");
    }
}

// Catches a spec change read as the close of a task that is a filing, an edit, a drop, or one of another feature's page.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_change_of_the_specs_closes_tasks_only_where_nothing_else_moved() {
    let some = |t: &[&str]| Some(t.iter().map(|t| (*t).to_owned()).collect::<BTreeSet<_>>());
    let (open, shut) = (
        "specs/open/standalone-tasks",
        "specs/closed/standalone-tasks",
    );
    let s7 = format!("A\t{shut}/S7.md\nD\t{open}/S7.md\n");
    assert_eq!(closes(""), some(&[]));
    assert_eq!(closes(&s7), some(&["standalone S7"]));
    let f = "specs/open/features/537-p";
    let t2 = format!("M\t{f}/plan-done.md\nM\t{f}/plan.md\nD\t{f}/tasks/F537.T02.md\nA\t{f}/tasks/closed/F537.T02.md\n");
    assert_eq!(closes(&t2), some(&["537 T02"]));
    let saved = format!("{s7}A\t{open}/measurements/S7/results.md\nM\t{shut}/S6.md\n");
    assert_eq!(closes(&saved), some(&["standalone S7"]));
    for other in [
        format!("{s7}A\t{open}/S8.md\n"),
        format!("{s7}M\t{open}/S8.md\n"),
        format!("{s7}M\t{f}/plan.md\n"),
        format!("D\t{open}/S7.md\n"),
        format!("D\t{open}/notes.txt\n"),
        "D\tnotes.md\n".to_owned(),
    ] {
        assert_eq!(closes(&other), None, "{other}");
    }
}

// Catches a freed place that waits for a ranking gone stale or about to lapse while every place was filled, one made again at every poll,
// one a minute old given again as new from the runner's own copy, and one made outside a sweep, where nobody keeps it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_ranking_is_made_ahead_of_the_place_that_takes_it() {
    let (_dir, clone) = sweep_world();
    let logs = Reading::new(clone.join(".git"));
    let at = || SWEEP.with_borrow(|s| Some(s.as_ref()?.made.get()?.at));
    warm(&clone, &logs);
    assert_eq!(at(), None);
    let _sweep = Sweep::begin();
    warm(&clone, &logs);
    let first = at().unwrap();
    // the runner's own copy of a ranking, which nothing but its age ends here
    let r = super::super::ranked_in(&clone, "", &logs);
    let (ranks, later) = (std::cell::Cell::new(0), karo_os::iso::now() as u64 + 10);
    let copy = || {
        kept::ranked_at(&clone, true, later, || {
            ranks.set(ranks.get() + 1);
            r.clone()
        });
        ranks.get()
    };
    assert_eq!(copy(), 1);
    warm(&clone, &logs);
    assert_eq!((at(), copy()), (Some(first), 1));
    let old = first
        .checked_sub(std::time::Duration::from_secs(WARM_SECS))
        .unwrap();
    dated(|m| m.at = old);
    warm(&clone, &logs);
    assert!(at().unwrap() >= first);
    assert_eq!(copy(), 2);
}

// Catches a place freed while the next ranking is made that waits for it, and a ranking done late that takes the place of one begun after it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_pick_is_given_the_standing_ranking_while_the_next_is_made() {
    let (_dir, clone) = sweep_world();
    let logs = Reading::new(clone.join(".git"));
    let r = super::super::ranked_in(&clone, "", &logs);
    let none = || Ranking {
        work: Vec::new(),
        ..r.clone()
    };
    let shared = Shared::default();
    let _sweep = Sweep::over(&shared);
    let asked = || Asked::read(&clone, &logs);
    make(&shared, (Instant::now(), asked()), || r.clone());
    let pick = |rank: &dyn Fn() -> Ranking| names(&ranked(&clone, &logs, rank).work);
    let begun = (Instant::now(), asked());
    make(&shared, begun.clone(), || {
        // the next one is under way, and a pick is made
        assert_eq!(pick(&|| panic!("ranked again")), names(&r.work));
        none()
    });
    assert!(pick(&|| r.clone()).is_empty());
    make(&shared, (Instant::now(), asked()), || r.clone());
    make(&shared, begun, none);
    assert_eq!(pick(&none), names(&r.work));
}

// The ranking this thread's sweep holds, changed by `f`.
fn dated(f: impl FnOnce(&mut Made)) {
    SWEEP.with_borrow(|s| f(s.as_ref().unwrap().made.0.lock().unwrap().as_mut().unwrap()));
}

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

// Would catch: work landed, held or designated, or a repair owed, while a sweep fills its trees, passed over for the picks of a ranking
// made before it; or a ranking made again only because a tree took the repair.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn work_landed_held_designated_or_owed_during_a_sweep_is_ranked_at_the_next_pick() {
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
    std::fs::write(common.join("pool-hold.json"), "{}").unwrap();
    assert_eq!((rankings(), rankings()), (4, 4), "a hold");
    let designated = r#"{"names": [], "utc": ""}"#;
    std::fs::write(common.join("pool-designated.json"), designated).unwrap();
    assert_eq!((rankings(), rankings()), (5, 5), "a designation");
    // what a start writes is no new work
    std::fs::write(common.join("task-starts.jsonl"), "").unwrap();
    assert_eq!(rankings(), 5, "a start");
    // the world's lane log holds its eject line
    let entry = r#"{"repair": "r1", "feature": "462-efficiency-backlog", "tasks": ["T5"], "kind": "fix", "batch": "462-1", "why": "unplaced", "units": [], "attempt": "a.log"}"#;
    std::fs::write(common.join("karo-lane/repairs.jsonl"), format!("{entry}\n")).unwrap();
    assert_eq!((rankings(), rankings()), (6, 6), "a repair");
    let at = clone.join("b9").to_string_lossy().into_owned();
    let mut trees = karo_text::builder_pool::read(&common);
    trees.push(tree(&at, "462", &["T5"]));
    karo_text::builder_pool::write(&common, &trees).unwrap();
    assert_eq!(rankings(), 6, "the repair taken");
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
// another, and one that leaves a closed task to be picked.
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
    assert_eq!(ask().1, 1);
}

// Catches a priority set, ended or put in another order that is not ranked in; and one that hides what a hand-in let start: a task that waited for the
// one closed or overlapped its tree, or a task whose tree was freed with it still open.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_priority_that_moved_and_a_passed_task_that_may_start_are_ranked_in() {
    let first = |tasks: &[&str]| Asked {
        clone: PathBuf::new(),
        head: None,
        tips: Vec::new(),
        first: tasks.iter().map(|t| (*t).to_owned()).collect(),
        designated: None,
        files: Vec::new(),
        repairs: Vec::new(),
        early: Vec::new(),
    };
    let moved =
        |was: &[&str], now: &[&str]| first(was).moved(&first(now), Path::new("/no")).unwrap();
    assert!(moved(&["462 T1"], &["462 T1"]).closes_alone());
    let turned = Moved {
        anew: BTreeSet::from(["462 T1".to_owned()]),
        order: true,
        ..Moved::default()
    };
    assert_eq!(moved(&["462 T1"], &[]), turned);
    assert_eq!(moved(&[], &["462 T1"]), turned);
    let swapped = moved(&["462 T1", "462 T2"], &["462 T2", "462 T1"]);
    assert!(swapped.order && swapped.anew.is_empty());
    let named = Asked {
        designated: Some(Designated::default()),
        ..first(&[])
    };
    assert_eq!(first(&[]).moved(&named, Path::new("/no")), None);

    let (_dir, clone) = sweep_world();
    // the same names written again, as a close does that takes its own task off the list: the file's time alone moved
    let written = |utc: &str| {
        let common = clone.join(".git");
        let text = format!(r#"{{"tasks":["462 T1"],"utc":"{utc}"}}"#);
        std::fs::write(common.join("pool-priority.json"), text).unwrap();
        Asked::read(&clone, &Reading::new(common))
    };
    let was = written("2026-12-31T00:00:00Z");
    let now = written("2026-12-31T00:01:00Z");
    assert!(was.moved(&now, &clone).unwrap().closes_alone());
    let mut r = super::super::ranked_in(&clone, "", &Reading::new(clone.join(".git")));
    let t4 = tree("/b0", "462", &["T4"]);
    let shut = BTreeSet::from(["462 T4".to_owned()]);
    r.held = vec![t4.clone()];
    r.passed.clear();
    let none = Some(BTreeSet::new());
    assert_eq!(lets(&r, &[t4], &BTreeSet::new()), none);
    assert_eq!(lets(&r, &[], &BTreeSet::new()), None);
    assert_eq!(lets(&r, &[], &shut), none);
    for (why, may) in [
        ("overlaps 462 T4's held tree at docs/a.md", true),
        (
            "overlaps 462 T4, of a feature ranked first, at docs/a.md",
            true,
        ),
        ("waits on T4", true),
        ("waits on T40", false),
        (super::super::designated::LAST, true),
    ] {
        r.passed = vec![super::super::Passed {
            name: "462 T5".to_owned(),
            why: why.to_owned(),
        }];
        let t5 = BTreeSet::from(["462 T5".to_owned()]);
        assert_eq!(lets(&r, &[], &shut).unwrap() == t5, may, "{why}");
    }
}

// Catches a spec change that ends the kept ranking though it says which tasks moved, a closed task's ruling or plan section that ranks it in
// again, and a page no task or feature owns that is passed over in silence.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_change_of_the_specs_says_which_tasks_closed_and_which_to_rank_in() {
    let set = |t: &[&str]| t.iter().map(|t| (*t).to_owned()).collect::<BTreeSet<_>>();
    let says = |said: &str, closed: &[&str], anew: &[&str], features: &[&str]| {
        let want = Moved {
            closed: set(closed),
            anew: set(anew),
            features: set(features),
            order: false,
        };
        assert_eq!(changes(said), Some(want), "{said}");
    };
    let (open, shut) = (
        "specs/open/standalone-tasks",
        "specs/closed/standalone-tasks",
    );
    let s7 = format!("A\t{shut}/S7.md\nD\t{open}/S7.md\n");
    let own = &["standalone S7"][..];
    says("", &[], &[], &[]);
    says(&s7, own, &[], &[]);
    says(&format!("{s7}A\t{open}/rulings/S7.jsonl\n"), own, &[], &[]);
    let saved = format!("{s7}A\t{open}/measurements/S7/results.md\nM\t{shut}/S6.md\n");
    says(&saved, own, &[], &[]);
    let filed = format!("{s7}A\t{open}/S8.md\nM\t{open}/rulings/S9.jsonl\n");
    says(&filed, own, &["standalone S8", "standalone S9"], &[]);
    let f = "specs/open/features/537-p";
    let t2 = format!("M\t{f}/plan-done.md\nM\t{f}/plan.md\nD\t{f}/tasks/F537.T02.md\nA\t{f}/tasks/closed/F537.T02.md\n");
    says(&t2, &["537 T02"], &[], &[]);
    says(&format!("{s7}M\t{f}/plan.md\n"), own, &[], &["537"]);
    says(
        &format!("{t2}M\t{f}/shape.md\n"),
        &["537 T02"],
        &[],
        &["537"],
    );
    // a file moved between two open folders is no task closed
    let turned =
        format!("D\t{f}/tasks/F537.T02.md\nA\tspecs/open/features/537-q/tasks/F537.T02.md\n");
    says(&turned, &[], &["537 T02"], &[]);
    for other in [
        format!("{s7}M\t{open}/noted.jsonl\n"),
        format!("D\t{open}/notes\n"),
        "D\tnotes.md\n".to_owned(),
        "M\tnotes\n".to_owned(),
    ] {
        assert_eq!(changes(&other), None, "{other}");
    }
}

// What `clone`'s specs hold, on `staging` as a commit of the message `message`.
fn stage(clone: &Path, message: &str) -> String {
    crate::testkit::git(clone, &["add", "-A", "specs"]);
    let tree = git_ok(clone, &["write-tree"]).unwrap();
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    // on what `staging` held, as a hand-in's is
    let was = git_ok(
        clone,
        &["rev-parse", "-q", "--verify", "refs/heads/staging"],
    );
    let was = was.unwrap_or_else(|| "HEAD".to_owned());
    let made = ["commit-tree", "-p", was.trim(), "-m", message, tree.trim()];
    let made = git_ok(clone, &[&who[..], &made].concat()).unwrap();
    crate::testkit::git(clone, &["update-ref", "refs/heads/staging", made.trim()]);
    made.trim().to_owned()
}

// The work of the sweep's next pick of `clone`, ranked into its kept ranking, which says all that a whole one says.
fn same_as_whole(clone: &Path) -> Vec<String> {
    let logs = || Reading::new(clone.join(".git"));
    let mut got = ranked(clone, &logs(), Ranking::default);
    let mut want = super::super::ranked_in(clone, "", &logs());
    for r in [&mut got, &mut want] {
        r.passed.sort_by(|a, b| a.name.cmp(&b.name));
    }
    assert_eq!(got.work, want.work);
    assert_eq!(got.passed, want.passed);
    assert_eq!(got.priority, want.priority);
    names(&got.work)
}

// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
// A sweep's world of three standalone tasks, `S3` held by a tree.
fn standalone_world() -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let (dir, clone) = sweep_world();
    let common = clone.join(".git");
    let open = clone.join("specs/open/standalone-tasks");
    for d in [&open, &clone.join("specs/closed/standalone-tasks")] {
        std::fs::create_dir_all(d).unwrap();
    }
    for (id, touches) in [
        ("S1", "docs/one.md"),
        ("S2", "docs/two.md"),
        ("S3", "docs/three.md"),
    ] {
        put_task(&clone, id, "Lane", touches, "");
    }
    let on = stage(&clone, "the tasks");
    crate::testkit::git(&clone, &["update-ref", "refs/heads/develop", &on]);
    let at = clone.join("b0").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&common, &[tree(&at, "standalone", &["S3"])]).unwrap();
    (dir, clone)
}

fn put_task(clone: &std::path::Path, id: &str, kind: &str, touches: &str, text: &str) {
    let head = format!("---\nid: {id}\ntitle: the task {id}\ndescription: d\ntype: {kind}\ntouches: {touches}\n---\n");
    let at = clone.join(format!("specs/open/standalone-tasks/{id}.md"));
    std::fs::write(at, head + text).unwrap();
}

// Catches a standalone task that a hand-in files, edits or closes ranked in from its own file alone (S3523) otherwise than a whole ranking
// ranks it: its type, its old performance heading, its box under `make prioritize`, its wait for `develop`, its overlap with a held tree,
// and its home's set-down, each read by another way where a kept ranking takes it in.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_standalone_task_is_ranked_in_from_its_own_file_as_a_whole_ranking_ranks_it() {
    use crate::builder_queue::lasting::RUNNER;
    let (_dir, clone) = standalone_world();
    let common = clone.join(".git");
    let put =
        |id: &str, kind: &str, touches: &str, text: &str| put_task(&clone, id, kind, touches, text);
    RUNNER.set(true);
    let _sweep = Sweep::begin();
    let whole = || super::super::ranked_in(&clone, "", &Reading::new(common.clone()));
    let first = ranked(&clone, &Reading::new(common.clone()), whole);
    assert!(names(&first.work).contains(&"standalone S2".to_owned()));
    let has = |work: &[String], id: &str| work.contains(&format!("standalone {id}"));
    // one moved to another type, one filed that `develop` lacks, and one whose performance heading is its only mark
    put("S1", "Lane, Speed-up", "docs/one.md", "");
    put("S4", "Lane", "docs/four.md", "");
    put(
        "S2",
        "Lane",
        "docs/two.md",
        "### S2 Performance checklist\n\nold\n",
    );
    stage(&clone, "S4 filed");
    let work = same_as_whole(&clone);
    let held_2 = has(&work, "S1") && has(&work, "S2") && !has(&work, "S4");
    assert!(held_2, "{work:?}");
    // edited to name the held tree's file, and away from it again
    put("S1", "Lane", "docs/three.md", "");
    stage(&clone, "S1 overlaps");
    assert!(!has(&same_as_whole(&clone), "S1"));
    put("S1", "Lane", "docs/one.md", "");
    stage(&clone, "S1 is clear");
    assert!(has(&same_as_whole(&clone), "S1"));
    RUNNER.set(false);
}

// Catches the same of one put first and then closed, and of one edited while its home is set down (S3523).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_standalone_task_closed_or_set_down_is_ranked_as_a_whole_ranking_ranks_it() {
    use crate::builder_queue::lasting::RUNNER;
    let (_dir, clone) = standalone_world();
    let common = clone.join(".git");
    let open = clone.join("specs/open/standalone-tasks");
    let closed = clone.join("specs/closed/standalone-tasks");
    let put =
        |id: &str, kind: &str, touches: &str, text: &str| put_task(&clone, id, kind, touches, text);
    RUNNER.set(true);
    let _sweep = Sweep::begin();
    let whole = || super::super::ranked_in(&clone, "", &Reading::new(common.clone()));
    let first = ranked(&clone, &Reading::new(common.clone()), whole);
    let last = first.priority.len();
    assert!(names(&first.work).contains(&"standalone S2".to_owned()));
    let has = |work: &[String], id: &str| work.contains(&format!("standalone {id}"));
    // one put first is closed, the other stays
    let first = ["standalone S1", "standalone S2"].map(str::to_owned);
    karo_lane::pool_hold::run::write_priority(&common, &first, "x").unwrap();
    assert_eq!(same_as_whole(&clone)[..2], first);
    std::fs::rename(open.join("S1.md"), closed.join("S1.md")).unwrap();
    put("S4", "Lane", "docs/four.md, docs/six.md", "");
    stage(&clone, "S1 closed");
    let work = same_as_whole(&clone);
    let held_3 = last == 0 && work[0] == first[1] && !has(&work, "S1");
    assert!(held_3, "{work:?}");
    // the home set down, as the start log is asked
    let down = r#"{"feature": "standalone-tasks", "utc": "2026-12-26T14:11:51Z"}"#;
    std::fs::write(common.join("set-downs.jsonl"), format!("{down}\n")).unwrap();
    SWEEP.with_borrow(|s| s.as_ref().unwrap().made.0.lock().unwrap().take());
    ranked(&clone, &Reading::new(common.clone()), whole);
    put("S2", "Lane", "docs/five.md", "");
    stage(&clone, "S2 edited while its home is set down");
    same_as_whole(&clone);
    RUNNER.set(false);
}

// Catches a feature never started, its spec still a draft, whose tasks a hand-in edits offered by the kept ranking, where a whole one leaves
// them out (S3523): the class walks ask the start log of it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_draft_feature_never_started_is_not_offered_once_its_tasks_move() {
    let (_dir, clone) = sweep_world();
    let of = clone.join("specs/open/features/463-draft");
    std::fs::create_dir_all(&of).unwrap();
    std::fs::write(of.join("spec.md"), "# Draft\n\n**Status**: Draft\n").unwrap();
    let put = |text: &str| karo_os::testkit::tasks::put(&of, text);
    put("- [ ] T1 [perf] quicker `docs/a.md`\n");
    // promoted at once, so that no task of it waits for `develop`
    let promoted = |message: &str| {
        let on = stage(&clone, message);
        crate::testkit::git(&clone, &["update-ref", "refs/heads/develop", &on]);
    };
    promoted("a draft");
    let _sweep = Sweep::begin();
    let logs = Reading::new(clone.join(".git"));
    let first = ranked(&clone, &logs, || super::super::ranked_in(&clone, "", &logs));
    let drafted = |work: &[String]| work.iter().any(|w| w.starts_with("463 "));
    assert!(!drafted(&names(&first.work)));
    put("- [ ] T1 [perf] quicker yet `docs/a.md`\n- [ ] T2 [blocking] a stop `docs/b.md`\n");
    promoted("the draft edited");
    // the kept ranking says why it leaves them out, a whole one does not name them: the work alone is compared
    let logs = Reading::new(clone.join(".git"));
    let got = ranked(&clone, &logs, Ranking::default);
    let want = super::super::ranked_in(&clone, "", &logs);
    assert!(got.work == want.work && !drafted(&names(&got.work)));
}

// Catches the features' folders, which the runner keeps while the two they stand in do (S3523), kept over a move that brings a feature.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_feature_a_move_brings_is_listed_though_the_runner_keeps_the_folders() {
    use crate::builder_queue::{facts::feature_dirs, lasting::RUNNER};
    let (_dir, clone) = sweep_world();
    stage(&clone, "the features");
    RUNNER.set(true);
    let first = feature_dirs(&clone);
    assert_eq!(feature_dirs(&clone), first);
    let new = clone.join("specs/open/features/463-brought");
    std::fs::create_dir_all(&new).unwrap();
    std::fs::write(new.join("tasks.md"), "- [ ] T1 x\n").unwrap();
    stage(&clone, "463 brought");
    let now = feature_dirs(&clone);
    RUNNER.set(false);
    assert!(!first.contains(&new) && now.contains(&new), "{now:?}");
}

// Catches a hand-in that files or edits a task and has the freed place wait for a whole ranking (S3403); a task ranked in that is left out,
// stands in another place or is passed over for another reason than in a whole ranking; one that waited for the closed task left
// waiting; and a ranking with tasks ranked in that no whole one is made after.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn what_a_hand_in_files_or_edits_is_ranked_into_the_kept_ranking() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let of = clone.join("specs/open/features/462-efficiency-backlog");
    let staged = |message: &str| _ = stage(&clone, message);
    let take = |tasks: &[&str]| {
        let key = if tasks.is_empty() { "" } else { "462" };
        let at = clone.join("b0").to_string_lossy().into_owned();
        karo_text::builder_pool::write(&common, &[tree(&at, key, tasks)]).unwrap();
    };
    let whole = || super::super::ranked_in(&clone, "", &Reading::new(common.clone()));
    let same = || same_as_whole(&clone);
    staged("the tasks");
    take(&["T4"]);
    let _sweep = Sweep::begin();
    let logs = Reading::new(common.clone());
    let first = ranked(&clone, &logs, whole);
    let held_2 = first.passed.iter().any(|p| p.name == "462 T5");
    assert!(held_2, "{:?}", first.passed);
    // T4 handed in, T6 filed beside T3, and T2 edited to wait
    let tasks = of.join("tasks");
    let text = |t: &str| std::fs::read_to_string(tasks.join(format!("F462.{t}.md"))).unwrap();
    let (t2, t3) = (text("T2"), text("T3"));
    let put =
        |t: &str, text: &str| std::fs::write(tasks.join(format!("F462.{t}.md")), text).unwrap();
    put(
        "T6",
        &t3.replace("T3", "T6").replace("another", "a filed one"),
    );
    put(
        "T2",
        &t2.replace("its sibling", "its sibling (waits: T1 lands)"),
    );
    std::fs::create_dir_all(tasks.join("closed")).unwrap();
    std::fs::rename(tasks.join("F462.T4.md"), tasks.join("closed/F462.T4.md")).unwrap();
    staged("T4 handed in");
    take(&[]);
    let work = same();
    for (task, in_it) in [("T5", true), ("T6", true), ("T4", false), ("T2", false)] {
        let has = work.contains(&format!("462 {task}"));
        assert_eq!(has, in_it, "{task}: {work:?}");
    }
    assert!(!SWEEP.with_borrow(|s| s.as_ref().unwrap().made.get().unwrap().whole));
}

// Catches a task ranked in that is not seen to hold another that did not move, or that holds it on once it is edited, at work or not; and
// one ranked in whose names put first are not read.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_task_filed_holds_the_others_it_names_and_lets_them_go() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let tasks = clone.join("specs/open/features/462-efficiency-backlog/tasks");
    let staged = |message: &str| _ = stage(&clone, message);
    let take = |tasks: &[&str]| {
        let key = if tasks.is_empty() { "" } else { "462" };
        let at = clone.join("b0").to_string_lossy().into_owned();
        karo_text::builder_pool::write(&common, &[tree(&at, key, tasks)]).unwrap();
    };
    let same = || same_as_whole(&clone);
    staged("the tasks");
    take(&[]);
    let _sweep = Sweep::begin();
    let logs = Reading::new(common.clone());
    ranked(&clone, &logs, || super::super::ranked_in(&clone, "", &logs));
    let text = |t: &str| std::fs::read_to_string(tasks.join(format!("F462.{t}.md"))).unwrap();
    let t3 = text("T3");
    let put =
        |t: &str, text: &str| std::fs::write(tasks.join(format!("F462.{t}.md")), text).unwrap();
    // T7 filed to land before T3, which did not move itself; then edited to hold it no more
    put(
        "T7",
        &t3.replace("T3", "T7")
            .replace("another", "a need, lands before T3"),
    );
    staged("T7 filed");
    assert!(!same().contains(&"462 T3".to_owned()));
    put("T7", &t3.replace("T3", "T7").replace("another", "a need"));
    staged("T7 edited");
    assert!(same().contains(&"462 T3".to_owned()));
    // a task at work that is edited to name T5's file
    take(&["T7"]);
    assert!(same().contains(&"462 T5".to_owned()));
    put("T7", &text("T5").replace("T5", "T7"));
    staged("T7 edited at work");
    assert!(!same().contains(&"462 T5".to_owned()));
    std::fs::remove_file(tasks.join("F462.T7.md")).unwrap();
    take(&[]);
    staged("T7 taken out");
    assert!(same().contains(&"462 T5".to_owned()));
    // what joins the names put first, and the designated work, is ranked in as well
    let first = |names: &[&str]| {
        let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
        karo_lane::pool_hold::run::write_priority(&common, &names, "x").unwrap();
    };
    first(&["462 T5", "462 T3"]);
    assert_eq!(same()[..2], ["462 T5", "462 T3"]);
    first(&["462 T3"]);
    assert_eq!(same()[0], "462 T3");
    warm(&clone, &Reading::new(common.clone()));
    assert!(SWEEP.with_borrow(|s| s.as_ref().unwrap().made.get().unwrap().whole));
}

// Catches a task filed into the designated work that ends the kept ranking, or that stays out of it until a whole one is made; a severe bug
// left out, or a mild one let in; and what `make designate` names anew missed by the picks.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// SLOW: builds a repository and ranks its whole queue with git, which is what it proves
#[test]
fn a_task_the_designated_work_takes_in_is_ranked_into_the_kept_ranking() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let of = clone.join("specs/open/features/462-efficiency-backlog");
    let bug = |id: &str, how: &str| format!("- [ ] {id} [bugfix] [severity: {how}] a bug\n");
    let boxes = ["T1", "T2", "T3", "T4"].map(|t| format!("- [ ] {t} [touches: docs/{t}.md] one\n"));
    let boxes = boxes.concat() + &bug("T5", "critical") + &bug("T6", "theoretical");
    std::fs::remove_dir_all(of.join("tasks")).unwrap();
    karo_os::testkit::tasks::put(&of, &boxes);
    let turn = |turn: &dyn Fn(&mut Designated)| {
        designated::change(&common, |d| turn(d.get_or_insert_default())).unwrap();
    };
    turn(&|d| d.names = vec!["462 T1".to_owned()]);
    let whole = || super::super::ranked_in(&clone, "", &Reading::new(common.clone()));
    let _sweep = Sweep::begin();
    let first = ranked(&clone, &Reading::new(common.clone()), whole);
    assert_eq!(names(&first.work), ["462 T1"]);
    // T3 came of T2, which came of T1
    for (name, of) in [("462 T2", "462 T1"), ("462 T3", "462 T2")] {
        designated::filed(&common, name, &[of.to_owned()], None).unwrap();
    }
    designated::filed(&common, "462 T4", &[], Some(designated::OF_REPAIR)).unwrap();
    for name in ["462 T5", "462 T6"] {
        designated::filed(&common, name, &[], Some(designated::BUG)).unwrap();
    }
    let logs = Reading::new(common.clone());
    let got = ranked(&clone, &logs, Ranking::default);
    assert_eq!(got.work, whole().work);
    assert_eq!((&got.run, &got.set), (&whole().run, &whole().set));
    assert_eq!(got.work.len(), 5);
    turn(&|d| d.names = vec!["462 T6".to_owned()]);
    let made = std::cell::Cell::new(false);
    let _ = ranked(&clone, &Reading::new(common.clone()), || {
        made.set(true);
        whole()
    });
    assert!(made.get());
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
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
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
    // a ranking made for the other thread stays in no copy of this one's (S3469)
    let _ = kept::unheld(|| {
        assert_eq!(copy(), 3);
        r.clone()
    });
    assert_eq!(copy(), 4);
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
    let pick = |rank: &dyn Fn() -> Ranking| names(&ranked(&clone, &logs, rank).work);
    let again = || r.clone();
    // with none standing yet a pick ranks for itself, and keeps what it made
    assert_eq!(pick(&again), names(&r.work));
    let begun = (Instant::now(), asked());
    make(&shared, begun.clone(), || {
        // the next one is under way, and a pick is made
        assert_eq!(pick(&none), names(&r.work));
        none()
    });
    assert!(pick(&again).is_empty());
    make(&shared, (Instant::now(), asked()), || r.clone());
    make(&shared, begun, none);
    assert_eq!(pick(&none), names(&r.work));
}

// Catches the runner walking every feature for the designated work's set each time the branch moves, while its sweep keeps a ranking that holds
// it (S3497); a set so taken that lets in or leaves out a task otherwise than the whole walk; and one given past the ranking's own time, of
// another clone or after `make designate`.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches, POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_moved_branch_leaves_the_runner_the_set_of_its_kept_ranking() {
    use super::super::designated::{standing, WALKED};
    use crate::builder_queue::lasting::RUNNER;
    use crate::handout::idle::outside::over;
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let boxes = |key: &str, lines: &str| {
        let of = clone.join("specs/open/features").join(key);
        let _ = std::fs::remove_dir_all(of.join("tasks"));
        karo_os::testkit::tasks::put(&of, lines);
    };
    let staged = || {
        let git = |args: &[&str]| crate::testkit::git(&clone, args);
        git(&["add", "-A", "specs"]);
        let tree = git_ok(&clone, &["write-tree"]).unwrap();
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let made = ["commit-tree", "-p", "HEAD", "-m", "moved", tree.trim()];
        let made = git_ok(&clone, &[&who[..], &made].concat()).unwrap();
        git(&["update-ref", "refs/heads/staging", made.trim()]);
    };
    let turn = |turn: &dyn Fn(&mut Designated)| {
        designated::change(&common, |d| turn(d.get_or_insert_default())).unwrap();
    };
    let (home, other) = ("462-efficiency-backlog", "470-dep");
    boxes(home, "- [ ] T1 one\n- [ ] T2 two\n- [ ] T3 three\n");
    boxes(other, "- [ ] T1 a\n- [ ] T2 b\n");
    std::fs::write(
        clone.join("specs/open/features/470-dep/spec.md"),
        "# s\n\n**Status**: Open\n",
    )
    .unwrap();
    staged();
    turn(&|d| d.names = vec!["462 T1".to_owned(), "462 T2".to_owned(), "470".to_owned()]);
    RUNNER.set(true);
    let whole = || super::super::ranked_in(&clone, "", &Reading::new(common.clone()));
    let pick = || drop(ranked(&clone, &Reading::new(common.clone()), whole));
    // the set as the runner has it, which is the whole walk's, and how many whole walks it took
    let ask = || {
        let before = WALKED.get();
        let got = over(&common, &clone, true).unwrap();
        let walks = WALKED.get() - before;
        assert_eq!(got, standing(&clone).unwrap());
        (walks, got)
    };
    let sweep = Sweep::begin();
    assert_eq!(ask().0, 1, "no ranking yet");
    pick();
    // one closed, one filed that came of a member, and one filed in a feature designated whole
    boxes(
        home,
        "- [x] T1 one\n- [ ] T2 two\n- [ ] T3 three\n- [ ] T4 four\n",
    );
    boxes(other, "- [ ] T1 a\n- [ ] T2 b\n- [ ] T3 c\n");
    designated::filed(&common, "462 T4", &["462 T2".to_owned()], None).unwrap();
    staged();
    let (walks, set) = ask();
    assert_eq!(walks, 0);
    let members: Vec<&str> = set.members.iter().map(|m| &*m.name).collect();
    assert_eq!(members, ["462 T2", "462 T4", "470 T1", "470 T2", "470 T3"]);
    // a page of the feature's own
    std::fs::write(
        clone.join("specs/open/features/470-dep/spec.md"),
        "# s\n\nmore\n\n**Status**: Open\n",
    )
    .unwrap();
    staged();
    assert_eq!(ask().0, 0);
    // the coordinator's own commit, which ends the ranking itself
    boxes(
        home,
        "- [ ] T2 two\n- [ ] T3 three\n- [ ] T4 four\n- [ ] T5 five\n",
    );
    designated::filed(&common, "462 T5", &["462 T4".to_owned()], None).unwrap();
    staged();
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = ["commit", "-q", "-m", "moved"];
    crate::testkit::git(&clone, &[&who[..], &commit].concat());
    let (walks, set) = ask();
    assert!(walks == 0 && set.member("462 T5").is_some());
    // what the GM names anew is walked whole, and so is a ranking past its time
    turn(&|d| d.names = vec!["462 T3".to_owned()]);
    assert_eq!(ask().0, 1);
    pick();
    boxes(home, "- [ ] T3 three\n");
    staged();
    assert!(set_of(&clone).is_some() && set_of(&clone.join("x")).is_none());
    dated(|made| {
        let back = std::time::Duration::from_secs(kept::HELD_SECS);
        made.at = made.at.checked_sub(back).unwrap();
    });
    assert!(set_of(&clone).is_none());
    assert_eq!(ask().0, 1);
    drop(sweep);
    assert!(set_of(&clone).is_none());
    RUNNER.set(false);
}

// What [`set`] gives of `clone`, read by this clone's own records.
fn set_of(clone: &Path) -> Option<(Instant, super::super::designated::Set)> {
    set(clone, &Reading::new(clone.join(".git")))
}

// The ranking this thread's sweep holds, changed by `f`.
fn dated(f: impl FnOnce(&mut Made)) {
    SWEEP.with_borrow(|s| f(s.as_ref().unwrap().made.0.lock().unwrap().as_mut().unwrap()));
}

// Would catch: a part the runner keeps for its next pick (the holds, the repairs, the targets, `develop`'s lines, the fixes' rulings) still
// given after what it is read from moved, so that the runner ranks other than a command does.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn what_the_runner_keeps_gives_the_ranking_a_command_makes_after_every_move() {
    use crate::builder_queue::lasting::RUNNER;
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let git = |args: &[&str]| crate::testkit::git(&clone, args);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = |branch: &str| {
        git(&["add", "-A"]);
        git(&[&who[..], &["commit", "-q", "--allow-empty", "-m", "moved"]].concat());
        git(&["update-ref", branch, "HEAD"]);
    };
    let (staging, develop) = ("refs/heads/staging", "refs/heads/develop");
    commit(staging);
    git(&["update-ref", develop, "HEAD"]);
    let read = |runner: bool| {
        RUNNER.set(runner);
        let logs = Reading::new(common.clone());
        let asked = Asked::read(&clone, &logs);
        let r = super::super::ranked_in(&clone, "", &logs);
        RUNNER.set(false);
        let passed: Vec<_> = r
            .passed
            .iter()
            .map(|p| format!("{} {}", p.name, p.why))
            .collect();
        (names(&r.work), passed, asked.early, asked.repairs)
    };
    let mut last = read(true);
    let mut moved = |what: &str| {
        let kept = read(true);
        assert_eq!(kept, read(false), "{what}");
        assert_ne!(kept, last, "{what}");
        last = kept;
    };
    let of = clone.join("specs/open/features/462-efficiency-backlog");
    std::fs::remove_dir_all(of.join("tasks")).unwrap();
    karo_os::testkit::tasks::put(&of, "- [ ] T3 [touches: docs/c.md] one\n- [ ] T4 [touches: docs/a.md] two\n- [ ] T7 [touches: docs/b.md] `make new-one`\n");
    commit(staging);
    moved("a filing");
    git(&["update-ref", develop, staging]);
    moved("develop");
    karo_lane::pool_hold::set_until(&common, &["462 T4".to_owned()], ("a day", "t"), None).unwrap();
    moved("a hold");
    let mv = serde_json::json!({"move": super::super::early::EARLY, "task": "462 T3", "why": "too early", "until": "2999-01-01T00:00:00Z"});
    karo_lane::lane_log::write::append(&common, "2026-12-26T14:11:51Z", "move", &mv).unwrap();
    moved("a task held off");
    let entry = r#"{"repair": "r1", "feature": "462-efficiency-backlog", "tasks": ["T7"], "kind": "fix", "batch": "462-1", "why": "unplaced", "units": [], "attempt": "a.log"}"#;
    std::fs::write(common.join("karo-lane/repairs.jsonl"), format!("{entry}\n")).unwrap();
    moved("a repair");
}

// Catches a ranking taken in after a move that loses a task set aside for its size, or that ends on a moved task which is no longer open,
// or that reads a task of another feature as naming a moved one by its number alone.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// SLOW: builds a repository and ranks its whole queue with git, which is what it proves
#[test]
fn a_move_of_a_task_not_open_keeps_the_set_aside_ones() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let t3 = clone.join("specs/open/features/462-efficiency-backlog/tasks/F462.T3.md");
    let text = std::fs::read_to_string(&t3).unwrap();
    std::fs::write(&t3, text.replace("another", "another, as T99 was")).unwrap();
    stage(&clone, "T3 names T99");
    let logs = Reading::new(common);
    let mut r = super::super::ranked_in(&clone, "", &logs);
    let aside = super::super::Unsized {
        name: "462 T98".to_owned(),
        command: String::new(),
        why: String::new(),
    };
    r.oversized = vec![aside.clone()];
    let moved = Moved {
        anew: BTreeSet::from(["461 T99".to_owned()]),
        ..Moved::default()
    };
    let got = super::super::ranked::anew(r, &moved, &clone, &logs);
    assert_eq!(got.oversized, [aside]);
}

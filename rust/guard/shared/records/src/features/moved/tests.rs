// The reader of moved tasks' headers: a name read or passed over, a reference followed through one move or two, a loop stopped, the headers
// read once a process.

use super::*;
use karo_os::tempdir::TempDir;
use karo_os::testkit::tasks::moved as put;

fn r(feature: &str, task: &str) -> Reference {
    (feature.to_owned(), task.to_owned())
}

const MOVES: &str = "477 T241\t489 T07\n\n489 T07\t491 T2\n485 T9a\t490 T1\n";

// The moves of `lines`, `<old><tab><new>` and what may follow, in their order.
fn parse(lines: &str) -> Vec<Move> {
    let of = |w: &str| reference(w).unwrap();
    let cells = |l: &str| l.split('\t').map(str::to_owned).collect::<Vec<_>>();
    let lines = lines.lines().filter(|l| !l.is_empty()).map(cells);
    lines
        .map(|c| Move {
            from: of(&c[0]),
            to: of(&c[1]),
        })
        .collect()
}

// Catches a name of the field lost, or a word of it that names no task stopping the reader.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn every_name_a_header_has_is_read_the_earliest_first() {
    let moves = of_header("F491.T2", "F489.T07, x 470 T1 F477, F477.T241");
    let of = |from| Move {
        from,
        to: r("491", "T2"),
    };
    assert_eq!(moves, [of(r("477", "T241")), of(r("489", "T07"))]);
    assert!(of_header("notes", "S1").is_empty());
    assert_eq!(named("S1 F485.T9a,"), ["S1", "F485.T9a"]);
    let lines = |text: &str| field(text.lines().map(str::to_owned));
    assert_eq!(lines("---\nid: S1\nmoved-from: 'S2'\n---\n"), "S2");
    assert_eq!(lines("---\nid: S1\n---\nmoved-from: S2\n"), "");
}

// Would catch the old name of a task ticked as a line lost with the map: 66 of them have no file, only a line of a closed feature's list. A
// name quoted further on in a title is none of the task's.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_task_ticked_as_a_line_says_its_old_name_there() {
    let dir = TempDir::new("moved-lines");
    let home = dir.join("specs/closed/features/490-x");
    std::fs::create_dir_all(home.join("archive/tasks-done")).unwrap();
    let part = "# Done\n- [x] T45 (moved from 477 T739) a\n- [x] T46 [perf] b (moved from 477 T1)\n- [x] T47 (moved from there) c\n";
    for (file, text) in [
        ("archive/tasks-done/001-T45-T47.md", part),
        ("archive/index.json", "{}"),
        ("tasks-done.md", "- [x] T9a (moved from S3) d\n"),
        ("spec.md", "- [x] T1 (moved from S4) e\n"),
    ] {
        std::fs::write(home.join(file), text).unwrap();
    }
    let git = |args: &[&str]| assert!(karo_os::newest::git(&dir, args).is_some(), "{args:?}");
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "-A"]);
    git(&[
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-qm",
        "c",
    ]);
    let want = parse("477 T739\t490 T45\nS3\t490 T9a\n");
    assert_eq!(read(At::Tree(&dir)), want);
    assert_eq!(read(At::Rev(&dir, "main")), want);
}

// A revision's headers are read as a tree's are, each old name of a file, and a file that is no task's or a revision git does not know says none.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_revision_s_headers_are_read_as_a_tree_s_are() {
    let dir = TempDir::new("moved-rev");
    put(&dir, "477 T241\t489 T07\n489 T07\tS5\n485 T9a\t490 T1\n");
    std::fs::write(
        dir.join("specs/closed/notes.md"),
        "---\nmoved-from: S9\n---\n",
    )
    .unwrap();
    let git = |args: &[&str]| assert!(karo_os::newest::git(&dir, args).is_some(), "{args:?}");
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "-A"]);
    git(&[
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-qm",
        "c",
    ]);
    let mine = read(At::Tree(&dir));
    assert_eq!(mine.len(), 3);
    let theirs = read(At::Rev(&dir, "main"));
    assert!(theirs.len() == 3 && mine.iter().all(|m| theirs.contains(m)));
    assert!(read(At::Rev(&dir, "no-such")).is_empty());
}

// A task moved twice resolves through both moves; an unmoved one to itself.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_reference_is_followed_through_every_move_that_names_it() {
    let moves = parse(MOVES);
    assert_eq!(follow(&moves, &r("477", "T241")), Some(r("491", "T2")));
    assert_eq!(follow(&moves, &r("489", "T07")), Some(r("491", "T2")));
    assert_eq!(follow(&moves, &r("485", "T9a")), Some(r("490", "T1")));
    assert_eq!(follow(&moves, &r("477", "T242")), None);
    // another feature's task of the moved number is not moved
    assert_eq!(follow(&moves, &r("489", "T241")), None);
}

// A task's earlier names are read back through every move, and a loop gives a task no name of its own.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_task_s_earlier_names_are_read_back_through_every_move() {
    let moves = parse(MOVES);
    let twice = [r("477", "T241"), r("489", "T07")];
    assert_eq!(before(&moves, &r("491", "T2")), twice);
    assert_eq!(before(&moves, &r("490", "T1")), [r("485", "T9a")]);
    // moved on, or never moved to: none
    assert!(before(&moves, &r("489", "T07")).is_empty());
    assert!(before(&moves, &r("477", "T242")).is_empty());
    let looped = parse("1 T1\t2 T1\td\n2 T1\t1 T1\td\n");
    assert_eq!(before(&looped, &r("2", "T1")), [r("1", "T1")]);
    // as a commit names them, its own first, a standalone task's by its key
    let lone = parse("8001 T1\tS9\td\nS7\t9001 T01\td\n");
    let to = [r("standalone", "S9"), r("8001", "T1")];
    assert_eq!(ids(&lone, "standalone", "S9"), to);
    let from = [r("9001", "T01"), r("standalone", "S7")];
    assert_eq!(ids(&lone, "9001", "T01"), from);
}

// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_loop_stops_the_walk_and_a_move_that_would_close_one_is_named() {
    let moves = parse(MOVES);
    assert!(would_loop(&moves, &r("491", "T2"), &r("477", "T241")));
    assert!(would_loop(&moves, &r("491", "T2"), &r("491", "T2")));
    assert!(!would_loop(&moves, &r("491", "T2"), &r("492", "T1")));
    let looped = parse("1 T1\t2 T1\td\n2 T1\t1 T1\td\n");
    assert_eq!(follow(&looped, &r("1", "T1")), Some(r("2", "T1")));
}

// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn the_headers_are_read_once_a_process_and_none_moves_nothing() {
    let dir = TempDir::new("moved-once");
    assert_eq!(read(At::Tree(&dir)), Vec::new());
    put(&dir, MOVES);
    assert_eq!(resolve(&dir, "477", "T241"), r("491", "T2"));
    assert_eq!(resolve(&dir, "477", "T5"), r("477", "T5"));
    // read once: a later change is not seen by this process
    std::fs::remove_dir_all(dir.join("specs")).unwrap();
    assert_eq!(resolve(&dir, "477", "T241"), r("491", "T2"));
}

// Make's feature and task arguments read where each task stands now - a slug's number, a moved task's new feature leading, another
// feature's task qualified, the separator kept; nothing moved, or a word no task id, reads as written.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn make_s_arguments_and_a_ref_s_name_resolve_through_the_map() {
    let dir = TempDir::new("moved-args");
    std::fs::create_dir_all(dir.join("specs")).unwrap();
    put(&dir, MOVES);
    let args = |f: &str, t: &str| resolve_args(&dir, f, t);
    let pair = |f: &str, t: &str| Some((f.to_owned(), t.to_owned()));
    assert_eq!(
        args("477-lane-builder-followups", "T241"),
        pair("491", "T2")
    );
    assert_eq!(args("specs/485-x/", "T9a"), pair("490", "T1"));
    assert_eq!(args("477", "T241 T5"), pair("491", "T2 477:T5"));
    assert_eq!(args("477", "T5,485:T9a"), pair("477", "T5,490:T1"));
    assert_eq!(args("462", "T1,477:T241"), pair("462", "T1,491:T2"));
    assert_eq!(args("477", "T5 T6"), None);
    assert_eq!(args("477", "D10"), None);
    assert_eq!(args("477", "x:T241"), None);
    assert_eq!(args("main", "T241"), None);
    assert_eq!(args("477", ""), None);
    assert_eq!(resolve_name(&moves(&dir), "477-T241"), "491-T2");
    assert_eq!(resolve_name(&moves(&dir), "477-T5"), "477-T5");
    assert_eq!(resolve_name(&moves(&dir), "main-r12"), "main-r12");
    assert_eq!(resolve_name(&moves(&dir), "T241"), "T241");
}

// A state reader's pair, by number, name or path, and a trigger's feature read through the map; as written where none moved.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_state_reader_s_pair_and_a_trigger_s_feature_resolve_through_the_map() {
    let root = TempDir::new("moved-state");
    std::fs::create_dir_all(root.join("specs")).unwrap();
    put(&root, "477 T241\t489 T7\t2026-12-17\n");
    for f in ["477", "477-lane", "specs/477-lane/"] {
        assert_eq!(moved_to(&root, f, "T241"), Some(r("489", "T7")), "{f}");
    }
    assert_eq!(moved_to(&root, "477", "T5"), None);
    assert_eq!(moved_to(&root, "lane", "T241"), None);
    assert_eq!(feature_in(&root, "477", "ask:477-T241-hour"), "489");
    assert_eq!(
        feature_in(&root, "477", "round:plan-review|plan:477-lane-x#T241@3"),
        "489"
    );
    let repair = "round:spec-fidelity|plan:477-lane-x#T241-r640@3";
    assert_eq!(feature_in(&root, "477", repair), "489");
    assert_eq!(feature_in(&root, "477", "ask:477-T5-hour"), "477");
    assert_eq!(feature_in(&root, "477", "ask:lane-254"), "477");
}

// A feature's open task can become a standalone one, so a line may move a task to its id alone. Catches a reader given no feature for it,
// where every reader knows the standalone tasks by `standalone`.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_task_moved_to_a_standalone_one_is_read_as_its_id() {
    let alone = || r("standalone", "S118");
    let dir = TempDir::new("moved-standalone");
    std::fs::create_dir_all(dir.join("specs")).unwrap();
    put(&dir, "494 T12\tS118\t2026-12-20\n");
    assert_eq!(resolve(&dir, "494", "T12"), alone());
    assert_eq!(resolve(&dir, "standalone", "S118"), alone());
    assert_eq!(moved_to(&dir, "494-x", "T12"), Some(alone()));
    assert_eq!(feature_in(&dir, "494", "ask:494-T12-hour"), "standalone");
    assert_eq!(resolve_name(&moves(&dir), "494-T12"), "standalone-S118");
    let args = |tasks| resolve_args(&dir, "494", tasks);
    assert_eq!(args("T12"), Some(alone()));
    assert_eq!(
        args("T1,T12"),
        Some(("494".to_owned(), "T1,S118".to_owned()))
    );
    assert_eq!(args("T1"), None);
}

// Catches a standalone task that went into a feature read as never moved: the map names it by its id alone, its readers by `standalone`.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_standalone_task_s_old_id_is_followed_into_its_feature() {
    let dir = TempDir::new("moved-in");
    std::fs::create_dir_all(dir.join("specs")).unwrap();
    put(&dir, "S5\t489 T7\t2026-12-25\n");
    for f in [
        "standalone",
        "standalone-tasks",
        "specs/open/standalone-tasks/",
    ] {
        assert_eq!(moved_to(&dir, f, "S5"), Some(r("489", "T7")), "{f}");
    }
    assert_eq!(resolve(&dir, "standalone", "S5"), r("489", "T7"));
    assert_eq!(resolve(&dir, "standalone", "S6"), r("standalone", "S6"));
    let args = |f, tasks| resolve_args(&dir, f, tasks);
    let pair = |f: &str, t: &str| Some((f.to_owned(), t.to_owned()));
    assert_eq!(args("standalone", "S5"), pair("489", "T7"));
    assert_eq!(args("standalone", "S6,S5"), pair("standalone", "S6,489:T7"));
    assert_eq!(args("489", "S5 T1"), pair("489", "T7 T1"));
    assert_eq!(args("standalone", "S6"), None);
    assert_eq!(
        feature_in(&dir, "standalone", "ask:standalone-S5-hour"),
        "489"
    );
}

// Walked back from where a task stands, its old names are those that following every line of the map gives, in the map's order: through a
// chain, a line a later one replaces, and a ring.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn the_old_names_are_those_every_line_followed_gives() {
    let text = [
        "1 T1\t2 T2",
        "2 T2\t3 T3",
        "9 T9\t3 T3",
        "4 T4\t3 T3",
        "4 T4\t5 T5",
        "6 T6\t7 T7",
        "7 T7\t6 T6",
        "8 T8\tS1",
    ]
    .map(|l| format!("{l}\t2026-12-25\n"))
    .concat();
    let moves = parse(&text);
    let all: Vec<super::Reference> = moves
        .iter()
        .flat_map(|m| [m.from.clone(), m.to.clone()])
        .collect();
    for at in &all {
        let mut once = BTreeSet::new();
        let every: Vec<super::Reference> = moves
            .iter()
            .map(|m| m.from.clone())
            .filter(|f| f != at && super::follow(&moves, f).as_ref() == Some(at))
            .filter(|f| once.insert(f.clone()))
            .collect();
        assert_eq!(super::before(&moves, at), every, "{at:?}");
    }
    let three = super::before(&moves, &("3".to_owned(), "T3".to_owned()));
    assert_eq!(three.len(), 3, "{three:?}");
}

// Would catch a task moved while the lane's runner lives looked for where it stood till the runner ends, and a map read for each reference.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn the_newest_map_is_read_again_once_its_time_is_over() {
    let dir = TempDir::new("moved-kept");
    std::fs::create_dir_all(dir.join("specs")).unwrap();
    let at = Instant::now();
    assert_eq!(newest_by(dir.path(), at).len(), 0);
    put(&dir, MOVES);
    assert_eq!(newest_by(dir.path(), at + KEPT / 2).len(), 0);
    assert_eq!(newest_by(dir.path(), at + KEPT).len(), 3);
    assert_eq!(newest(dir.path()).len(), 3);
}

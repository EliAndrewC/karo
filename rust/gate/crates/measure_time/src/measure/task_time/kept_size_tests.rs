// A task's size read from the line its hand-in kept, and the tasks handed in and not landed.

use serde_json::json;

use super::super::events::ts;
use super::book::{Cell, Ledger};
use super::sized::{files_of, hand_ins, of_files, of_rows, sizes, waiting, HandIn, Size, Waiting};
use super::{beside, Key};
use karo_gate_core::ci::fixtures::{git_at, held_repo, put};

const SINCE: &str = "2026-12-01T00:00:00Z";

// A `done` row of `tasks` at the hour `hour` of 2026-12-02, its size of a change of `add` lines of one file where given.
fn done(hour: u32, tasks: &str, commit: &str, add: Option<u64>) -> String {
    let mut row = json!({"utc": format!("2026-12-02T{hour:02}:00:00Z"), "event": "done", "detail": tasks, "commit": commit, "handed_in": true});
    if let Some(add) = add {
        let files = [("rust/a/src/x.rs".to_owned(), add, 0)];
        row["size"] = json!(Size {
            commits: 1,
            ..of_files(&files, std::path::Path::new("/nonexistent"))
        });
    }
    row.to_string()
}

fn rows(lines: &[String]) -> Vec<HandIn> {
    hand_ins(&[lines.join("\n")])
}

fn key(feature: &str, task: &str) -> Key {
    (feature.to_owned(), task.to_owned())
}

// Catches a report that asks git for what the hand-in kept (there is no repository here), and a task built beside another left with no
// size. A line written twice, as two logs of one pool hold it, is one hand-in.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_landed_task_s_size_is_the_one_its_hand_in_kept() {
    let mut row: serde_json::Value =
        serde_json::from_str(&done(9, "451 T1", "aa", Some(7))).unwrap();
    row["also"] = json!(["T2"]);
    let keys = [key("451-x", "T1"), key("451-x", "T2")];
    let read = rows(&[row.to_string(), row.to_string()]);
    let got = sizes(std::path::Path::new("/nonexistent"), SINCE, &keys, &read);
    for (k, other) in [(&keys[0], "T2"), (&keys[1], "T1")] {
        let s = &got[k];
        assert_eq!(
            (s.code.add, s.code_files, s.crates, s.commits),
            (7, 1, 1, 1)
        );
        assert!(s.kept);
        assert_eq!(s.shared, [other]);
    }
}

// Catches the last line taken for the whole task where an earlier hand-in was of this task alone, which the last, a bundle's, leaves out;
// and the first line taken where the last holds both.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn the_last_hand_in_s_line_speaks_for_the_task_only_where_it_holds_them_all() {
    let keys = [key("451-x", "T1")];
    let size = |last: &str| {
        let read = rows(&[
            done(9, last, "bb", Some(9)),
            done(8, "451 T1", "aa", Some(7)),
        ]);
        let got = sizes(std::path::Path::new("/nonexistent"), SINCE, &keys, &read);
        got.get(&keys[0]).map(|s| s.code.add)
    };
    assert_eq!((size("451 T1"), size("451 T1,T2")), (Some(9), None));
}

// One commit of `files` on the branch checked out, its hash.
fn commit(root: &std::path::Path, subject: &str, files: &[(&str, &str)]) -> String {
    let when = "2026-12-02T08:00:00Z";
    for (path, text) in files {
        put(root, path, text);
        git_at(root, when, &["add", path]);
    }
    git_at(root, when, &["commit", "-q", "-m", subject]);
    git_at(root, when, &["rev-parse", "HEAD"])
}

// Catches: a kept size that lacks a later commit naming its task, which is no hand-in; a landed task that `develop` alone holds read as no lines; a file that two hand-ins changed counted twice; a task landed, of
// another feature, or handed in outside the window listed as waiting; and a commit git has lost told as a change of no lines.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn git_is_read_on_develop_too_and_for_the_tasks_still_waiting() {
    let dir = held_repo("kept-size");
    let root: &std::path::Path = &dir;
    let when = "2026-12-02T08:00:00Z";
    let main = git_at(root, when, &["rev-parse", "HEAD"]);
    git_at(root, when, &["checkout", "-q", "-b", "develop"]);
    let first = commit(root, "451 T1: a change", &[("rust/a/src/x.rs", "1\n2\n")]);
    let one = commit(root, "451 T3: a half", &[("rust/a/src/y.rs", "1\n")]);
    let two = commit(
        root,
        "451 T3: the rest",
        &[
            ("rust/a/src/y.rs", "1\n2\n"),
            ("rust/b/src/tests.rs", "1\n"),
        ],
    );
    git_at(root, when, &["checkout", "-q", "--detach", &main]);

    let landed = [key("451-x", "T1")];
    let got = sizes(root, SINCE, &landed, &[]);
    assert_eq!((got[&landed[0]].code.add, got[&landed[0]].crates), (2, 1));

    // the line its hand-in kept is taken, till a commit that is no hand-in names the task too
    let read = rows(&[done(1, "451 T1", &first, Some(40))]);
    let add = || sizes(root, SINCE, &landed, &read)[&landed[0]].code.add;
    assert_eq!(add(), 40);
    git_at(root, when, &["checkout", "-q", "develop"]);
    commit(root, "451 T1: mended", &[("rust/a/src/x.rs", "1\n2\n3\n")]);
    git_at(root, when, &["checkout", "-q", "--detach", &main]);
    assert_eq!(add(), 3);

    let lost = "1".repeat(40);
    let read = rows(&[
        done(1, "451 T9", "a1", Some(1)),
        done(5, "451 T1", "a2", Some(1)),
        done(5, "451 T3", &one, None),
        done(6, "451 T3", &two, None),
        done(7, "451 T4", &lost, None),
        done(8, "standalone S5", "a3", Some(5)),
        done(20, "451 T6", "a4", Some(1)),
    ]);
    let at = |hour: u32| ts(&format!("2026-12-02T{hour:02}:00:00Z")).unwrap();
    let asked = |only: &str| waiting(root, (at(4), at(12)), only, &landed, &read);
    let all = asked("");
    let ids: Vec<(&str, f64)> = all.iter().map(|w| (w.task.1.as_str(), w.at)).collect();
    assert_eq!(ids, [("T3", at(6)), ("T4", at(7)), ("S5", at(8))]);
    let both = all[0].size.as_ref().unwrap();
    assert_eq!((both.code.add, both.test.add), (2, 1));
    assert_eq!((both.code_files, both.test_files), (1, 1));
    assert_eq!((both.crates, both.commits), (2, 2));
    assert_eq!(all[1].size, None);
    assert_eq!(all[2].size.as_ref().unwrap().code.add, 5);
    let own: Vec<Waiting> = asked("standalone-tasks");
    assert_eq!(own, all[2..]);
}

// Catches a size not known printed as 0, and a cell out of its column.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_waiting_task_s_row_says_its_size_or_that_it_is_unknown() {
    let files = files_of("3\t1\trust/a/src/x.rs\n2\t0\ttests/x.sh\n".lines());
    let size = Size {
        commits: 1,
        ..of_files(&files, std::path::Path::new("/nonexistent"))
    };
    let at = ts("2026-12-02T08:00:00Z").unwrap();
    let row = |task: &str, size: Option<Size>| Waiting {
        at,
        task: key("451", task),
        size,
    };
    let mut out = String::new();
    let mut whole = Ledger::default();
    let cell = (key("451-x", "T3"), "tests".to_owned(), String::new());
    let took = Cell {
        min: 120.0,
        block: 60.0,
        fg: 0.0,
    };
    whole.cells.insert(cell, took);
    beside::waiting_table(&mut out, &whole, &[row("T3", Some(size)), row("T4", None)]);
    let want = "| task | handed in | minutes | blocking | commits | test lines | non-test lines | prose lines | test files | non-test files | crates |\n\
        |---|---|---|---|---|---|---|---|---|---|---|\n\
        | 451 T3 | 2026-12-02T08:00:00Z | 2.0 | 1.0 | 1 | +2 -0 | +3 -1 | +0 -0 | 1 | 1 | 1 |\n\
        | 451 T4 | 2026-12-02T08:00:00Z | 0.0 | 0.0 | unknown | unknown | unknown | unknown | unknown | unknown | unknown |\n";
    assert!(out.contains(want), "{out}");
}

// Catches a row of two tasks committed apart given the size of one of them, a commit that names both counted twice, a hand-in from before the window
// left out, and a row told too small where git has lost one of its commits.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_row_of_several_tasks_has_the_size_of_all_their_commits() {
    let dir = held_repo("row-size");
    let root: &std::path::Path = &dir;
    let x = ("rust/a/src/x.rs", "1\n2\n");
    let early = commit(root, "the early half", &[x]);
    commit(root, "451 T2: alone", &[("rust/a/src/y.rs", "1\n2\n3\n")]);
    commit(root, "451 T1 T2: both", &[("rust/b/src/tests.rs", "1\n")]);
    commit(root, "451 T3: another's", &[("rust/c/src/z.rs", "1\n")]);
    let log = root.join(".git").join(karo_text::names::POOL_LOG);
    let told = |hand_ins: &[String]| {
        std::fs::write(&log, hand_ins.join("\n")).unwrap();
        let both = vec![key("451", "T1"), key("451", "T2")];
        let rows = [
            both,
            vec![key("451", "T3")],
            vec![key("451", "T8"), key("451", "T9")],
        ];
        let got = of_rows(root, SINCE, &rows);
        got.iter()
            .map(|s| Size::cells(s.as_ref()).join(", "))
            .collect::<Vec<_>>()
    };
    let early = done(1, "451 T1", &early, None);
    assert_eq!(
        told(&[early.clone()]),
        ["5 / 1, 2 / 1, 2", "1 / 0, 1 / 0, 1", "-, -, -"]
    );
    let lost = done(2, "451 T1", &"1".repeat(40), None);
    assert_eq!(told(&[early, lost])[0], "-, -, -");
}

// Catches a change told twice where a landing was taken out and a repair or a second hand-in put the whole of it back: in a landed task's size,
// in the one its last hand-in kept, in a waiting task's and in a row of several tasks, where a task of which the filing
// alone stands keeps its own.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_change_taken_out_and_landed_again_is_counted_once() {
    let dir = held_repo("taken-out-size");
    let root: &std::path::Path = &dir;
    let when = "2026-12-02T08:00:00Z";
    let land = |task: &str, subject: &str, text: &str| {
        let file = format!("rust/a/src/{task}.rs");
        commit(root, subject, &[(&file, text)])
    };
    let out = |task: &str, sha: &str| {
        let file = format!("rust/a/src/{task}.rs");
        git_at(root, when, &["rm", "-q", &file]);
        let short = &sha[..10];
        let said = format!("eject: revert 451-x {task} ({short}) of snapshot {short} - red");
        git_at(root, when, &["commit", "-q", "-m", &said]);
    };
    let one = land("T1", "451 T1: a change", "1\n2\n");
    let two = land("T2", "451 T2: another", "1\n2\n3\n");
    put(root, "specs/t2.md", "its text\n");
    git_at(root, when, &["add", "specs"]);
    git_at(root, when, &["commit", "-q", "-m", "451 T2 filed"]);
    out("T1", &one);
    out("T2", &two);
    land("T1", "451 T1 repair r1: the change again", "1\n2\n4\n5\n");
    let keys = [key("451-x", "T1"), key("451-x", "T2")];
    let read = rows(&[
        done(1, "451 T1", &one, Some(2)),
        done(2, "451 T2", &two, Some(3)),
    ]);
    let got = sizes(root, SINCE, &keys, &read);
    let of = |s: &Size| (s.code.add, s.commits);
    assert_eq!((of(&got[&keys[0]]), of(&got[&keys[1]])), ((4, 1), (3, 2)));
    let log = root.join(".git").join(karo_text::names::POOL_LOG);
    std::fs::write(&log, "").unwrap();
    let both = of_rows(root, SINCE, &[keys.to_vec()]);
    assert_eq!(of(both[0].as_ref().unwrap()), (7, 3));

    // handed in again by no repair, its line holding the first hand-in's lines too
    let again = land("T2", "451 T2: another, again", "1\n2\n3\n4\n");
    let read = rows(&[
        done(5, "451 T2", &two, Some(3)),
        done(6, "451 T2", &again, Some(7)),
    ]);
    let got = sizes(root, SINCE, &keys[1..], &read);
    assert_eq!(of(&got[&keys[1]]), (4, 2));
    let at = |hour: u32| ts(&format!("2026-12-02T{hour:02}:00:00Z")).unwrap();
    let waits = waiting(root, (at(4), at(12)), "", &[], &read);
    assert_eq!(of(waits[0].size.as_ref().unwrap()), (4, 1));
}

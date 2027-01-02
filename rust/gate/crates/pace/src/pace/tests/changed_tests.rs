// The lines that given tasks changed, over a scratch clone.

use super::super::changed::{changed, rust, sizes, Key};
use super::super::finished;
use super::super::minutes::code_lines;
use super::World;

fn key(feature: &str, ids: &[&str]) -> Key {
    let ids = ids.iter().map(|id| (*id).to_owned());
    (feature.to_owned(), ids.collect())
}

// Catches tests left out, a task closed under a subject that does not name it lost, a task of documents taken for unknown, and one that was
// only filed, or has no commit at all, taken for one that changed nothing.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_s_commits_are_told_with_their_lines_and_none_is_no_zero() {
    let w = World::new("pace-changed");
    let tasks = "specs/open/features/532-own/tasks";
    for id in ["S1", "S2", "S3"] {
        w.file(
            &format!("specs/open/standalone-tasks/{id}.md"),
            "its section\n",
        );
    }
    w.file(&format!("{tasks}/F532.T22.md"), "its section\n");
    w.commit("S3 filed from the coordinator's tree");
    w.file("src/a.rs", "let x = 1;\nlet y = 2;\n");
    w.file("src/tests.rs", "// a test\n");
    let code = w.commit("S1: the code");
    std::fs::remove_file(w.place.tree.join("specs/open/standalone-tasks/S2.md")).unwrap();
    w.file("docs/a.md", "words\n");
    let documents = w.commit("S2: the documents");
    std::fs::remove_file(w.place.tree.join(format!("{tasks}/F532.T22.md"))).unwrap();
    w.file("src/b.rs", "let z = 3;\n");
    let closed = w.commit("a subject that names no task");
    let asked = [
        key("standalone", &["S1"]),
        key("standalone", &["S2"]),
        key("532", &["T22"]),
        key("standalone", &["S3"]),
        key("main", &["r7"]),
    ];
    let of = changed(&w.place.common, "2026-01-01T00:00:00Z", &asked).unwrap();
    let want = [
        Some(vec![(code, 3)]),
        Some(vec![(documents, 0)]),
        Some(vec![(closed, 1)]),
        None,
        None,
    ];
    assert_eq!(of, want);
}

// Catches a crate counted once a file, a file counted once a commit, one a file moved out of lost, a test's lines counted as code, and a task with no commit told as one
// that changed nothing.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_task_s_size_is_its_crates_and_its_lines_of_each_kind() {
    let w = World::new("pace-sizes");
    for id in ["S1", "S2"] {
        w.file(
            &format!("specs/open/standalone-tasks/{id}.md"),
            "its section\n",
        );
    }
    w.commit("S2 filed from the coordinator's tree");
    w.file("rust/gate/low/src/a.rs", "let x = 1;\nlet y = 2;\n");
    w.file("rust/gate/low/src/b.rs", "let z = 3;\n");
    w.file("rust/gate/top/tests/t.rs", "let t = 1;\n");
    w.file("docs/a.md", "one\ntwo\n");
    w.commit("S1: the code");
    // the same file again: one file still
    w.file("rust/gate/low/src/b.rs", "let z = 3;\nlet v = 4;\n");
    w.commit("S1: the rest of it");
    let since = "2026-01-01T00:00:00Z";
    let asked = [key("standalone", &["S1"]), key("standalone", &["S2"])];
    let of = sizes(&w.place.common, since, &asked).unwrap();
    assert_eq!(of, [Some([2, 4, 1, 2, 2, 1]), None]);
    assert_eq!(sizes(&w.place.common, since, &asked[1..]).unwrap(), [None]);
}

// Catches a task of documents and scripts alone told as one of Rust code, and one with no commit told as one that changed none.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn whether_a_task_changed_rust_code_is_told_by_its_files() {
    let w = World::new("pace-rust");
    w.file("rust/gate/low/src/a.rs", "let x = 1;\n");
    w.commit("S1: the code");
    w.file("scripts/a.sh", "true\n");
    w.file("rust/gate/low/Cargo.toml", "[package]\n");
    w.commit("S2: a script");
    let asked = ["S1", "S2", "S3"].map(|id| key("standalone", &[id]));
    let of = rust(&w.place.common, "2026-01-01T00:00:00Z", &asked).unwrap();
    assert_eq!(of, [Some(true), Some(false), None]);
}

// Catches a change told twice where its first landing was taken out and a repair handed it in again: in `make ttt`, and in the lines that `make pace`
// holds a task to.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_change_taken_out_and_handed_in_again_is_counted_once() {
    let w = World::new("pace-taken-out");
    let (file, text) = ("rust/gate/low/src/a.rs", "let x = 1;\nlet y = 2;\n");
    w.file(file, text);
    let first = w.commit("S1: the code");
    w.file(file, "");
    w.commit(&format!(
        "eject: revert standalone-tasks S1 ({first}) of snapshot {first} - red"
    ));
    w.file(file, text);
    let again = w.commit("S1 repair r1: the code again");
    let since = "2026-01-01T00:00:00Z";
    let asked = [key("standalone", &["S1"])];
    let of = sizes(&w.place.common, since, &asked).unwrap();
    assert_eq!(of, [Some([1, 2, 0, 0, 1, 0])]);

    let common = &w.place.common;
    let rev = finished::branch(common);
    let out = finished::taken_out(common, &rev).unwrap();
    let of =
        |hash: &String, subject: &str| (hash.clone(), subject.to_owned(), vec![file.to_owned()]);
    let commits = [of(&again, "S1 repair r1: x"), of(&first, "S1: x")];
    let lines = code_lines(common, &[&first, &again]).unwrap();
    let done = finished::Done {
        feature: "standalone".to_owned(),
        tasks: vec!["S1".to_owned()],
        utc: String::new(),
        turns: 0.0,
        tokens: None,
        of_builders: None,
        clock: None,
    };
    let lines = done.lines(&commits, &finished::Closings::new(), &lines, &out);
    assert_eq!((lines.code, lines.tests()), (2, 0));
}

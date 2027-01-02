// An expedite's steps, in order and on a repository held in memory, with the tests and the push stood in for.

use std::cell::RefCell;
use std::path::Path;
use std::process::Command;

use karo_lane::owed_due::open_ids;
use karo_os::tempdir::TempDir;

use super::super::fixtures::{commit, git, held_repo};
use super::{cli, exit_of, push_of, steps, tests_of, Runs, USAGE};

const WHY: &str = "the gate hangs";

// A repository with a complete feature whose commit changes engine code, main behind it.
fn fix(tag: &str) -> TempDir {
    karo_project::testkit::shop();
    let dir = held_repo(tag);
    let spec = "# F\n\n## Review history\n\nStatus: FAITHFUL\n";
    commit(&dir, "specs/open/features/9-x/spec.md", spec);
    commit(&dir, "specs/open/features/9-x/tasks.md", "# Tasks\n");
    commit(&dir, "pool/m.json", "x = 1\n");
    main_is_head(&dir);
    commit(&dir, "pool/m.json", "x = 2\n");
    dir
}

fn main_is_head(dir: &Path) {
    git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}

fn run(
    dir: &Path,
    why: &str,
    tests: &dyn Fn() -> i32,
    push: &dyn Fn(&str) -> i32,
) -> Result<String, String> {
    steps(
        (dir, &dir.join(".git")),
        Some("9-x"),
        why,
        60,
        &Runs { tests, push },
    )
}

// Catches a push before the tests, and a gate written down only after the push, which a command cut short there would leave unsaid.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.gate_excused.
#[test]
fn the_tests_run_first_and_the_gate_is_owed_before_the_push() {
    let dir = fix("expedite");
    let did = RefCell::new(Vec::new());
    let owed = || open_ids(&dir.join(".git")).len();
    let tests = || {
        did.borrow_mut().push(format!("tests, {} owed", owed()));
        0
    };
    let push = |why: &str| {
        did.borrow_mut()
            .push(format!("push for {why}, {} owed", owed()));
        main_is_head(&dir);
        // a push that merged another session's edits ends so, and is made all the same
        3
    };
    let said = run(&dir, WHY, &tests, &push).unwrap();
    assert!(said.contains("is on main. Owed #1: tell the GM"), "{said}");
    assert_eq!(
        did.take(),
        ["tests, 0 owed", "push for the gate hangs, 1 owed"]
    );
    assert_eq!(owed(), 1);
}

// Catches a change pushed on red tests, or one that its tests did not see, and a gate left owed for a push that was refused.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.gate_excused.
#[test]
fn a_red_test_a_moved_commit_or_a_refused_push_leaves_main_and_the_list_alone() {
    let dir = fix("expedite-red");
    let never = |_: &str| unreachable!();
    let red = run(&dir, WHY, &|| 1, &never).unwrap_err();
    assert!(red.contains("are red"), "{red}");
    let refused = run(&dir, WHY, &|| 0, &|_| 1).unwrap_err();
    assert!(refused.contains("refused (exit 1"), "{refused}");
    let moving = || {
        commit(&dir, "pool/m.json", "x = 3\n");
        0
    };
    let moved = run(&dir, WHY, &moving, &never).unwrap_err();
    assert!(moved.contains("moved while its tests ran"), "{moved}");
    assert!(open_ids(&dir.join(".git")).is_empty());
}

// Catches tests run for minutes before a refusal that could be said at once.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.gate_excused.
#[test]
fn what_no_expedite_serves_is_refused_before_any_test_runs() {
    let dir = fix("expedite-not");
    let refused = |feature: Option<&str>, why: &str| {
        let runs = Runs {
            tests: &|| unreachable!(),
            push: &|_| unreachable!(),
        };
        steps((&dir, &dir.join(".git")), feature, why, 60, &runs).unwrap_err()
    };
    assert_eq!(refused(Some("9-x"), "hurry"), USAGE);
    assert!(refused(None, WHY).contains("REFUSE(feature-complete)"));
    std::fs::write(dir.join("pool/m.json"), "x = 9\n").unwrap();
    assert!(refused(Some("9-x"), WHY).contains("uncommitted changes"));
    main_is_head(&dir);
    commit(&dir, "pool/m.json", "x = 9\n");
    crate::state::write(&dir, "green-local", "done").unwrap();
    assert!(refused(Some("9-x"), WHY).contains("nothing here needs an expedite"));
    let off = r#"{"validation": {"state": "off", "why": "main can wait", "who": "E", "utc": "2026-12-17T19:00:00Z"}}"#;
    karo_os::testkit::knobs::write(&dir, off);
    assert!(refused(Some("9-x"), WHY).contains("make develop-fix"));
}

// Catches a fix built on `develop` taking to main, past the gate, every change that waits there.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.gate_excused.
#[test]
fn a_tree_that_holds_more_than_the_fix_over_main_is_refused() {
    let dir = fix("expedite-more");
    commit(&dir, "pool/other.json", "y = 1\n");
    let never = |_: &str| unreachable!();
    let why = run(&dir, WHY, &|| unreachable!(), &never).unwrap_err();
    assert!(why.contains("over origin/main: 2 commits"), "{why}");
    main_is_head(&dir);
    let none = run(&dir, WHY, &|| unreachable!(), &never).unwrap_err();
    assert!(none.contains("over origin/main: 0 commits"), "{none}");
}

// Catches the crates' tests measured from develop, and a push that excuses more or less than the green gate.
#[test]
fn the_tests_are_read_from_main_and_the_push_carries_the_reason() {
    karo_project::testkit::shop();
    let dir = TempDir::new("expedite-commands");
    let said = |c: &Command| format!("{c:?}");
    assert!(said(&tests_of(&dir)).contains(r#""rust-test" "RUST_OWN=origin/main""#));
    let push = push_of(&dir, WHY);
    assert!(said(&push).ends_with(r#"scripts/sync-with-main.sh" "done""#));
    let set: Vec<_> = push
        .get_envs()
        .filter_map(|(k, v)| Some((k.to_str()?, v?.to_str()?)))
        .collect();
    assert_eq!(set, [("EXPEDITE_OK", WHY), ("GATE_STAMP_OK", WHY)]);
    assert_eq!(exit_of(&mut Command::new("/no/such/program"), &dir), 1);
}

#[test]
fn the_command_reads_its_reason_from_make() {
    let dir = held_repo("expedite-cli");
    let got = cli(&dir, None);
    assert_eq!((got.code, got.stderr), (1, format!("expedite: {USAGE}\n")));
}

// Which of a hand-in's tasks its message completes.

use karo_gate_core::ci::fixtures::{repo, tasks, tasks_done};

use super::*;

// A hand-in of 77's T01, T02 and T03, its commit `commit`.
fn handed(commit: &str) -> HandIn {
    HandIn {
        feature: "77".into(),
        tasks: vec!["T01".into(), "T02".into(), "T03".into()],
        commit: commit.into(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

// T02 is left open to a closed task, T03 to an open one.
const RESTS: &str = "77 T01: work\n\nCompletes: T01\nLeaves open: T02 -> T09\nLeaves open: T03 -> T08\n\nDecisions: none";

// Would catch a hand-in whose commit's message cannot be read losing its done line's tasks.
#[test]
fn a_hand_in_whose_message_cannot_be_read_keeps_its_tasks() {
    let h = handed("0");
    assert_eq!(told(&h, None, &|_| Vec::new()), h);
}

// A task the hand-in's message builds inside it (`Built here: T02`) is completed by it though its `Completes:` line names only T01;
// a task named by neither line (T03) is not.
#[test]
fn a_task_built_inside_the_hand_in_is_completed_by_it() {
    let message = "77 T01: work\n\nCompletes: T01\nBuilt here: T02 - its piece\n\nDecisions: none";
    let done = told(&handed("0"), Some(message), &|_| Vec::new());
    assert_eq!(done.tasks, ["T01", "T02"]);
}

// A task its message leaves open is completed once every rest it was filed as is closed, and not while one is open.
#[test]
fn a_task_left_open_to_closed_rests_alone_is_completed() {
    let open = |key: &str| {
        assert_eq!(key, "77");
        vec!["T08".to_owned()]
    };
    let done = told(&handed("0"), Some(RESTS), &open);
    assert_eq!(done.tasks, ["T01", "T02"]);
}

// Would catch the message read of another commit than the hand-in's, or the rests read elsewhere than at the tree's HEAD.
// SLOW: what it asks is that git's own commit and tree are read, which takes a repository with both
#[test]
fn the_message_is_the_commit_s_and_the_open_tasks_are_the_head_s() {
    let root = repo("lane-completed-rests");
    let home = "specs/open/features/77-x";
    tasks(&root, home, &["T08 open"]);
    tasks_done(&root, home, &["T09 withdrawn"]);
    git(&root, &["add", "-A"]).unwrap();
    git(&root, &["commit", "-qm", RESTS]).unwrap();
    let commit = git(&root, &["rev-parse", "HEAD"]).unwrap();
    let done = completed(&root, &handed(commit.trim()));
    assert_eq!(done.tasks, ["T01", "T02"]);
}

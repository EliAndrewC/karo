// A hand-in's tree that gives a second task the id of a ticked line is refused; one whose file has an id of its own is not.

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_gate_land_base::testkit::held::repo;

use super::refused;

// Asserts SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move.
#[test]
fn a_file_under_the_id_of_a_ticked_line_is_refused_and_one_of_its_own_id_is_not() {
    let (_dir, root) = repo("own-tick-twice");
    let done = "specs/open/features/451-x/tasks-done.md";
    commit(&root, done, "- [x] T9 ticked as a line\n");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let own = |id: &str| format!("---\nid: F451.{id}\ntitle: a find\n---\n\nWhy.\n");
    put(
        &root,
        "specs/open/features/451-x/tasks/F451.T70.md",
        &own("T70"),
    );
    assert_eq!(refused(&root, &base), Ok(()));
    put(
        &root,
        "specs/open/features/451-x/tasks/F451.T9.md",
        &own("T9"),
    );
    let why = refused(&root, &base).unwrap_err();
    let says = "feature 451: task id T9 is on two task lines at ";
    assert!(why.starts_with(says), "{why}");
    assert_eq!(why.lines().count(), 1, "{why}");
}

// Would catch a hand-in whose edit of a task's file makes two tasks wait on each other, as 532 T22's did of T24 and T64 (S2747).
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn an_edit_that_makes_two_tasks_wait_on_each_other_is_refused() {
    let (_dir, root) = repo("own-tick-round");
    let waits = |id: &str, on: &str| {
        let text = format!("---\nid: F451.{id}\ntitle: a find\nwaits-on: {on}\n---\n\nWhy.\n");
        put(
            &root,
            &format!("specs/open/features/451-x/tasks/F451.{id}.md"),
            &text,
        );
    };
    let base = git(&root, &["rev-parse", "HEAD"]);
    waits("T70", "F451.T71");
    waits("T71", "F451.T72");
    assert_eq!(refused(&root, &base), Ok(()));
    waits("T71", "F451.T70");
    let why = refused(&root, &base).unwrap_err();
    let says = "F451.T70 waits on F451.T71, which waits on F451.T70: none of them could start";
    assert!(why.starts_with(says), "{why}");
}

// Would catch a hand-in that rewrites a task's file in a form the lane's runner does not read, as S3730's did of S3452 and S3591 (S3738).
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_task_file_rewritten_in_a_form_no_tool_at_work_reads_is_refused() {
    let (_dir, root) = repo("own-tick-form");
    let path = "specs/open/features/451-x/tasks/F451.T70.md";
    let text = |title: &str| format!("---\nid: F451.T70\ntitle: {title}\n---\n\nWhy.\n");
    commit(&root, path, &text("a find"));
    let base = git(&root, &["rev-parse", "HEAD"]);
    put(&root, path, &text("a find, reworded"));
    assert_eq!(refused(&root, &base), Ok(()));
    put(&root, path, &text("|a find|"));
    let why = refused(&root, &base).unwrap_err();
    let says = "hand in the code that reads the new form first";
    assert!(why.contains(says) && why.contains("F451.T70.md: "), "{why}");
}

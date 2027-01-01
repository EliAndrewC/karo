// A task file in a form this build does not read, as `«...»` round a value stands for the quotes the build before S3730 kept.

use karo_gate_core::ci::fixtures::{git, put};

use super::{introduced, misread, refusal};

const WAIT: &str = "counted once. (waits: 2027-01-30T15:00Z)";

fn file(title: &str, description: &str, more: &str) -> String {
    format!("---\nid: S1\ntitle: {title}\ndescription: {description}\n{more}---\n\nWhy.\n")
}

// Would catch a rewrite of S3730's kind let through (a dated wait or a hold lost to the runner), or a plain edit refused.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_value_put_in_marks_is_misread_and_an_edit_is_not() {
    let old = file("t", WAIT, "waits-on: S2\n");
    let why = |new: &str| misread("S1.md", &old, new);
    let marked = why(&file("t", &format!("«{WAIT}»"), "waits-on: S2\n")).unwrap();
    let held = marked.contains("its `description` reads as its old value in marks");
    assert!(held, "{marked}");
    // a value with no wait in it too, since a hold ends where its task reads otherwise
    assert!(why(&file("\"t", WAIT, "")).is_none());
    assert!(why(&file("[t]", WAIT, "")).is_some());
    let listed = why(&file("t", WAIT, "waits-on: [S2]\n")).unwrap();
    assert!(listed.contains("`waits-on` names `[S2]`"), "{listed}");
    for edit in [
        file("t", WAIT, ""),
        file("t, reworded", "no wait now.", "waits-on: S3\n"),
        // the quotes this build's reader takes off
        file("t", &format!("'{WAIT}'"), "waits-on: S2\n"),
    ] {
        assert_eq!(why(&edit), None, "{edit}");
    }
    // one that stood so is no fault of a later edit
    let bad = file("t", WAIT, "waits-on: soon\n");
    assert_eq!(misread("S1.md", &bad, &bad), None);
    let stood = file("«t»", WAIT, "");
    assert_eq!(misread("S1.md", &stood, &stood), None);
}

// Would catch a wait moved into a field the tools at work do not know, or an edit that only takes a wait out refused.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_wait_moved_to_a_field_no_tool_knows_is_misread_and_one_taken_out_is_not() {
    let old = file("t", WAIT, "waits-on: S2, S3\n");
    let why = |new: &str| misread("S1.md", &old, new);
    for (description, more) in [
        (
            "counted once.",
            "waits-on: S2, S3\nwaits-until: 2027-01-30T15:00Z\n",
        ),
        (WAIT, "waits: S2, S3\n"),
        (WAIT, "waits-on: S2\nafter: S3\n"),
    ] {
        let moved = why(&file("t", description, more)).unwrap();
        assert!(moved.contains("a field of no wait"), "{moved}");
    }
    for more in [
        "waits-on: S3\nnote: S23, AS2\n",
        "waits-on: S2, S3\nnote: S3\n",
    ] {
        assert_eq!(why(&file("t", "counted once.", more)), None, "{more}");
    }
}

// Would catch a new task filed in the form with a wait no tool at work sees.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_new_file_is_misread_where_marks_hide_its_wait() {
    let why = |new: &str| misread("S1.md", "", new);
    for clause in ["(waits: 2027-01-30T15:00Z)", "(waits: T1 lands)"] {
        let hid = why(&file("t", &format!("|x {clause}|"), "")).unwrap();
        assert!(hid.contains("inside marks, so no wait"), "{hid}");
    }
    for reads in [WAIT, "|x|", "", "(waits: 2027-01-30T15:00Z) x ("] {
        assert_eq!(why(&file("t", reads, "")), None, "{reads}");
    }
    assert_eq!(why("no header"), None);
}

// Would catch a change of form told with a line for each of its hundreds of files.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_refusal_names_three_files_and_counts_the_rest() {
    let all = ["a", "b", "c", "d", "e"].map(str::to_owned);
    assert_eq!(refusal(&[]), None);
    let few = refusal(&all[..3]).unwrap();
    assert!(few.contains(" - a; b; c: where your work changes"), "{few}");
    let many = refusal(&all).unwrap();
    assert!(many.contains(" - a; b; c; and 2 more: "), "{many}");
}

// SLOW: it makes real commits, since the code under test reads git.
// Would catch a closed task, a page beside the tasks or a deleted file asked, or a commit git does not hold read as one with no fault.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_commit_is_asked_of_its_open_task_files_alone() {
    let dir = karo_os::tempdir::TempDir::new("task-forms");
    let root = dir.path();
    let at = |name: &str| format!("specs/open/standalone-tasks/{name}.md");
    let committed = |tag: &str| {
        git(root, &["add", "-A"]);
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        git(root, &[&who[..], &["commit", "-qm", tag]].concat());
        git(root, &["tag", tag]);
    };
    git(root, &["init", "-q"]);
    put(root, &at("S1"), &file("t", WAIT, ""));
    put(root, &at("S2"), &file("t", WAIT, ""));
    committed("a");
    std::fs::remove_file(root.join(at("S2"))).unwrap();
    put(root, &at("S1"), &file("«t»", WAIT, ""));
    for aside in ["notes", "closed/S3"] {
        put(root, &at(aside), "no header\n");
    }
    committed("b");
    let found = introduced(root, "a", "b").unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    let held = found[0].starts_with("S1.md: its `title` reads as ");
    assert!(held, "{found:?}");
    let gone = introduced(root, "a", "no-such").unwrap_err();
    assert!(gone.contains("git diff"), "{gone}");
}

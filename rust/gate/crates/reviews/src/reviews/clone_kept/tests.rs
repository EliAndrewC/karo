use super::{every, keep, let_go, stands, PREFIX};
use crate::reviews::tests::{bare, dir, gits};

// A commit kept outlives the checkout that takes its tree off it, until it is let go. A repository with no `staging` keeps none, and
// neither does a revision that names no commit.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn a_commit_is_kept_by_ref_until_it_is_let_go() {
    let d = bare("clone-kept");
    gits(&d, "git init -q && git commit -q --allow-empty -m base");
    assert_eq!(keep(&d, "HEAD"), None);
    gits(&d, "git update-ref refs/heads/staging HEAD");
    gits(&d, "git checkout -q --detach");
    gits(&d, "git commit -q --allow-empty -m ruling");
    let name = keep(&d, "HEAD").unwrap();
    gits(&d, "git checkout -q --detach refs/heads/staging");
    let sha = name.strip_prefix(PREFIX).unwrap();
    assert!(stands(&d, &name));
    assert_eq!(every(&d), [sha]);
    // two kept are read oldest first
    gits(&d, "git commit -q --allow-empty -m second");
    let second = keep(&d, "HEAD").unwrap();
    assert_eq!(every(&d).len(), 2);
    let_go(&d, second.strip_prefix(PREFIX).unwrap());
    assert_eq!(keep(&d, "no-such-commit"), None);
    let_go(&d, sha);
    assert!(!stands(&d, &name) && every(&d).is_empty());
}

// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn outside_a_repository_nothing_is_kept() {
    let d = dir("clone-kept-none");
    assert!(keep(&d, "HEAD").is_none() && every(&d).is_empty());
}

// What a tool's commit holds that `staging` lacks: a file it has not, one without a line put in; not a task the filing closed on the way,
// a plan rolled over, nor a file outside `specs/` that another wrote in since.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_commit_s_files_that_staging_lacks_are_named() {
    let d = bare("clone-kept-lacks");
    let (one, two) = ("specs/open/tasks/F1.T1.md", "specs/open/tasks/F1.T2.md");
    let write = |files: &[(&str, &str)]| {
        for (rel, text) in files {
            let at = d.join(rel);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text).unwrap();
        }
    };
    let commit = |what: &str| gits(&d, &format!("git add -A && git commit -q -m {what}"));
    gits(&d, "git init -q");
    write(&[(one, "base\n")]);
    commit("base");
    write(&[
        (one, "base\nnote\n"),
        (two, "new\n"),
        ("specs/plan.md", "x\n"),
        ("knob", "k\n"),
    ]);
    commit("task");
    let task = gate_head(&d);
    assert!(super::lacks(&d, &task).is_empty());
    gits(&d, "git update-ref refs/heads/staging HEAD^");
    assert_eq!(super::lacks(&d, &task), ["knob", one, two, "specs/plan.md"]);
    std::fs::remove_file(d.join(two)).unwrap();
    write(&[
        ("specs/closed/F1.T2.md", "new\n"),
        ("specs/plan.md", "rolled\n"),
        ("knob", "later\n"),
    ]);
    commit("filed");
    gits(&d, "git update-ref refs/heads/staging HEAD");
    assert!(super::lacks(&d, &task).is_empty());
}

// The id of the commit `d` stands at.
fn gate_head(d: &std::path::Path) -> String {
    super::full(d, "HEAD").unwrap()
}

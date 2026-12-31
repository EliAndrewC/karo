// The queue of a project whose tree nobody moves: the tree stands at an old commit while `staging` and `develop` go on.

use super::*;

use crate::testkit::git;

// The open standalone tasks and features of the tree, committed, and the branches `on` moved onto them.
fn commit(clone: &Path, on: &[&str]) {
    git(clone, &["add", "-A"]);
    git(clone, &["commit", "-q", "-m", "the record"]);
    for branch in on {
        git(
            clone,
            &["update-ref", &format!("refs/heads/{branch}"), "HEAD"],
        );
    }
}

fn task(clone: &Path, at: &str, id: &str, header: &str) {
    let own = format!("---\nid: {id}\ntitle: own work\ntype: Lane\n{header}---\n\nWhy.\n");
    let file = clone.join(format!("specs/{at}/standalone-tasks/{id}.md"));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, own).unwrap();
}

fn close(clone: &Path, id: &str) {
    std::fs::remove_file(clone.join(format!("specs/open/standalone-tasks/{id}.md"))).unwrap();
    task(clone, "closed", id, "");
}

fn standalone(r: &Ranking) -> Vec<String> {
    let all = names(&r.work).into_iter();
    all.filter(|n| n.starts_with("standalone ")).collect()
}

const BOTH: [&str; 2] = ["staging", "develop"];

// The case of 2026-12-31: S1 was closed on `develop`, and S2 stood as waiting on it until the tree was moved by hand. Would catch a wait
// read from the tree, one met by `staging` alone, and a task, a home or a feature the tree lacks never offered.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_tree_that_stands_behind_holds_no_task_back_and_hides_none() {
    let (_dir, clone) = world("behind", "");
    answered(&clone);
    commit(&clone, &BOTH);
    let old = git(&clone, &["rev-parse", "HEAD"]);
    task(&clone, "open", "S1", "");
    task(&clone, "open", "S2", "waits-on: S1\n");
    task(&clone, "open", "S3", "waits-on: F9101\n");
    let at = clone.join("specs/open/features/9101-new");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("spec.md"), crate::testkit::OPEN_SPEC).unwrap();
    karo_os::testkit::tasks::put(&at, "- [ ] T1 its work\n");
    commit(&clone, &BOTH);
    let ranks = || {
        let tip = git(&clone, &["rev-parse", "HEAD"]);
        git(&clone, &["checkout", "-q", "--detach", &old]);
        assert!(!clone.join("specs/open/standalone-tasks").exists());
        let r = ranked(&clone, "");
        git(&clone, &["checkout", "-q", "--detach", &tip]);
        r
    };
    let r = ranks();
    assert_eq!(standalone(&r), ["standalone S1"]);
    assert!(names(&r.work).contains(&"9101 T1".to_owned()));
    // closed on staging alone: the wait stands till its promotion
    close(&clone, "S1");
    commit(&clone, &["staging"]);
    assert_eq!(standalone(&ranks()), Vec::<String>::new());
    // its done commit there, S2's tree starts at staging's tip, which holds it
    let subject = "S1: built";
    git(&clone, &["commit", "-q", "--allow-empty", "-m", subject]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(standalone(&ranks()), ["standalone S2"]);
    let tasks = ["S2".to_owned()];
    let start = super::super::super::staging_start::staging_start(&clone, "standalone", &tasks);
    assert!(start.unwrap().contains("whose done commit"));
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert_eq!(standalone(&ranks()), ["standalone S2"]);
    // a feature its Status closes, then one in the closed folder
    let done = crate::testkit::OPEN_SPEC.replace("Open", "Done");
    std::fs::write(at.join("spec.md"), done).unwrap();
    commit(&clone, &BOTH);
    let r = ranks();
    assert_eq!(standalone(&r), ["standalone S2", "standalone S3"]);
    assert!(!names(&r.work).contains(&"9101 T1".to_owned()));
}

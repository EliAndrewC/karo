use std::path::{Path, PathBuf};

use super::super::staging_start;
use super::{crate_of, named, DEVELOP, STAGING};
use crate::builder_queue::{lasting, memo};
use crate::testkit::git;
use karo_os::tempdir::TempDir;
use karo_records::features::task_file;

const HOME: &str = "specs/open/standalone-tasks";
const QUEUE: &str = "rust/guard/shared/queue/src/a.rs";

// Commits `files` on `parent` in the clone at `root`, moves `branch` there, and gives the commit.
fn on(root: &Path, branch: &str, parent: &str, files: &[(&str, &str)]) -> String {
    git(root, &["checkout", "-q", "--detach", parent]);
    for (path, text) in files {
        let at = root.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "files"]);
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", branch, &sha]);
    sha
}

// A clone with `develop` and `staging` at one commit.
fn world(tag: &str) -> (TempDir, PathBuf, String) {
    let dir = TempDir::new(tag);
    let root = dir.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "start"]);
    let first = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", *DEVELOP, &first]);
    git(&root, &["update-ref", *STAGING, &first]);
    (dir, root, first)
}

fn task(id: &str, fields: &str, text: &str) -> String {
    format!("---\nid: {id}\ntitle: a\ntype: Lane\n{fields}---\n\n{text}\n")
}

fn why(root: &Path, key: &str, t: &str) -> Option<String> {
    staging_start(root, key, &[t.to_owned()])
}

#[expect(clippy::unnecessary_wraps, reason = "compared with what `why` answers")]
fn says(t: &str, named: &str) -> Option<String> {
    Some(format!(
        "{t}'s text names the crate {named}, which staging has changed and develop has not"
    ))
}

// Would catch: a task that names a crate by a path, in its description or in `touches` passed over; one held to name a crate for a header
// field's name, for a word of its questions, or for a part of a word.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_crate_is_named_by_a_word_of_what_the_task_says() {
    let ahead = ["questions", "queue"].map(str::to_owned).into();
    let of = [
        (
            "",
            "The fault is in rust/guard/shared/queue/src/a.rs.",
            true,
        ),
        ("touches: rust/guard/shared/queue\n", "x", true),
        ("description: the queue waits\n", "x", true),
        (
            "questions: Aim\n",
            "the lane, queued, queue_row, my_queue",
            false,
        ),
        (
            "",
            "x\n\n### S1 Approach (checklist part A)\n\n1. The queue.",
            false,
        ),
    ];
    for (fields, text, names) in of {
        let file = task_file::read("S1.md", &task("S1", fields, text)).unwrap();
        assert_eq!(named(&ahead, &file), names.then(|| "queue".to_owned()));
    }
}

// Would catch: a task whose text names a crate `staging` is ahead in started at `develop`, to meet that work at its hand-in; one started at
// `staging` for a crate `develop` alone changed, or for a light builder.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_task_naming_a_crate_staging_is_ahead_in_starts_at_staging_s_tip() {
    let (_dir, root, first) = world("named-crate");
    let heavy = (format!("{HOME}/S1.md"), task("S1", "", "the queue"));
    let light = task("S2", "kind: docs/tooling\n", "the queue's guide");
    let light = (format!("{HOME}/S2.md"), light);
    let files = [(&*heavy.0, &*heavy.1), (&*light.0, &*light.1)];
    let filed = on(&root, *STAGING, &first, &files);
    on(&root, *DEVELOP, &first, &[(QUEUE, "a\n")]);
    let whys = || ["S1", "S2"].map(|t| why(&root, "standalone", t));
    assert_eq!(whys(), [None, None]);
    on(&root, *STAGING, &filed, &[(QUEUE, "b\n")]);
    assert_eq!(whys(), [says("S1", "queue"), None]);
    // a bundle is light where every task of it is
    let both = ["S2".to_owned(), "S1".to_owned()];
    assert_eq!(
        staging_start(&root, "standalone", &both),
        says("S2", "queue")
    );
}

// Would catch: a feature's task read by no file, or by another's; and its feature's files listed for each task a ranking asks.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_feature_s_task_is_read_from_its_own_file() {
    let (_dir, root, first) = world("named-crate-feature");
    let home = "specs/open/features/9001-x";
    let one = task("F9001.T01", "", "the queue");
    let two = task("F9001.T02", "", "the lane");
    let files = [
        (format!("{home}/spec.md"), "x\n".to_owned()),
        (format!("{home}/tasks/F9001.T01.md"), one),
        (format!("{home}/tasks/F9001.T02.md"), two),
        (QUEUE.to_owned(), "a\n".to_owned()),
    ];
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&**p, &**t)).collect();
    on(&root, *STAGING, &first, &files);
    let _ranking = memo::Scope::begin();
    assert_eq!(why(&root, "9001", "T01"), says("T01", "queue"));
    assert_eq!(why(&root, "9001", "T02"), None);
    assert_eq!(why(&root, "9001", "T03"), None);
    let apart = "9001:T01".to_owned();
    assert_eq!(
        staging_start(&root, "main", &[apart]),
        says("9001:T01", "queue")
    );
}

// Would catch: the crates read by a `git diff` for every task a ranking asks of, or kept in the lane's runner past a move of `staging`.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn the_crates_are_read_once_a_tip() {
    let (_dir, root, first) = world("named-crate-once");
    let s1 = (format!("{HOME}/S1.md"), task("S1", "", "the queue"));
    let filed = on(&root, *STAGING, &first, &[(&s1.0, &s1.1)]);
    let diffs = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = std::rc::Rc::clone(&diffs);
    let count = std::rc::Rc::new(move |cmd: &std::process::Command, _: &str| {
        if cmd.get_args().any(|a| a == "diff") {
            seen.set(seen.get() + 1);
        }
        None
    });
    let before = karo_os::spawn::answering(Some(count));
    lasting::RUNNER.set(true);
    let ask = || why(&root, "standalone", "S1");
    assert_eq!((ask(), ask(), diffs.get()), (None, None, 1));
    on(&root, *STAGING, &filed, &[(QUEUE, "a\n")]);
    let named = says("S1", "queue");
    assert_eq!(
        (ask(), ask(), diffs.get()),
        (named.clone(), named.clone(), 2)
    );
    // a command keeps them for its one ranking
    lasting::RUNNER.set(false);
    let ranking = memo::Scope::begin();
    assert_eq!((ask(), ask(), diffs.get()), (named.clone(), named, 3));
    drop(ranking);
    karo_os::spawn::answering(before);
}

// Would catch: `src` or a workspace's own folder taken for a crate, each a word of nearly every task that names a file.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_file_s_crate_is_the_folder_over_its_source() {
    let of = [
        ("rust/gate/crates/land/src/a/b.rs", Some("land")),
        ("rust/gate/programs/lane/tests/src/a.rs", Some("lane")),
        ("rust/guard/builders/Cargo.toml", Some("builders")),
        ("rust/guard/src/a.rs", None),
        ("rust/guard/Cargo.toml", None),
        ("rust/Cargo.toml", None),
        ("rust/guard/guide/07-shared-queue.md", None),
        ("docs/land/src/a.md", None),
    ];
    assert_eq!(of.map(|(p, _)| crate_of(p)), of.map(|(_, c)| c));
}

// The base's helpers, tested.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put, scratch};

#[test]
fn the_crate_s_helpers_read_as_python_reads() {
    let _outside = karo_os::testkit::git::elsewhere();
    let dir = scratch("task-helpers");
    put(&dir, "a.txt", "one\r\ntwo\rthree\n");
    assert_eq!(
        crate::read_strict(&dir.join("a.txt")).unwrap(),
        "one\ntwo\nthree\n"
    );
    std::fs::write(dir.join("b.txt"), [0xff]).unwrap();
    assert!(crate::read_strict(&dir.join("b.txt"))
        .unwrap_err()
        .starts_with("UnicodeDecodeError"));
    assert!(crate::read_strict(&dir.join("none")).is_err());
    // outside a repository: no common directory, and the top level is `.`
    assert_eq!(crate::common_text(&dir), Ok(String::new()));
    assert_eq!(crate::toplevel_or_dot(&dir), Ok(PathBuf::from(".")));
    // ...and a directory that is gone is no repository, as git says it
    assert_eq!(
        crate::common_text(Path::new("/nonexistent-dir")),
        Ok(String::new())
    );
    assert_eq!(
        crate::git(Path::new("/nonexistent-dir"), &["status"]).0,
        Some(128)
    );
    assert_eq!(crate::utc_text(0), "1970-01-01T00:00:00Z");
    assert!(crate::now_secs() > 0);
    assert!(crate::write_file(&dir.join("no/such/dir/x"), b"x").is_err());
    assert!(crate::write_file(&dir.join("x"), b"x").is_ok());
    let r = crate::raised("tick", "out\n".to_owned(), "err\n", "why");
    assert_eq!((r.code, r.stdout.as_str()), (1, "out\n"));
    assert_eq!(
        r.stderr,
        "err\nTraceback (most recent call last):\n  karo-gate tick\nwhy\n"
    );
}

// A failed start and a signal's exit, in their words.
#[test]
fn a_start_that_failed_and_a_signal_s_exit_are_said() {
    let failed: std::io::Result<std::process::Output> = Err(std::io::Error::other("no git"));
    let said = crate::unstarted(failed, "git did not start: ").unwrap_err();
    assert_eq!(said, "git did not start: no git");
    assert_eq!(crate::exit_words(None), "by a signal");
    assert_eq!(crate::exit_words(Some(3)), "3");
}

// A feature is found in either layout, by number or name, in the tree or at a revision; twice or nowhere is said as the lookup says it.
#[test]
fn a_feature_is_found_in_either_layout() {
    let dir = crate::testkit::held_repo("feature-at");
    let root = dir.join("repo");
    put(
        &root,
        "specs/open/features/9002-n/spec.md",
        crate::testkit::SPEC,
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "moved"]);
    let moved = root.join("specs/open/features/9002-n");
    assert_eq!(crate::feature_at(&root, "9002"), Ok(moved.clone()));
    assert_eq!(
        crate::feature_at(&root, "9001"),
        Ok(root.join("specs/open/features/9001-x"))
    );
    assert_eq!(crate::place::spec_dir(&root, "9002"), Some(moved.clone()));
    assert_eq!(crate::place::spec_dir(&root, "9002-n"), Some(moved));
    assert_eq!(
        crate::feature_path_at(&root, "HEAD", "9002").as_deref(),
        Some("specs/open/features/9002-n")
    );
    assert_eq!(crate::feature_path_at(&root, "HEAD", "9003"), None);
    assert!(crate::feature_at(&root, "9003")
        .unwrap_err()
        .contains("no feature 9003"));
    put(
        &root,
        "specs/closed/features/9002-m/spec.md",
        crate::testkit::SPEC,
    );
    let twice = crate::feature_at(&root, "9002").unwrap_err();
    assert!(twice.contains("found twice"), "{twice}");
}

// Catches a repository's top level read as `.`: inside a repository it is git's answer; and a task pattern built for searching.
#[test]
fn inside_a_repository_its_top_level_is_git_s_answer() {
    let dir = scratch("task-toplevel");
    crate::testkit::held_at(&dir);
    let top = crate::toplevel_or_dot(&dir).unwrap();
    assert_eq!(top.canonicalize().unwrap(), dir.canonicalize().unwrap());
    assert!(crate::re(r"\bT\d+\b").is_match("- [ ] T05 x").unwrap());
}

mod e2e;
mod pieces;

// Catches git started to say where a linked tree lies, which its own files say, and a wrong directory read from them.
#[test]
fn a_linked_tree_s_places_are_read_with_no_git() {
    let dir = karo_os::tempdir::TempDir::new("task-linked-places");
    let root = dir.path().canonicalize().unwrap();
    let (common, tree) = (root.join("main/.git"), root.join("linked"));
    let own = common.join("worktrees/linked");
    for at in [&own, &tree] {
        std::fs::create_dir_all(at).unwrap();
    }
    for at in [&common, &own] {
        std::fs::write(at.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    }
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    let asked = || karo_os::spawn::SPAWNED.with(std::cell::Cell::get);
    let before = asked();
    let common = common.to_string_lossy().into_owned();
    assert_eq!(crate::common_text(&tree), Ok(common));
    assert_eq!(crate::toplevel_or_dot(&tree), Ok(tree.clone()));
    assert_eq!(crate::place::repo_root(&tree), tree);
    assert_eq!(asked(), before);
}

// Would catch the fixture the crates above stand on made with no commit or no `origin/main`.
// SLOW: it makes the repository with git, the fixture it tests
#[test]
fn the_repository_fixture_holds_its_commit_and_its_origin() {
    let dir = crate::testkit::repo("fixture");
    let root = crate::testkit::root_of(&dir);
    assert!(root.join("scripts/a.py").is_file());
    assert!(root.join(".git/refs/remotes/origin/main").is_file());
    assert!(dir.join("origin.git/refs/heads/main").is_file());
}

// Would catch a bundle's first task logged before the others, so another is read as in force, and a log that cannot be written passed
// over.
#[test]
fn a_bundle_s_first_task_is_logged_last_and_a_failed_log_is_said() {
    let dir = karo_os::tempdir::TempDir::new("task-starts");
    crate::log_starts(&dir, "9001-x", &["T1", "T2"], "now", &dir).unwrap();
    let log = std::fs::read_to_string(dir.join(karo_records::features::marks::STARTS)).unwrap();
    assert!(log.find("T2").unwrap() < log.find("T1").unwrap(), "{log}");
    let why = crate::log_starts(&dir.join("none"), "9001-x", &["T1"], "now", &dir).unwrap_err();
    assert!(why.contains("none"), "{why}");
}

// What a builder filed in a tree released with nothing handed in: filed onto `staging` and taken out of the tree, the rest of its work left;
// or, where the door refuses, left there and said on the lane's log. Stands on real `git`: the filing is built through a scratch index.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::Tree;

use crate::builder_tree::back::{stepped, turned_back, waiting};
use crate::builder_tree::stopped_merge::{mark, Owed};
use crate::builder_tree::tests::develop::at_develop;
use crate::builder_tree::{finds, pool, run, Env, Pool};
use crate::world::{common_of, layout_world, pool_of, words};

const STAGING: &str = "refs/heads/staging";
const FOUND: &str = "specs/open/standalone-tasks/S9.md";
const OWN: &str = "specs/open/features/9001-x/tasks/F9001.T01.md";
const OF_A_FEATURE: &str = "specs/open/features/9001-x/tasks/F9001.T7.md";

// A clone with `staging`, its tree b1 held for 9001 T01 with a file of half-built work, and the land doors a script that exits `code`,
// having moved `staging` where that is 0.
fn held(tag: &str, code: i32) -> (TempDir, PathBuf, PathBuf, Env) {
    let (dir, root) = layout_world(tag);
    let script = dir.join("land-doors");
    let door = format!("#!/bin/sh\n[ {code} = 0 ] || {{ echo 'no room' >&2; exit {code}; }}\n[ \"$2\" = --file-beside ] && git update-ref {STAGING} \"$3\"\n");
    karo_gate_core::write_executable(&script, &door);
    let mut e = at_develop(&dir);
    e.staged = true;
    e.land = vec![script.to_string_lossy().into_owned(), "land".to_owned()];
    put(&root, "specs/closed/standalone-tasks/S8.md", "closed\n");
    // the held task's own file is new in the tree
    git(&root, &["rm", "-q", "--ignore-unmatch", "--", OWN]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the tasks there are"]);
    for branch in ["refs/heads/develop", STAGING] {
        git(&root, &["update-ref", branch, "HEAD"]);
    }
    let taken = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    let b1 = dir.join("repo/.worktrees/b1");
    put(&b1, "half.rs", "half built\n");
    (dir, root, b1, e)
}

fn staged(root: &Path, path: &str) -> String {
    git(root, &["ls-tree", "--name-only", STAGING, "--", path])
}

// Would catch: a stopped builder's finds left in its tree, where the next handout pins them away unread (S2627), or filed with the
// half-built work beside them; the held task's own file, or one `staging` has closed since, filed as a find.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_release_files_the_finds_of_a_builder_that_handed_nothing_in_and_leaves_the_rest() {
    let (_dir, root, b1, e) = held("pool-finds", 0);
    put(&b1, FOUND, "a find\n");
    put(&b1, OF_A_FEATURE, "a second\n");
    git(&b1, &["add", OF_A_FEATURE]);
    let closed = "specs/open/standalone-tasks/S8.md";
    let no_task = "specs/open/standalone-tasks/notes.md";
    for path in [OWN, closed, no_task] {
        put(&b1, path, "no find\n");
    }
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert!(freed.stdout.contains("filed onto staging"));
    for path in [FOUND, OF_A_FEATURE] {
        assert!(freed.stdout.contains(path), "{}", freed.stdout);
        assert_eq!(staged(&root, path), path);
        assert!(!b1.join(path).exists());
    }
    for path in [OWN, closed, no_task, "half.rs"] {
        assert_eq!(staged(&root, path), "");
        assert!(b1.join(path).exists(), "{path}");
    }
    let said = git(&root, &["log", "-1", "--format=%s", STAGING]);
    assert!(said.contains("S9") && said.contains("T7"), "{said}");
    assert!(said.contains("9001 T01"), "{said}");
    assert!(!git(&b1, &["status", "--porcelain"]).contains("T7"));
}

// Would catch: a find that the door refused told as filed or taken out of the tree, or its loss told to no one; and a tree that holds no
// find sent through the door.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_find_the_door_refuses_stays_in_the_tree_and_is_said_to_the_session() {
    let (_dir, root, b1, e) = held("pool-finds-refused", 1);
    put(&b1, FOUND, "a find\n");
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert!(freed.stderr.contains("is NOT on staging (no room)"));
    assert!(b1.join(FOUND).exists());
    let log = karo_lane::lane_log::write::path(&common_of(&root));
    let lines = || karo_lane::lane_log::lines_with(&log, &["\"finds\""]);
    assert_eq!(lines().len(), 1);
    assert_eq!(lines()[0]["event"], "owed");
    assert_eq!(lines()[0]["info"], false);
    std::fs::remove_file(b1.join(FOUND)).unwrap();
    run(&words(&["take", "T02", "9001"]), &root, &e);
    let none = run(&words(&["release", "T02", "9001"]), &root, &e);
    assert!(!none.stderr.contains("NOT on staging"), "{}", none.stderr);
    assert_eq!(lines().len(), 1);
}

// Would catch: the finds of a hand-in that waits, or of a light tree's work given to a Rust builder, cleaned out of the tree ahead of its
// release and kept at a ref alone with the work (S1725); and a tree whose one change was a find kept as work.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn the_finds_of_a_tree_cleaned_before_its_release_are_filed_first() {
    type End = fn(&Pool, &Tree, &str, &Env);
    let ends: [(&str, End); 3] = [
        ("waits", |p, t, since, e| {
            let (_, freed) = waiting(p, t, since, e).unwrap();
            assert!(freed.stdout.contains(FOUND), "{}", freed.stdout);
        }),
        ("light", |p, t, _, e| stepped(p, t, e).unwrap()),
        ("light", |p, t, since, e| {
            let said = turned_back(p, t, since, &["half.rs".to_owned()], e).unwrap();
            assert!(said.stderr.contains(FOUND), "{}", said.stderr);
        }),
    ];
    for (n, (label, end)) in ends.into_iter().enumerate() {
        let (_dir, root, b1, e) = held(&format!("pool-finds-{n}"), 0);
        put(&b1, FOUND, "a find\n");
        let since = git(&b1, &["rev-parse", "HEAD"]);
        let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
        end(&pool(&root).unwrap(), &t, &since, &e);
        assert_eq!(staged(&root, FOUND), FOUND, "{n}");
        let kept = format!("refs/karo/keep/9001-T01-{label}");
        let work = git(&root, &["ls-tree", "-r", "--name-only", &kept]);
        assert!(work.contains("half.rs"), "{n}: {work}");
        assert!(!work.contains(FOUND), "{n}: {work}");
    }
    let (_dir, root, b1, e) = held("pool-finds-alone", 0);
    std::fs::remove_file(b1.join("half.rs")).unwrap();
    put(&b1, FOUND, "a find\n");
    let since = git(&b1, &["rev-parse", "HEAD"]);
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    let (kept, _) = waiting(&pool(&root).unwrap(), &t, &since, &e).unwrap();
    assert_eq!(kept, "");
    assert_eq!(staged(&root, FOUND), FOUND);
}

// Would catch: the task files that a stopped merge adds to a tree filed as its builder's finds.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn what_a_stopped_merge_adds_is_no_find() {
    let (_dir, root, b1, e) = held("pool-finds-merge", 0);
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    put(&b1, FOUND, "of the other branch\n");
    git(&b1, &["add", FOUND]);
    let owed = Owed {
        repair: "r1".to_owned(),
        batch: "lane-1".to_owned(),
        commit: "abc123".to_owned(),
    };
    mark(&b1, &owed).unwrap();
    let (out, err) = finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
    assert!(b1.join(FOUND).exists());
}

// Would catch: a filed find leaving the tree read as holding work, git's cache of the untracked files still listing the folder that the
// find alone stood in, so that an empty commit was kept as work. The folders are dated back, so that the cache takes them at once.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_filed_find_leaves_no_folder_that_git_still_lists() {
    let (_dir, root, b1, e) = held("pool-finds-cached", 0);
    std::fs::remove_file(b1.join("half.rs")).unwrap();
    git(&b1, &["config", "core.untrackedCache", "true"]);
    git(&b1, &["status", "--porcelain"]);
    put(&b1, FOUND, "a find\n");
    let then = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    for dir in Path::new(FOUND).ancestors().skip(1) {
        std::fs::File::open(b1.join(dir))
            .unwrap()
            .set_modified(then)
            .unwrap();
    }
    assert!(!git(&b1, &["status", "--porcelain"]).is_empty());
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!(staged(&root, FOUND), FOUND);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
}

// When the estimate a stopped builder asked the session for is made.

use std::path::PathBuf;

use serde_json::json;

use super::super::held;
use super::*;
use crate::builder_queue::policy::awaits;

// A pool whose tree `b8` is held by the standalone task `id`: its scratch directory, its tree and the file of the lines there.
fn pool(tag: &str, id: &str) -> (karo_os::tempdir::TempDir, PathBuf, PathBuf) {
    let dir = karo_os::tempdir::TempDir::new(tag);
    let tree = dir.path().join("b8");
    let file = tree.join(TSV);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let trees = json!({"trees": [{"tree": tree, "feature": "standalone", "tasks": [id], "since": "2026-12-21T00:00:00Z"}]});
    let registry = dir.path().join(karo_text::builder_pool::FILE);
    std::fs::write(registry, trees.to_string()).unwrap();
    (dir, tree, file)
}

// The move of S3793's ask for `suites` in `tree`, its report written at `since`.
fn ask(tree: &Path, suites: &str, since: f64) -> Value {
    json!({"utc": "2027-01-02T06:04:08Z", "task": "standalone S3793", "why": "no lines", "built": true, ESTIMATE: suites, TREE: tree, SINCE: since})
}

// Would catch S3793's three builders of 2027-01-02, each started with the lines still missing, and a suite that had lines already taken as
// estimated again.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn an_estimate_is_made_once_each_suite_has_a_line_written_since_the_ask() {
    let (dir, tree, file) = pool("s3801-made", "S3793");
    let is = |suites: &str, since: f64| made(dir.path(), &ask(&tree, suites, since));
    assert!(!is("tool-counts", 0.0) && !is(NEW, 0.0));
    std::fs::write(&file, "# head\ntool-counts-b\t1\nplaced-cargo\t5\tgit 1\n").unwrap();
    let later = 4_000_000_000.0;
    assert!(is("placed-cargo", 0.0) && !is("placed-cargo", later));
    assert!(!is("tool-counts placed-cargo", 0.0));
    assert!(is(NEW, 0.0) && !is(NEW, later));
    std::fs::write(&file, "tool-counts\t1\nplaced-cargo\t6\n").unwrap();
    assert!(is("tool-counts placed-cargo", 0.0));
    assert!(made(dir.path(), &json!({"task": "standalone S3793"})));
}

// Would catch a task given back with its tree and held off for good, for lines nobody will write there.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_tree_no_longer_the_task_s_waits_for_no_estimate() {
    let (dir, tree, _file) = pool("s3801-left", "S9");
    assert!(made(dir.path(), &ask(&tree, "tool-counts", 0.0)));
}

// The hold says the command and the tree, and with a landing beside it is still read as waiting for that landing.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn the_hold_says_the_command_and_stands_till_it_is_made_and_the_landing_come() {
    let m = ask(Path::new("/p/b8"), "tool-counts", 0.0);
    let (e, lapses) = held(&m, 0.0, &|_| false, &|_| false).unwrap();
    assert_eq!((e.named, lapses), (true, None));
    assert_eq!(e.why, "its run-list builder stopped with it built (no lines): held off till `make expected-suites SUITE=\"tool-counts\"` has written its lines in /p/b8");
    assert!(held(&m, 0.0, &|_| false, &|_| true).is_none());
    let mut both = m;
    both["after"] = json!("standalone S128");
    let (e, _) = held(&both, 0.0, &|_| false, &|_| true).unwrap();
    assert_eq!(
        awaits::held_until("standalone", &e.why),
        ["standalone S128"]
    );
    assert!(held(&both, 0.0, &|_| true, &|_| false).is_some());
}

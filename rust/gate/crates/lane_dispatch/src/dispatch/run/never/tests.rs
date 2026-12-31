// Would catch a task that waits on nothing left unsaid, the same set said at each sweep, or one come again after its mend left unsaid.

use std::path::Path;

use karo_gate_core::ci::fixtures::put;
use karo_lane::lane_wake::take_unread_split;

use super::{first, said};
use crate::dispatch::stand::{git, repo};

const NOW: &str = "2026-12-31T15:05:00Z";
const FILE: &str = "specs/open/standalone-tasks/S1.md";

fn waiting(t: &Path, on: &str) {
    put(
        t,
        FILE,
        &format!("---\nid: S1\ntitle: t\nwaits-on: {on}\n---\n"),
    );
    git(t, &["add", "-A"]);
    git(t, &["commit", "-qm", "s"]);
    git(t, &["branch", "-f", "staging"]);
}

// Asserts nothing of a process: the fault of S3306.
#[test]
fn never_said_once_for_each_set() {
    let (t, common) = repo("s3306-never");
    assert!(said(&common, NOW).is_empty());
    assert_eq!(first(t.path()), "");
    waiting(t.path(), "S9");
    assert_eq!(said(&common, NOW).len(), 2);
    let woke: Vec<String> = take_unread_split(&common)
        .into_iter()
        .filter(|(_, info)| !info)
        .map(|(l, _)| l)
        .collect();
    let held = woke[0].starts_with("lane: S1 waits on S9, which no task file");
    assert!(held, "{woke:?}");
    assert!(first(t.path()).ends_with(" - and "));
    assert!(said(&common, NOW).is_empty());
    waiting(t.path(), "");
    assert_eq!(said(&common, NOW).len(), 1);
    waiting(t.path(), "S9");
    assert_eq!(said(&common, NOW).len(), 2);
}

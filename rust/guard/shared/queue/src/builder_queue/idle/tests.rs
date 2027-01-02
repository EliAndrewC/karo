// The trees held for work outside the designated set, as the idle count passes over them.

use std::path::Path;

use karo_os::tempdir::TempDir;

// Catches a tree left outside the designated set counted where it is a repair's own, or not counted at all.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
// SLOW: it reads a repository in memory
#[test]
fn a_tree_left_outside_the_set_is_counted_once() {
    let dir = TempDir::new("idle-outside");
    let clone = dir.join("c");
    let common = clone.join(".git");
    std::fs::create_dir_all(&clone).unwrap();
    crate::testkit::git(&clone, &["init", "-q"]);
    let read = karo_lane::lane_wake::Reading::new(common.clone());
    let at = clone.join(".worktrees/b0");
    let held = karo_text::builder_pool::Tree {
        tree: at.clone(),
        feature: "480".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: "2026-12-27T01:00:00Z".to_owned(),
    };
    let trees = [held.clone()];
    // nothing designated: none is left
    assert_eq!(super::outside_in(&read, &trees, &[]), 0);
    karo_text::builder_pool::write(&common, &trees).unwrap();
    let line = format!(
        "{{\"utc\": \"2026-12-27T01:00:01Z\", \"event\": \"brief\", \"tree\": \"{}\"}}\n",
        Path::new(&at).display()
    );
    std::fs::write(common.join("builder-pool.log"), line).unwrap();
    let d = karo_lane::pool_hold::designated::Designated {
        names: vec!["470".to_owned()],
        utc: "2026-12-27T15:00:00Z".to_owned(),
        changed: "2026-12-27T15:00:00Z".to_owned(),
        ..Default::default()
    };
    karo_lane::pool_hold::designated::change(&common, |was| *was = Some(d)).unwrap();
    assert_eq!(super::outside_in(&read, &trees, &[]), 1);
    assert_eq!(super::outside_in(&read, &trees, &[&held]), 0);

    use crate::handout::idle::{outside, stopped};
    let proc = dir.join("proc");
    let now = std::time::SystemTime::now();
    assert!(stopped::left(&common, &proc, now, &at));
    assert!(outside::designated_over(&common).is_some());
    let tasks = held.tasks.clone();
    assert!(outside::left_aside(&common, ("480", &tasks), false));
    assert!(!outside::left_aside(&common, ("480", &tasks), true));
    assert!(!outside::of_repair(&common, &at));
    let mut out = stopped::standing(&common, &proc, now);
    assert_eq!(out.len(), 1);
    outside::kept_in(&common, &mut out);
    assert!(out.is_empty());
}

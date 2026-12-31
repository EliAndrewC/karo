use super::super::ranked;
use super::super::tests::{names, sweep_world, tree};
use super::*;

fn setting(clone: &Path, tree: &str) {
    let entry = serde_json::json!({ TREE: { "state": tree } });
    karo_os::testkit::knobs::write(clone, &entry.to_string());
    let row = serde_json::json!({ TREE: { "takes": "trees", "default": "none" } });
    let list = clone.join(karo_lane_facts::knobs::list::LIST);
    std::fs::write(list, row.to_string()).unwrap();
}

// Would catch: a coverage task sent past its tree, or another task given it while a tree beside it stands.
// Asserts BUILDER_TREES_FROM_POOL.coverage_kept_in_one.
#[test]
fn coverage_work_asks_its_tree_alone_and_other_work_asks_it_last() {
    let trees = ["/b1", "/b2", "/b3"].map(|t| tree(t, "", &[]));
    let b2 = Some(Path::new("/b2"));
    assert_eq!(order(&trees, b2, true), [1]);
    assert_eq!(order(&trees, b2, false), [0, 2, 1]);
    // no tree named: the registry's order for both
    assert_eq!(order(&trees, None, true), [0, 1, 2]);
    assert_eq!(order(&trees, None, false), [0, 1, 2]);
}

// Would catch: a second coverage task offered while the first holds the tree, which the handout then refuses at each pass; a task that is
// no coverage work held back with it; or a tree that is gone holding every coverage task for good.
// Asserts BUILDER_TREES_FROM_POOL.coverage_kept_in_one.
#[test]
fn coverage_work_waits_while_its_tree_is_held() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let b2 = clone.join("b2");
    std::fs::create_dir_all(&b2).unwrap();
    let dir = clone.join("specs/open/features/462-efficiency-backlog");
    karo_os::testkit::tasks::put(
        &dir,
        "- [ ] T1 [bugfix] [coverage] lines\n- [ ] T2 [bugfix] [coverage] more lines\n- [ ] T3 [bugfix] a fault\n",
    );
    let take = |tasks: &[&str]| {
        let held = tree(&b2.to_string_lossy(), "462", tasks);
        karo_text::builder_pool::write(&common, &[held]).unwrap();
    };
    let offered = || names(&ranked(&clone, "").work);
    let has = |n: &str| offered().contains(&n.to_owned());
    setting(&clone, "b2");
    take(&[]);
    assert!(has("462 T1") && has("462 T2") && has("462 T3"));
    take(&["T1"]);
    assert!(!has("462 T2") && has("462 T3"));
    let r = ranked(&clone, "");
    let why = &r.passed.iter().find(|p| p.name == "462 T2").unwrap().why;
    assert!(why.starts_with("overlaps 462 T1's held tree at "), "{why}");
    // the tree named is not the one held, or stands no more: nothing waits
    setting(&clone, "b7");
    assert!(has("462 T2"));
    setting(&clone, "b2");
    std::fs::remove_dir_all(&b2).unwrap();
    assert_eq!(kept(&common, &karo_text::builder_pool::read(&common)), None);
}

use karo_os::tempdir::TempDir;
use serde_json::Value;

use super::*;

// Catches a bundle of another task or feature taken for this one, or one of this task's missed, the plan delta's among them.
#[test]
fn a_bundle_is_the_tasks_by_its_feature_task_and_hash() {
    let yes = [
        ("plan-532-factory-own-project-T38-aa471ecd", "532", "T38"),
        (
            "plan-standalone-tasks-S2801-a00c02e1",
            "standalone",
            "S2801",
        ),
        ("plan-532-x-blocks-T33-T38-0123abcd", "532", "T33"),
    ];
    for (name, feature, task) in yes {
        assert!(of_task(name, feature, task), "{name}");
    }
    for name in [
        "plan-532-x-T381-aa471ecd",
        "plan-531-x-T38-aa471ecd",
        "plan-532-x-T38-notahash",
        "plan-532-x-T38",
        "plan-532-nodash",
        "plan-532-x-blocks-plan-be5835fa",
    ] {
        assert!(!of_task(name, "532", "T38"), "{name}");
    }
}

// Catches a handed-in task's refused plan review left owed: no row whose type and bundle are the refused dispatch's.
#[test]
fn each_bundle_of_a_handed_in_task_is_recorded_dropped() {
    let t = TempDir::new("closed-reviews");
    let (bundles, common) = (t.path().join("check"), t.path().join("git"));
    let own = bundles.join("plan-standalone-tasks-S2801-a00c02e1");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::create_dir_all(bundles.join("plan-standalone-tasks-S9-a00c02e1")).unwrap();
    std::fs::create_dir_all(&common).unwrap();
    std::fs::write(common.join(DROPPED), "{\"kept\":1}\n").unwrap();
    let tasks = ["S2801".to_owned()];
    record(&bundles, &common, "standalone", &tasks);
    let text = std::fs::read_to_string(common.join(DROPPED)).unwrap();
    let rows: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 1 + AGENTS.len());
    assert_eq!(rows[0]["kept"], 1);
    let manifest = own.join("MANIFEST.md").display().to_string();
    assert!(rows[1..].iter().all(|r| r["bundle"] == manifest.as_str()));
    assert_eq!(rows[1]["type"], "plan-review");
    // neither a bundle root that is not there nor a task with no bundle writes anything
    record(&t.path().join("none"), &common, "standalone", &tasks);
    record(&bundles, &common, "standalone", &["S1".to_owned()]);
    assert_eq!(std::fs::read_to_string(common.join(DROPPED)).unwrap(), text);
}

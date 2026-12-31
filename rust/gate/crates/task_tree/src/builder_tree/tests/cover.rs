// The tree whose coverage build is kept: coverage work is handed it alone, one task at a time, and any other task takes it last.

use karo_gate_core::ci::fixtures::task_files;

use super::{env, layout_world, words};
use crate::builder_tree::{pool, run};

const TASKS: &str = "# Tasks\n\n- [ ] T01 code\n- [ ] T02 more code\n- [ ] T03 [coverage] lines\n- [ ] T04 [coverage] more lines\n- [ ] T05 the rest\n";

// Would catch: a coverage task that builds from nothing in a tree of its own, two of them at once, or a kept build given up to other
// work while a tree beside it is free.
// Asserts BUILDER_TREES_FROM_POOL.coverage_kept_in_one.
#[test]
fn coverage_tasks_go_one_after_another_to_one_tree_which_others_take_last() {
    let (dir, root) = layout_world("pool-cover");
    let mut e = env(&dir);
    (e.cap, e.builders) = (3, 3);
    let clone = pool(&root).unwrap().clone;
    task_files(&clone.join("specs/open/features/9001-x"), TASKS);
    karo_os::testkit::knobs::write(&clone, r#"{"coverage-tree": {"state": "b1"}}"#);
    let row = serde_json::json!({ "coverage-tree": { "takes": "trees", "default": "none" } });
    let list = clone.join(karo_lane_facts::knobs::list::LIST);
    std::fs::write(list, row.to_string()).unwrap();
    let take = |t: &str| run(&words(&["take", t, "9001"]), &root, &e);
    let free = |t: &str| run(&words(&["release", t, "9001"]), &root, &e);
    let handed = |t: &str, name: &str| {
        let r = take(t);
        assert_eq!(r.code, 0, "{}", r.stderr);
        assert!(r.stdout.ends_with(&format!("/{name}\n")), "{}", r.stdout);
    };
    handed("T01", "b1");
    handed("T02", "b2");
    // held by other work: the coverage task waits, though a tree more could be made
    let r = take("T03");
    assert_eq!(r.code, 2);
    let says = "/b1 alone, whose coverage build is kept";
    assert!(r.stderr.contains(says), "{}", r.stderr);
    free("T01");
    free("T02");
    // both free: other work goes past b1, coverage work to it, and a second coverage task waits for the first
    handed("T01", "b2");
    handed("T03", "b1");
    assert_eq!(take("T04").code, 2);
    free("T03");
    handed("T04", "b1");
    free("T04");
    // no other tree free: other work takes it
    handed("T05", "b1");
}

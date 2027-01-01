// A feature whose every task left comes much later is said once, until what it has left changes.

use karo_gate_core::ci::fixtures::put;
use karo_os::tempdir::TempDir;

use super::*;

fn task(root: &Path, id: &str, fields: &str, folder: &str) {
    let text = format!(
        "---\nid: F9.{id}\ntitle: the work\ntype: Lane\nkind: local/tooling\n{fields}---\n\nIt.\n"
    );
    let path = format!("specs/open/features/9-x/tasks/{folder}F9.{id}.md");
    put(root, &path, &text);
}

// Catches a feature that hangs open with nobody told, and one said again at each step of the watch.
// Asserts FEATURE_TASK_CAP.moved_only_at_close.
#[test]
fn a_feature_with_nothing_left_to_work_is_said_once_for_what_it_has_left() {
    let root = TempDir::new("nothing-left");
    let common = root.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    put(&root, "specs/open/features/9-x/spec.md", "# X\n");
    let late = "description: counted once. (waits: 2999-01-01T00:00Z)\n";
    task(&root, "T01", "verify: done 2026-12-31\n", "closed/");
    task(&root, "T02", late, "");
    let first = found(&common, &[]);
    assert_eq!(first.len(), 1, "{first:?}");
    let held = first[0]
        .line
        .starts_with("watchdog: 9-x has nothing left to work now: T02, it waits until 2999");
    assert!(held, "{first:?}");
    let wake =
        |f: &Finding| json!({"event": "wake", "found": [{"kind": f.kind, "evidence": f.evidence}]});
    let log = [wake(&first[0])];
    assert_eq!(found(&common, &log), []);
    task(&root, "T03", late, "");
    assert_eq!(found(&common, &log)[0].evidence["key"], "9-x: T02 T03");
    task(&root, "T04", "", "");
    assert_eq!(found(&common, &[]), []);
}

// The kind tag's readers of the tasks files; the tag's forms and each kind's follow limits are tested where they live,
// `karo_os::change_kind`.

// Every part of a feature's tasks files read by its id's key, a task on two lines read by the tagged one.
#[test]
fn a_feature_s_lines_are_read_from_every_tasks_file_the_tagged_one_kept() {
    use crate::ci::fixtures::{put, scratch};
    let dir = scratch("change-kind-lines");
    let root = dir.path();
    crate::ci::fixtures::task_files(
        &root.join("specs/open/features/477-x"),
        "# x\n- [ ] T05 [kind: speed/map] open\n  - [ ] T9 nested\n",
    );
    put(
        root,
        "specs/open/features/477-x/tasks-done.md",
        "Prose of the list.\n- [x] T6 done\n",
    );
    put(
        root,
        "specs/open/features/477-x/archive/tasks-done/001-T1-T2.md",
        "- [x] T1 untagged\n- [x] T2 [kind: docs/tooling] twice\n- [x] X3 no id\n",
    );
    put(
        root,
        "specs/open/features/477-x/archive/tasks-done/002-T1-T2.md",
        "- [x] T1 [kind: local/map] again\n- [x] T2 untagged\n",
    );
    crate::ci::fixtures::task_files(
        &root.join("specs/open/features/4770-y"),
        "- [ ] T8 another feature\n",
    );
    let read = super::lines(root, "477");
    let keys: Vec<&str> = read.keys().map(String::as_str).collect();
    assert_eq!(keys, ["T1", "T2", "T5", "T6"]);
    assert_eq!(read["T1"], "- [x] T1 [kind: local/map] again");
    assert_eq!(read["T2"], "- [x] T2 [kind: docs/tooling] twice");
    assert_eq!(
        read["T5"],
        "- [ ] T05 [kind: speed/map] [touches: none] open"
    );
    assert!(super::lines(root, "999").is_empty());
}

use super::files;

// Would catch: a ruling's file read as the task's, a feature's task as a standalone one, and an open copy before the closed file it is left
// behind by, whichever is listed first.
#[test]
fn a_standalone_task_is_named_by_its_own_file() {
    let at = files(
        "closed/standalone-tasks/S1.md a\nclosed/standalone-tasks/S3.md e\nclosed/standalone-tasks/rulings/S2.md b\nclosed/features/1-x/tasks/F1.T1.md f\nopen/standalone-tasks/S1.md c\nopen/standalone-tasks/S2.md d\n",
    );
    let mut at: Vec<(&str, &str)> = at.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    at.sort_unstable();
    assert_eq!(at, [("S1", "a"), ("S2", "d"), ("S3", "e")]);
}

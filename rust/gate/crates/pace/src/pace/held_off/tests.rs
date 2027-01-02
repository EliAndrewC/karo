// The GM's word asked of a feature's task.

use karo_os::tempdir::TempDir;

use super::*;

// Would catch a feature's task, whose file stands under its feature, read at no path.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_feature_s_task_is_found_under_its_feature() {
    let dir = TempDir::new("pace-held-f");
    let git = |words: &[&str]| {
        let said = karo_os::testkit::git::run(&dir.path().to_string_lossy(), words);
        assert!(said.ok(), "{}", said.err);
    };
    git(&["init", "-q", "-b", "staging"]);
    let file = dir.join("specs/open/features/9-x/tasks/F9.T1.md");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, "title: wait for the GM's word\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "one"]);
    let mut holds = [Hold {
        task: "F9.T1".to_owned(),
        from: 4_000_000_000.0,
        until: 4_000_000_000.0,
        on: Vec::new(),
        reads: false,
        why: Some("until the GM says".to_owned()),
        gm: false,
        written: false,
    }];
    gm_waits(dir.path(), &mut holds);
    assert_eq!(holds[0].task, "F9.T1");
}

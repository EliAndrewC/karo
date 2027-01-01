// The checklist headings of a feature's plan.

// An open task's heading is read from its own file, with a `plan.md` and with none; one written into `plan.md` is not. An unreadable
// `plan.md` is an error.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn an_open_task_s_heading_is_read_from_its_own_file_with_a_plan_or_none() {
    karo_os::log::quiet();
    let home = karo_os::tempdir::TempDir::new("queue-marked");
    let d = home.join("specs/open/features/385-x");
    karo_os::testkit::tasks::put(&d, "- [ ] T02 one\n- [ ] T03 two\n");
    assert_eq!(super::headings(&d).unwrap(), "");
    let own = karo_os::testkit::tasks::path(&d, "T02", true);
    let text = std::fs::read_to_string(&own).unwrap();
    std::fs::write(&own, text + "\n### T02 Performance checklist (prompts)\n").unwrap();
    let marked = "### T02 Performance checklist (prompts)\n";
    assert_eq!(super::headings(&d).unwrap(), marked);
    let plan = d.join("plan.md");
    std::fs::write(&plan, "# P\n\n### T03 Performance checklist (prompts)\n").unwrap();
    assert_eq!(super::headings(&d).unwrap(), marked);
    std::fs::write(&plan, [0xff_u8]).unwrap();
    assert!(super::headings(&d).is_err());
}

// Would catch: the standalone tasks' headings read from the clone's own files where there is a `staging`, or from a closed task's.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn a_standalone_task_s_heading_is_read_at_staging() {
    let clone = karo_os::testkit::clone_at("queue-marked-staging");
    let d = clone.join("specs/open/standalone-tasks");
    let closed = clone.join("specs/closed/standalone-tasks");
    for dir in [&d, &closed] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let text = |id: &str| {
        format!("---\nid: {id}\ntitle: a task\ntype: Lane\ntouches: none\n---\n\n### {id} Performance checklist (prompts)\n")
    };
    std::fs::write(d.join("S1.md"), text("S1")).unwrap();
    std::fs::write(closed.join("S2.md"), text("S2")).unwrap();
    let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
    git(&["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&[&who[..], &["commit", "-q", "-m", "tasks"]].concat());
    let marked = "### S1 Performance checklist (prompts)\n";
    assert_eq!(super::headings(&d).unwrap(), marked);
    git(&["update-ref", *karo_text::names::STAGING, "HEAD"]);
    std::fs::remove_file(d.join("S1.md")).unwrap();
    assert_eq!(super::headings(&d).unwrap(), marked);
}

// Would catch a plan's heading read from the tree where there is a `staging`, and a feature that it lacks taken for a fault.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_feature_s_heading_is_read_at_staging_and_one_it_lacks_has_none() {
    let clone = karo_os::testkit::clone_at("queue-marked-feature");
    let d = clone.join("specs/open/features/385-x");
    karo_os::testkit::tasks::put(&d, "- [ ] T02 one\n");
    let own = karo_os::testkit::tasks::path(&d, "T02", true);
    let text = std::fs::read_to_string(&own).unwrap();
    std::fs::write(&own, text + "\n### T02 Performance checklist (prompts)\n").unwrap();
    let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
    git(&["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&[&who[..], &["commit", "-q", "-m", "tasks"]].concat());
    git(&["update-ref", *karo_text::names::STAGING, "HEAD"]);
    std::fs::remove_dir_all(&d).unwrap();
    let marked = "### T02 Performance checklist (prompts)\n";
    assert_eq!(super::headings(&d).unwrap(), marked);
    let lacking = clone.join("specs/open/features/386-y");
    assert_eq!(super::headings(&lacking).unwrap(), "");
}

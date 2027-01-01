// What an attempt's row says it ran at, and what such a run held.

use karo_gate_core::ci::fixtures::{commit, git};
use serde_json::json;

use super::*;
use crate::snapshot::again::ran_at;

// Would catch `develop`'s run told as the snapshot's, or a row that is no run's told as one.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn each_attempt_s_row_names_the_commit_it_ran_at() {
    let log = [
        json!({"event": "snapshot", "snapshot": "s"}),
        json!({"event": "run", "snapshot": "t", "attempt": "/a/check-1-mend.log"}),
        json!({"event": "asked-develop", "snapshot": "s", "develop": "d", "attempt": "/a/check-1-asked.log"}),
        json!({"event": "asked-again", "snapshot": "s", "attempt": "/a/check-1-again.log"}),
        json!({"event": "failed", "snapshot": "s", "attempt": "/a/check-1-other.log"}),
    ];
    let log = log.map(|mut r| {
        r["id"] = json!("check-1");
        r
    });
    for (file, commit) in [
        ("check-1", Some("s")),
        ("check-1-mend", Some("t")),
        ("check-1-asked", Some("d")),
        ("check-1-again", Some("s")),
        ("check-1-other", None),
        ("check-1-p9", None),
    ] {
        let ran = at(
            &log.iter().collect::<Vec<_>>(),
            "check-1",
            Path::new(&format!("/a/{file}.log")),
        );
        assert_eq!(ran.as_deref(), commit, "{file}");
    }
}

// Would catch a case told as run at a commit that no row names.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_case_tells_the_commit_it_ran_at_or_that_the_log_names_none() {
    assert_eq!(ran_at(Some("0123456789abcdef")), "at 0123456789");
    assert_eq!(ran_at(None), "at a commit the lane's log does not name");
}

// Would catch a failure passed over as mended since where git could not say whether its run held the mend.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_mend_answers_a_run_only_where_git_says_the_run_lacks_it() {
    let dir = karo_os::tempdir::TempDir::new("ran-mended");
    let root = dir.path().to_path_buf();
    let _dir = karo_gate_task_tree::told::empty(dir, &root);
    let at = |file: &str, text: &str| {
        commit(&root, file, text);
        git(&root, &["rev-parse", "HEAD"])
    };
    let before = at("a.txt", "a\n");
    let task = "---\nagain: rust/c t::held\n---\n";
    let mend = at("specs/closed/standalone-tasks/S9.md", task);
    git(&root, &["update-ref", *STAGING, &mend]);
    let batch = Batch {
        id: "check-1",
        s: &mend,
        d: &before,
    };
    let test = ("rust/c".to_owned(), "t::held".to_owned());
    let answered = |sha: &str| mended(&root, &batch, &test, sha);
    assert_eq!(answered(&before), Some(("S9".to_owned(), mend.clone())));
    assert_eq!(answered(&mend), None);
    assert_eq!(answered(&"f".repeat(40)), None);
}

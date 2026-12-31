// A filing kept on a quick already red says so last.

use karo_gate_core::ci::fixtures::task_files;

use super::env_of;
use super::{quick_repo, words};

fn cli(root: &std::path::Path, title: &str) -> crate::Reply {
    super::super::cli_with(&words(&["9001"]), root, title, &env_of(&[]))
}

#[test]
fn a_filing_kept_on_a_quick_already_red_says_so_last() {
    let (_dir, root) = quick_repo("in-flight-already");
    task_files(
        &root.join("specs/open/features/9001-x"),
        format!("{}- [ ] GM review (FR-401)\n", crate::tests::TASKS),
    );
    let kept = cli(&root, "a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let last = kept.stderr.lines().last().unwrap_or_default();
    assert!(last.contains("FILED and kept"), "{}", kept.stderr);
}

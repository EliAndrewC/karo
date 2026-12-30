// Promotion's old wait for an ejected change's repair, which nothing writes since 533 T06, is said by neither the status line nor `make lane`.

use std::path::Path;

use crate::asks::tests::{point, repo, tip};
use serde_json::json;

use super::{hand_in, lines, segment};

const CHANGE: &str = "cd9d5727f486198c3b6c70fb60aacc3d06a271b0";
const ON: &str = "e01cbedf49b24e2e94a6a67d40b582e4fd27c0bb";

// Two hand-ins on `staging` past `develop`, and an old `waits` line of the first.
fn waiting(root: &Path) {
    let d = tip(root, "HEAD");
    point(root, "refs/heads/develop", &d);
    super::queued::staged(root);
    hand_in(root, "494 T1");
    hand_in(root, "494 T2");
    point(root, "refs/heads/staging", "HEAD");
    let all = [
        json!({"utc": "2026-12-19T02:07:06Z", "event": "waits", "tier": "check", "change": CHANGE, "on": ON, "revert": "rev", "repair": "r634", "cut": d}),
    ];
    lines(root, &all);
}

fn lane(root: &Path) -> String {
    let said = crate::lane::tests::ask(&["status"], root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    said.stdout
}

// Catches an old wait line read as standing, which would call a promotion stuck that nothing holds.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn an_old_wait_line_holds_no_promotion() {
    let dir = repo("lane-segment-waits");
    let root = dir.path();
    waiting(root);
    let said = segment(root);
    assert!(said.starts_with("promotion: 2 queued · "), "{said}");
    assert!(!lane(root).contains("promotion waits"));
}

#[test]
fn a_directory_in_no_repository_prints_nothing() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-segment-nowhere");
    assert_eq!(segment(dir.path()), "");
}

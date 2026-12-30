// Where a revert would reach past its change's own files, nothing is reverted and a fix on top is filed (its entry's `why` is
// `on-top`). The `eject` line then ejected nothing, as with a revert that cannot be made, and a stuck promotion names the cause.

use crate::asks::tests::repo;
use serde_json::json;

use super::stuck::{reads5, red5, repairs, tier5};
use super::{lines, segment};

#[test]
fn a_revert_too_wide_reads_as_its_own_stuck_cause() {
    let dir = repo("lane-segment-on-top");
    let root = dir.path();
    repairs(root, &[("r5", "on-top")]);
    lines(
        root,
        &red5(&[
            json!({"event": "eject", "batch": "check-5", "change": "p", "repair": "r5", "why": "revert"}),
            tier5(
                "owed",
                &json!({"why": "check-red", "change": "p", "repair": "r5"}),
            ),
        ]),
    );
    assert!(segment(root).starts_with(&reads5("stuck - revert too wide, fix on top: r5 queued")));
}

// `develop` holds the change: its repair is filed and its `eject` line keeps the red's own `why`, with nothing reverted, so the snapshot
// is stuck and no recheck runs. This test catches such a line read as an ejection made.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.stuck_means_idle.
#[test]
fn a_red_kept_on_staging_under_the_red_s_own_why_is_no_recheck() {
    let dir = repo("lane-segment-on-top-held");
    let root = dir.path();
    repairs(root, &[("r5", "on-top")]);
    lines(
        root,
        &red5(&[
            json!({"event": "eject", "batch": "check-5", "change": "p", "repair": "r5", "why": "red", "on_top": true}),
            tier5(
                "owed",
                &json!({"why": "check-red", "change": "p", "repair": "r5"}),
            ),
        ]),
    );
    let said = segment(root);
    let says = "stuck - revert too wide, fix on top: r5 queued";
    assert!(said.starts_with(&reads5(says)), "{said}");
}

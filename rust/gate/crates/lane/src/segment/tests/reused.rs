// The line made again with nothing it counts moved: what the first making read of the logs is not read again.

use super::super::reused::tests::{grow, LANE};
use crate::asks::tests::{repo, Told};
use karo_lane::lane_log::PARSED;

// Would catch: a making that parses the whole of the lane's log though nothing had moved since the last (S3318: 80 MB at each).
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
#[test]
fn a_second_making_does_not_parse_the_whole_lane_log() {
    let dir = repo("lane-segment-reused-line");
    let root = dir.path();
    super::pool(root, "HEAD");
    super::hand_in(root, "470 T1");
    grow(
        root,
        LANE,
        r#"{"event":"batch","batch":"b1","changes":["c"]}"#,
    );
    // a builder at work in each held tree, so that none is asked why it stands idle
    let at = super::slots::stamp_now();
    for b in ["b1", "b2"] {
        let tree = root.join(b);
        let line = serde_json::json!({"t": at, "ev": "Phase", "tree": tree});
        grow(
            root,
            ".git/karo-events/_unassigned.jsonl",
            &line.to_string(),
        );
    }
    let common = root.join(".git");
    let made = || {
        PARSED.take();
        let line = super::super::line(&common, root, &Told(root));
        let lane = |f: &std::path::PathBuf| f.ends_with("lane.jsonl");
        (line, PARSED.take().into_iter().filter(lane).count())
    };
    let (line, parsed) = made();
    assert!(line.contains("1 queued"), "{line}");
    // the ends of runs are read by a few lines of their own at each making; the queues' reading of the whole log is not made again
    assert_eq!((parsed, made()), (2, (line, 1)));
}

use std::path::Path;

use super::{Reused, KEPT_S};
use crate::asks::tests::{commit, point, repo, Told};
use karo_base::kept_file::CACHE;
use karo_gate_core::ci::fixtures::put;

// The answer now, `made` where nothing kept stands.
fn answer(root: &Path, also: &str, made: usize) -> usize {
    Reused::of(&root.join(".git"), &Told(root)).get("n", also, || made)
}

// `line` put after the log `file`'s others.
pub(in crate::segment) fn grow(root: &Path, file: &str, line: &str) {
    let before = std::fs::read_to_string(root.join(file)).unwrap_or_default();
    put(root, file, &format!("{before}{line}\n"));
}

pub(in crate::segment) const LANE: &str = ".git/karo-lane/lane.jsonl";
const POOL: &str = ".git/builder-pool.log";

// Would catch: a queue shown after what it counts had moved, or made again at each line the lane's runners write.
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
#[test]
fn an_answer_is_given_again_until_what_it_is_read_from_moves() {
    let dir = repo("lane-segment-reused");
    let root = dir.path();
    grow(root, LANE, r#"{"event":"batch","batch":"b1"}"#);
    grow(root, POOL, r#"{"event":"take"}"#);
    assert_eq!(answer(root, "", 1), 1);
    assert_eq!(answer(root, "", 2), 1, "nothing moved");
    grow(root, LANE, r#"{"event":"knob"}"#);
    grow(root, POOL, r#"{"event":"priority"}"#);
    assert_eq!(answer(root, "", 2), 1, "lines no answer is read from");
    grow(root, LANE, r#"{"event":"landed","landed":["c"]}"#);
    assert_eq!(answer(root, "", 3), 3, "the lane's log");
    grow(root, POOL, r#"{"event":"done","commit":"c"}"#);
    assert_eq!(answer(root, "", 4), 4, "the pool's log");
    commit(root, "a change");
    point(root, "refs/heads/develop", "HEAD");
    assert_eq!(answer(root, "", 5), 5, "a branch moved");
    assert_eq!(answer(root, "x", 6), 6, "an input of its own");
    assert_eq!(answer(root, "x", 7), 6);
}

// Would catch: an answer made of a failed `git` call shown for as long as nothing moves, and a torn or foreign file read as an answer.
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
#[test]
fn an_answer_lapses_and_a_file_of_another_shape_is_none() {
    let dir = repo("lane-segment-reused-old");
    let root = dir.path();
    let file = format!(".git/{CACHE}/segment-n.json");
    assert_eq!(answer(root, "", 1), 1);
    let kept = std::fs::read_to_string(root.join(&file)).unwrap();
    let mut row: serde_json::Value = serde_json::from_str(&kept).unwrap();
    let at = row["at"].as_f64().unwrap();
    row["at"] = (at - KEPT_S - 1.0).into();
    put(root, &file, &row.to_string());
    assert_eq!(answer(root, "", 2), 2, "old");
    row["at"] = at.into();
    row["value"] = "two".into();
    put(root, &file, &row.to_string());
    assert_eq!(answer(root, "", 3), 3, "another shape");
    put(root, &file, "torn");
    assert_eq!(answer(root, "", 4), 4, "torn");
}

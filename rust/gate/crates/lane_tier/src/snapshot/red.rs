// A red snapshot read: what it is red in, and what the lane's log says of its chain. Nothing here searches a red for its change or takes one
// out: the red is given whole to one builder (`whole.rs`).
//
// - [`units`]: the crates, suites and checks the snapshot is red in, by its own run's Phase lines (`red/red_lines.rs`) and its output.
// - [`moves`]: a snapshot promoted after all, where each test that failed passed at last (`asked.rs`); [`promotes`] says so after a stop.
// - [`taken_out_after`]: a change on `staging` taken out by a later revert there. What makes one now is `make develop-fix`'s skipped check, red once
//   it ran (`skipped.rs`), or an ejection from before a red promotion was fixed whole. No prefix is promoted inside one (`first.rs`).

use std::path::Path;

use karo_gate_land_base::branches::STAGING;
use karo_lane::lane_log::ejected;
use serde_json::Value;

use red_lines::events;

use super::asked::{self, Answer};
use super::{copies, green, review, Tier, REPORTED_STEPS};
use crate::attribute::{self, Red};
use crate::log;
use crate::place::Place;

// A red snapshot as its run left it.
pub(super) struct Snap<'a> {
    pub id: &'a str,
    pub s: &'a str,
    pub d: &'a str,
    pub tree: &'a Path,
    pub attempt: &'a Path,
    pub span: (&'a str, &'a str),
    pub red: &'a [String],
    pub chain: &'a [String],
    // what `develop` answered of its failed tests while its checks ran (`asked.rs`)
    pub asked: &'a [Answer],
}

// Whether the prefix of `chain` ending at index `last` holds a change of it that a later commit of the chain reverts, by a `revert` line on
// `staging`.
pub(super) fn taken_out_after(chain: &[String], lane: &[Value], last: usize) -> bool {
    let at = |sha: &Value| {
        chain
            .iter()
            .position(|c| log::names(c, sha.as_str().unwrap_or_default()))
    };
    let on = |l: &&Value| l["event"] == "revert" && l["branch"] == STAGING;
    lane.iter()
        .filter(on)
        .filter_map(|l| Some((at(&l["reverted"])?, at(&l["to"])?)))
        .any(|(out, revert)| out <= last && last < revert)
}

fn is_merge(tree: &Path, sha: &str) -> bool {
    crate::git::git(tree, &["rev-parse", "-q", "--verify", &format!("{sha}^2")]).is_some()
}

// The tier's own reverts on `staging`: the `to` of every `revert` line.
fn reverts(lane: &[Value]) -> Vec<String> {
    lane.iter()
        .filter(|l| l["event"] == "revert")
        .filter_map(|l| l["to"].as_str().map(str::to_owned))
        .collect()
}

// Whether a change of the chain is one a review reads: no merge, not ejected, no revert of the tier's and no
// copy it wrote again (`copies.rs`).
pub(super) fn ejectable(tree: &Path, sha: &str, lane: &[Value]) -> bool {
    !is_merge(tree, sha)
        && !ejected(sha, lane)
        && !reverts(lane).iter().any(|r| log::names(sha, r))
        && !copies::own(tree, sha)
}

// The reds of a run by its red Phase lines `events` and its `output`, a reported check's left out.
fn read(events: &[Value], span: (&str, &str), place: &Place, output: &str) -> Vec<Red> {
    let mut reds = attribute::reds(events, span, place, output);
    reds.retain(|r| !REPORTED_STEPS.iter().any(|s| r.of_step(s)));
    reds
}

// The units the snapshot `snap` is red in, without what `left` took out of it.
pub(super) fn units(t: &Tier, snap: &Snap, left: Option<&asked::Left>) -> Vec<String> {
    let events = events(t.common, snap.span);
    let place = Place::read(snap.tree, &events);
    let events = left.map_or_else(|| events.clone(), |l| l.events(events.clone()));
    let attempt = left.map_or(snap.attempt, |l| &l.attempt);
    let output = std::fs::read_to_string(attempt).unwrap_or_default();
    let reds = read(&events, snap.span, &place, &output);
    reds.into_iter().map(|r| r.unit).collect()
}

// The snapshot promoted though its run was red, its failed checks named as `reported`.
//
// # Errors
//
// A tree that could not be brought, or the promotion's own.
pub(super) fn moves(t: &Tier, snap: &Snap) -> Result<(), String> {
    let lane = log::read(t.common);
    let run = lane
        .iter()
        .rfind(|l| l["event"] == "run" && l["id"] == snap.id)
        .cloned()
        .unwrap_or_default();
    let mut reported = snap.red.to_vec();
    reported.extend(review::strings(&run["reported"]));
    // the tests asked again may have left the tree elsewhere
    let tree = (t.tree)(snap.s)?;
    green(
        t,
        &tree,
        (snap.id, snap.s, snap.d),
        snap.chain,
        (run["minutes"].as_f64().unwrap_or_default(), &reported),
        review::asked_for(t.common, snap.id),
    )
}

// Whether the snapshot `sha` is one to promote though its run was red: a stop or a conflict may have come before `develop` moved.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop
pub(super) fn promotes(own: &[Value], sha: &str) -> bool {
    let of = |l: &&Value| {
        (l["event"] == "owed" || l["event"] == "cleared")
            && l["snapshot"] == sha
            && l["promotes"].is_boolean()
    };
    own.iter().rfind(of).is_some_and(|l| l["promotes"] == true)
}

mod red_lines;

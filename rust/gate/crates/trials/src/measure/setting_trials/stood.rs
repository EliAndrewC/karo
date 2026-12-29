// The hours in which nothing could land, because the runner or the builders stood still: they say nothing of a setting's value, so a sheet
// may leave them out of both sides of its trials, and the look is put off by as much. Three things show them, over a span:
//
// - the runner stopped, from its `stop` to the next `start` in the lane's log;
// - no pool tree held by the sampler's lines, and nothing handed in;
// - the hours given by hand (`make trials STOOD=`), since a move of the clone leaves trees held that nobody works in.

use std::path::Path;

use karo_os::iso::epoch;
use karo_text::names::lane_dir;
use serde_json::Value;

use super::conditions::{each_line, samples, written};
use super::record::text;
use crate::measure::how_sure::known::Period;
use crate::measure::how_sure::pool;

// The seconds a stretch must last: a builder's change of tasks and the runner's own restart are shorter. GUESS.
// PROCESS: GUESS
pub const LEAST_S: f64 = 600.0;
// A sample taken while no tree was held.
const NONE_HELD: &str = "\"held\":[]";

// The stretches between the moments `busy`, within `over`.
fn between(over: Period, busy: &mut Vec<f64>) -> Vec<Period> {
    busy.push(over.1);
    busy.sort_by(f64::total_cmp);
    let mut from = over.0;
    let stretch = |to: &f64| (std::mem::replace(&mut from, *to), *to);
    busy.iter().map(stretch).collect()
}

// The stretches with no tree held and nothing handed in; none where no sample says so, for a sampler that was off is no sign.
fn idle(common: &Path, over: Period) -> Vec<Period> {
    let (mut busy, mut empty) = (Vec::new(), Vec::new());
    samples(common, over, |at, line| {
        let of = if line.contains(NONE_HELD) {
            &mut empty
        } else {
            &mut busy
        };
        of.push(at);
    });
    let handed = pool::read(common).unwrap_or_default();
    busy.extend(handed.iter().map(|h| h.at));
    busy.retain(|t| (over.0..over.1).contains(t));
    let mut all = between(over, &mut busy);
    all.retain(|p| empty.iter().any(|t| (p.0..=p.1).contains(t)));
    all
}

// The stretches from a stop of the runner to its next start, the last one open to the end of `over`.
fn stopped(common: &Path, over: Period) -> Vec<Period> {
    let (mut out, mut since) = (Vec::new(), None);
    each_line(&lane_dir(common).join("lane.jsonl"), |line| {
        if !(line.contains("\"event\":\"stop\"") || line.contains("\"event\":\"start\"")) {
            return;
        }
        let Some(at) = written(line) else { return };
        if line.contains("\"event\":\"stop\"") {
            since = since.or(Some(at));
        } else if let Some(from) = since.take() {
            out.push((from, at));
        }
    });
    out.extend(since.map(|from| (from, over.1)));
    out
}

// The hours of `over` that stood still, oldest first and none over another. `rows` are the trials' log.
pub fn within(common: &Path, rows: &[Value], over: Period) -> Vec<Period> {
    let mut all = idle(common, over);
    all.extend(stopped(common, over));
    all.retain(|p| p.1 - p.0 >= LEAST_S);
    let by_hand = rows.iter().filter(|r| r["event"] == "stood");
    all.extend(by_hand.map(|r| (epoch(text(r, "from")), epoch(text(r, "to")))));
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Period> = Vec::new();
    for (from, to) in all {
        let (from, to) = (from.max(over.0), to.min(over.1));
        match out.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ if from < to => out.push((from, to)),
            _ => {}
        }
    }
    out
}

// What is left of `over` without `stood`, as [`within`] gives it; a piece under [`LEAST_S`] is left out too.
pub fn worked(over: Period, stood: &[Period]) -> Vec<Period> {
    let mut out = Vec::new();
    let mut from = over.0;
    for p in stood {
        out.push((from, p.0.min(over.1)));
        from = from.max(p.1);
    }
    out.push((from, over.1));
    out.retain(|p| p.1 - p.0 >= LEAST_S);
    out
}

// The seconds of `periods`.
pub fn long(periods: &[Period]) -> f64 {
    periods.iter().map(|p| p.1 - p.0).sum()
}

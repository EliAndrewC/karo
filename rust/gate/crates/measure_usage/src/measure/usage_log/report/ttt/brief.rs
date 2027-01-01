// WHAT CAME BEFORE A BUILDER'S FIRST WORD (S3376; the GM, 2026-12-31: "if that is part of what it takes to work a task, then maybe that should show up in
// the TTT report for the task itself"): `make builder-brief` made its working folder ready and wrote its instructions, and then it was started. Both are
// the task's own time, and the first two steps that the page tells of it.
//
// THE BRIEF IS FOUND by the pool log's `brief` line of the builder's tree, the last before its first word and after the start of the builder before
// it there, so that no brief is told twice. FROM WHEN TO WHEN is the event log's step `run` of `make builder-brief` that ran at that time: the pool's line is written in
// the middle of it. Of a brief whose run was not logged (those of 2026-12-24 to 29, and a few since) the pool's line is the start, and the two steps are one.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone

use std::path::Path;

use karo_lane::lane_log::lines_with_from;
use karo_text::names::POOL_LOG;
use serde_json::Value;

use super::super::super::super::shared::iso_of;
use super::calls::Kind;
use super::places::{at, ids, text, tree_of, Ids};
use super::steps::step;
use super::story::Stretch;

// How long before a builder's first word its brief began at most, in seconds: an older one is of a builder whose start was left lying, or by hand.
// PROCESS: GUESS (of the 328 builders of 2026-12-31 the longest was 46 s, the middle one 9 s; S3376)
pub const LONG_S: f64 = 300.0;
// How long before the pool's line of it the run of a brief began at most, in seconds.
// PROCESS: GUESS (8 s was the longest of 406 on 2026-12-30 and 31; S3376)
const EARLY_S: f64 = 30.0;
// How far apart the two lines that one run of it logs may begin, in seconds.
// PROCESS: GUESS (up to 0.005 s on 2026-12-31; S3376)
const ONE_RUN_S: f64 = 0.1;
// The pool's log is of whole seconds.
// PROCESS: NONE (how the log is written)
const WHOLE_S: f64 = 1.0;

// Whether the event log's `line` may be of a run of `make builder-brief`, asked before it is parsed.
pub fn is_run(line: &str) -> bool {
    line.contains("\"builder-brief\"") && line.contains("\"Phase\"")
}

// The lines of the pool's log under `common` that tell of a brief written at `since` or later.
fn lines(common: &Path, since: f64) -> Vec<Value> {
    let day = iso_of(since);
    let day = day.trim_end_matches('Z');
    let mut lines = lines_with_from(&common.join(POOL_LOG), &["\"brief\""], day);
    lines.retain(|l| text(l, "event") == "brief");
    lines
}

// When each brief was written for a builder of the pool at `since` or later, and its tasks, by the pool's log under `common`.
pub fn given(common: &Path, since: f64) -> Vec<(f64, Ids)> {
    let lines = lines(common, since);
    lines
        .iter()
        .filter_map(|l| Some((at(l)?, ids(text(l, "detail")))))
        .collect()
}

// The time of the run that `line` tells of; none where it is another step's.
pub fn run(line: &str) -> Option<(f64, f64)> {
    let (_, step) = step(line)?;
    (step.step == super::names::RUN && step.make == "builder-brief").then_some(step.span)
}

// From when a builder's brief ran, and when it was done, none where no log says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Brief {
    pub from: f64,
    pub done: Option<f64>,
}

// The briefs of the pool, each the time of its line and its tree, and the runs that made them.
#[derive(Debug, Default)]
pub struct Briefs {
    pool: Vec<(f64, String)>,
    runs: Vec<(f64, f64)>,
}

impl Briefs {
    // Those of `since` or later that the pool's log under `common` holds, made by `runs`.
    pub fn read(common: &Path, since: f64, runs: Vec<(f64, f64)>) -> Self {
        let lines = lines(common, since);
        let pool = lines
            .iter()
            .filter_map(|l: &Value| Some((at(l)?, tree_of(l).to_owned())));
        Self {
            pool: pool.collect(),
            runs,
        }
    }

    // The brief of the builder in the pool tree `tree` whose first word came at `first`, the builder before it there having begun at `after`.
    pub fn of(&self, tree: &str, first: f64, after: f64) -> Option<Brief> {
        let own = self.pool.iter().filter(|(t, of)| of == tree && *t <= first);
        let said = own.map(|b| b.0).filter(|t| *t > after);
        let said = said.fold(f64::NEG_INFINITY, f64::max);
        if first - said > LONG_S {
            return None;
        }
        let near = |r: &&(f64, f64)| r.0 < said + WHOLE_S && r.0 > said - EARLY_S && r.1 >= said;
        let near: Vec<&(f64, f64)> = self.runs.iter().filter(near).collect();
        // the last begun, by the longer of its two lines
        let last = near.iter().map(|r| r.0).fold(f64::NEG_INFINITY, f64::max);
        let own = near.iter().filter(|r| last - r.0 < ONE_RUN_S);
        let run = own.max_by(|a, b| a.1.total_cmp(&b.1));
        Some(run.map_or(
            Brief {
                from: said,
                done: None,
            },
            |r| Brief {
                from: r.0.min(first),
                done: Some(r.1.min(first)),
            },
        ))
    }
}

// The steps of `brief` up to the builder's first word at `first`.
pub fn told(brief: Brief, first: f64) -> Vec<Stretch> {
    let mut each = match brief.done {
        Some(done) => vec![
            (Kind::Brief, (brief.from, done)),
            (Kind::Start, (done, first)),
        ],
        None => vec![(Kind::Ready, (brief.from, first))],
    };
    each.retain(|(_, span)| span.1 > span.0);
    let each = each.into_iter().map(|(kind, span)| {
        let mut one = Stretch::new(kind, span);
        one.rows.insert(kind.title().to_owned(), one.secs());
        one
    });
    each.collect()
}

#[cfg(test)]
mod tests;

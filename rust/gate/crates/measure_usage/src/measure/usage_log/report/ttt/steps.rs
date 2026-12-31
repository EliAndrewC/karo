// THE STEPS that `make ttt` tells a task by: the event logs' `Phase` lines, every one with its own name, where `phases.rs` keeps those of
// a category; and what a build compiled and what it fetched ready-made.

use std::collections::{HashMap, HashSet};
use std::ops::AddAssign;

use serde_json::Value;

use super::super::super::super::events::ts;
use super::super::super::read::{Agent, Head};
use super::names::WHOLE;
use super::words::{put, said, several};

#[derive(Debug, Clone, Default)]
pub struct Step {
    pub span: (f64, f64),
    pub step: String,
    pub make: String,
    pub run: Option<u64>,
    pub tree: String,
    // The crates cargo went through, and of a shared cache's span those it had ready. The log counts none for a build that failed (S3234):
    // they are then those that it finished.
    pub compiled: u64,
    pub hits: u64,
    // What a build finished, and what it began on and did not: a crate and which of its programs, as `karo_text test`.
    pub finished: Vec<String>,
    pub unfinished: Vec<String>,
    // The crates it was asked of, and its exit code.
    pub crates: Vec<String>,
    pub code: i64,
    // When it began, as its line writes it.
    pub began: String,
}

impl Step {
    pub fn secs(&self) -> f64 {
        self.span.1 - self.span.0
    }

    // Whether it is the shared cache's own, which a compile stands inside.
    pub fn is_cache(&self) -> bool {
        self.step.starts_with("shared-")
    }

    pub fn is_build(&self) -> bool {
        ["build", "check"].contains(&self.step.as_str())
    }

    // Whether it is a build that failed.
    pub fn is_broken(&self) -> bool {
        self.is_build() && self.code != 0
    }
}

// The session that a `Phase` line names, and its step.
pub fn step(line: &str) -> Option<(String, Step)> {
    let row: Value = serde_json::from_str(line).ok()?;
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_owned();
    let at = |k: &str| ts(row[k].as_str()?).ok();
    let name = text(&row, "step");
    if row["ev"] != "Phase" || name == WHOLE {
        return None;
    }
    let units = |made: bool| {
        let units = row["units"].as_array().into_iter().flatten();
        let units = units.filter(move |u| (u["made"] != false) == made);
        units.map(|u| format!("{} {}", text(u, "crate"), text(u, "kind")))
    };
    let (finished, unfinished): (Vec<String>, Vec<String>) =
        (units(true).collect(), units(false).collect());
    let crates: HashSet<&str> = finished
        .iter()
        .filter_map(|u| u.split(' ').next())
        .collect();
    let crates = crates.len() as u64;
    let step = Step {
        span: (at("t0")?, at("t1")?),
        step: name,
        make: text(&row, "make"),
        run: row["run"].as_u64(),
        tree: text(&row, "clone"),
        compiled: row["compiled"].as_u64().unwrap_or(crates),
        hits: row["hits"].as_u64().unwrap_or(0),
        finished,
        unfinished,
        crates: row["crates"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| Some(c.as_str()?.to_owned()))
            .collect(),
        code: row["code"].as_i64().unwrap_or(0),
        began: text(&row, "t0"),
    };
    Some((text(&row, "sid"), step))
}

// The steps by the session that ran them.
pub type Steps = HashMap<String, Vec<Step>>;

// Those of the builder `agent`: its session's, in its own tree, while it stood.
pub fn of<'a>(all: &'a Steps, agent: &Agent) -> Vec<&'a Step> {
    let Head::Builder(marker) = &agent.head else {
        return Vec::new();
    };
    let tree = marker.tree.to_string_lossy();
    let (lo, hi) = super::story::clock(agent);
    let mine = |s: &&Step| s.span.1 > lo && s.span.0 < hi && (s.tree.is_empty() || s.tree == tree);
    let mut own: Vec<&Step> = all.get(&agent.sid).into_iter().flatten().collect();
    own.retain(mine);
    own.sort_by(|a, b| a.span.0.total_cmp(&b.span.0));
    own
}

// Crates, and the seconds they took to compile.
#[derive(Debug, Clone, Copy, Default)]
pub struct Took(pub u64, pub f64);

impl AddAssign<(u64, f64)> for Took {
    fn add_assign(&mut self, (crates, secs): (u64, f64)) {
        *self = Self(self.0 + crates, self.1 + secs);
    }
}

// What each build compiled again, by the session that ran it and when it began: needlessly, its own tree having had it, then another; and
// since a library under it had changed (`karo_gate_pace`'s `recompiled`).
pub type Again = HashMap<(String, String), [(u64, f64); 3]>;

// What a task's builds came to.
#[derive(Debug, Clone, Copy, Default)]
pub struct Built {
    pub made: Made,
    pub crates: u64,
    // Crates that a failed compile left unfinished, and that no later one of its run finished.
    pub unfinished: u64,
    // Crates the shared cache had ready.
    pub fetched: u64,
    // Crates compiled needlessly, their own tree having made them from all the same.
    pub again: Took,
    // Libraries compiled that another tree had made from all the same, the shared cache not having served them; at least so many.
    pub missed: Took,
    // Crates compiled again since a library under them had changed.
    pub under: Took,
}

// What began: compiles that made at least one crate themselves, or that failed; those of them that failed; and test runs, a run of several
// crates' tests one.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Made {
    pub compiles: u64,
    pub failed: u64,
    pub tests: u64,
}

impl AddAssign for Made {
    fn add_assign(&mut self, more: Self) {
        self.compiles += more.compiles;
        self.failed += more.failed;
        self.tests += more.tests;
    }
}

impl Made {
    // Its compiles in words, those that failed said: `2 compiles, 1 of them failed`.
    pub fn compiled(self) -> String {
        match (self.compiles, self.failed) {
            (1, 1) => said("counts", "only-failed").to_owned(),
            (n, 0) => several(n, "compile"),
            (n, failed) => {
                let failed = put("counts", "of-them-failed", &[("n", &failed)]);
                format!("{}, {failed}", several(n, "compile"))
            }
        }
    }
}

// When each compile and each test run of the builder whose `steps` these are began, in no order.
pub fn made(steps: &[&Step]) -> Vec<(f64, Made)> {
    let run = |s: &Step| s.run.ok_or(s.span.0.to_bits());
    let mut runs: HashMap<_, [u64; 2]> = HashMap::new();
    // when the first compile of each run that failed began: cargo is then asked again, for the words of its errors, or crate by crate, and
    // that is the same failure unless it made a crate
    let mut broke: HashMap<_, f64> = HashMap::new();
    for s in steps {
        let of = runs.entry(run(s)).or_default();
        *of = [of[0] + s.compiled, of[1] + s.hits];
        if s.is_broken() {
            let first = broke.entry(run(s)).or_insert(s.span.0);
            *first = s.span.0.min(*first);
        }
    }
    let (mut out, mut tests) = (Vec::new(), HashMap::new());
    for s in steps {
        let [compiled, hits] = runs[&run(s)];
        let first = s.is_broken() && broke[&run(s)] >= s.span.0;
        if first || s.is_build() && s.compiled > 0 && compiled > hits {
            out.push((
                s.span.0,
                Made {
                    compiles: 1,
                    failed: u64::from(s.is_broken()),
                    tests: 0,
                },
            ));
        }
        if s.step.starts_with("test") {
            let first = tests.entry(run(s)).or_insert(s.span.0);
            *first = s.span.0.min(*first);
        }
    }
    out.extend(tests.into_values().map(|at| {
        (
            at,
            Made {
                tests: 1,
                ..Made::default()
            },
        )
    }));
    out
}

// `steps`, each with the session that ran it; what began of them is counted where it is told ([`made`]).
pub fn built(steps: &[(&str, &Step)], again: &Again) -> Built {
    let mut out = Built::default();
    let mut runs: HashMap<Option<u64>, [u64; 2]> = HashMap::new();
    let mut units: HashMap<Option<u64>, [HashSet<&String>; 2]> = HashMap::new();
    for (sid, s) in steps {
        let [finished, left] = units.entry(s.run).or_default();
        finished.extend(&s.finished);
        left.extend(&s.unfinished);
        let of = runs.entry(s.run).or_default();
        *of = [of[0] + s.compiled, of[1] + s.hits];
        // the shared cache's step may begin as its build does
        let build = s.is_build() || s.step == "tool-build";
        let key = build.then(|| ((*sid).to_owned(), s.began.clone()));
        if let Some([own, others, under]) = key.and_then(|k| again.get(&k)) {
            out.again += *own;
            out.missed += *others;
            out.under += *under;
        }
    }
    for [finished, left] in units.into_values() {
        let left = left.difference(&finished);
        let left: HashSet<_> = left.map(|u| u.split(' ').next()).collect();
        out.unfinished += left.len() as u64;
    }
    for [compiled, hits] in runs.into_values() {
        out.fetched += hits.min(compiled);
        out.crates += compiled.saturating_sub(hits);
    }
    out
}

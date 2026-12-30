// THE STEPS that `make ttt` tells a task by: the event logs' `Phase` lines, every one with its own name, where `phases.rs` keeps those of
// a category; and what a build compiled and what it fetched ready-made.

use std::collections::{BTreeSet, HashMap};
use std::ops::AddAssign;

use serde_json::Value;

use super::super::super::super::events::ts;
use super::super::super::read::{Agent, Head};
use super::names::WHOLE;

#[derive(Debug, Clone, Default)]
pub struct Step {
    pub span: (f64, f64),
    pub step: String,
    pub make: String,
    pub run: Option<u64>,
    pub tree: String,
    // The crates cargo went through, and of a shared cache's span those it had ready.
    pub compiled: u64,
    pub hits: u64,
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
    let step = Step {
        span: (at("t0")?, at("t1")?),
        step: name,
        make: text(&row, "make"),
        run: row["run"].as_u64(),
        tree: text(&row, "clone"),
        compiled: row["compiled"].as_u64().unwrap_or(0),
        hits: row["hits"].as_u64().unwrap_or(0),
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
    pub compiles: u64,
    pub crates: u64,
    // Crates the shared cache had ready.
    pub fetched: u64,
    // Crates compiled needlessly, their own tree having made them from all the same.
    pub again: Took,
    // Libraries compiled that another tree had made from all the same, the shared cache not having served them; at least so many.
    pub missed: Took,
    // Crates compiled again since a library under them had changed.
    pub under: Took,
    pub tests: u64,
}

// `steps`, each with the session that ran it.
pub fn built(steps: &[(&str, &Step)], again: &Again) -> Built {
    let mut out = Built::default();
    let mut tests = BTreeSet::new();
    let mut runs: HashMap<Option<u64>, [u64; 2]> = HashMap::new();
    for (sid, s) in steps {
        let of = runs.entry(s.run).or_default();
        *of = [of[0] + s.compiled, of[1] + s.hits];
        if s.is_build() && s.compiled > 0 {
            out.compiles += 1;
        }
        // the shared cache's step may begin as its build does
        let build = s.is_build() || s.step == "tool-build";
        let key = build.then(|| ((*sid).to_owned(), s.began.clone()));
        if let Some([own, others, under]) = key.and_then(|k| again.get(&k)) {
            out.again += *own;
            out.missed += *others;
            out.under += *under;
        }
        if s.step.starts_with("test") {
            // a run of several crates' tests is one
            tests.insert(s.run.map_or(s.span.0.to_bits(), |r| r));
        }
    }
    for [compiled, hits] in runs.into_values() {
        out.fetched += hits.min(compiled);
        out.crates += compiled.saturating_sub(hits);
    }
    out.tests = u64::try_from(tests.len()).unwrap_or(0);
    out
}

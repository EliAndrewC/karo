// THE STEPS that `make ttt` tells a task by: the event logs' `Phase` lines, every one with its own name, where `phases.rs` keeps those of
// a category; and what a build compiled and what it fetched ready-made.

use std::collections::{BTreeSet, HashMap};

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
    // Each crate compiled, by its unit and its content.
    pub units: Vec<(String, String)>,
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
    let units = row["units"].as_array().into_iter().flatten();
    let units = units.filter(|u| u["content"].is_string()).map(|u| {
        let key = [text(u, "kind"), text(u, "unit"), text(u, "content")];
        (key.join(" "), text(u, "crate"))
    });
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
        units: units.collect(),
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

// What a task's builds came to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Built {
    pub compiles: u64,
    pub crates: u64,
    // Crates the shared cache had ready.
    pub fetched: u64,
    // Crates compiled again, the unit and its content the same.
    pub again: u64,
    // Crates compiled that another builder had made before, the shared cache not having served them; at least so many.
    pub missed: u64,
    pub tests: u64,
}

// Who compiled each unit first, and when it was done.
pub type First<'a> = HashMap<&'a str, (f64, &'a str)>;

pub fn first(all: &Steps) -> First<'_> {
    let mut out: First = HashMap::new();
    for (sid, step) in all
        .iter()
        .flat_map(|(sid, of)| of.iter().map(move |s| (sid, s)))
    {
        for (unit, _) in &step.units {
            let one = out.entry(unit).or_insert((step.span.1, sid));
            if step.span.1 < one.0 {
                *one = (step.span.1, sid);
            }
        }
    }
    out
}

// `steps`, each with the session that ran it.
pub fn built(steps: &[(&str, &Step)], first: &First) -> Built {
    let mut out = Built::default();
    let (mut seen, mut tests) = (BTreeSet::new(), BTreeSet::new());
    let mut runs: HashMap<Option<u64>, [u64; 3]> = HashMap::new();
    for (sid, s) in steps {
        let others = s.units.iter().filter(|(unit, _)| {
            let made = first.get(unit.as_str());
            made.is_some_and(|(at, by)| *at <= s.span.0 && by != sid)
        });
        let of = runs.entry(s.run).or_default();
        *of = [
            of[0] + s.compiled,
            of[1] + s.hits,
            of[2] + others.map(|_| 1).sum::<u64>(),
        ];
        if s.is_build() && s.compiled > 0 {
            out.compiles += 1;
        }
        let known = |u: &&(String, String)| !seen.insert(u.0.clone());
        out.again += s.units.iter().filter(known).map(|_| 1).sum::<u64>();
        if s.step.starts_with("test") {
            // a run of several crates' tests is one
            tests.insert(s.run.map_or(s.span.0.to_bits(), |r| r));
        }
    }
    for [compiled, hits, others] in runs.into_values() {
        out.missed += others.saturating_sub(hits);
        out.fetched += hits.min(compiled);
        out.crates += compiled.saturating_sub(hits);
    }
    out.tests = u64::try_from(tests.len()).unwrap_or(0);
    out
}

// THE STEPS that `make ttt` tells a task by: the event logs' `Phase` lines, every one with its own name, where `phases.rs` keeps those of
// a category; and what a build compiled and what it fetched ready-made.

use std::collections::{HashMap, HashSet};
use std::ops::AddAssign;

use serde::Deserialize;

use super::super::super::super::events::ts;
use super::super::super::read::{Agent, Head};
use super::names::WHOLE;
use super::overlap::by_clock;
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
    // What a run of the formatter did, `asked` or `wrote`, by whatever name its step goes; "" for any other step, and for one from before the mark.
    pub formatter: String,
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
        ["build", "check"].contains(&self.step.as_str()) || self.is_cover()
    }

    // Whether it is a compile of the tests for a coverage run.
    pub fn is_cover(&self) -> bool {
        self.step == "cover-build"
    }

    // Whether it is of `group`, an earlier coverage compile that failed: the crates of one are then asked for again, one at a time, and a group
    // stopped by a signal has a second line that spans them.
    pub fn is_again(&self, group: &Self) -> bool {
        self.is_cover()
            && group.is_cover()
            && group.is_broken()
            && self.run.is_some()
            && self.run == group.run
            && self.crates.iter().all(|c| group.crates.contains(c))
    }

    fn is_tool(&self) -> bool {
        self.step == "tool-build"
    }

    // Whether it is of a rebuild of our own tool among `all`: that, or the shared cache's span inside it.
    fn of_tool<'a>(&self, mut all: impl Iterator<Item = &'a Self>) -> bool {
        let holds = |t: &Self| t.span.0 <= self.span.0 && t.span.1 >= self.span.1;
        self.is_tool()
            || self.is_cache() && all.any(|t| t.is_tool() && t.run == self.run && holds(t))
    }

    // Whether it is a build that failed.
    pub fn is_broken(&self) -> bool {
        self.is_build() && self.code != 0
    }
}

// What is read of a `Phase` line: the rest, the tests that a run was asked for among it, is passed over unkept (S3653).
#[derive(Default, Deserialize)]
#[serde(default)]
struct Row {
    ev: String,
    sid: Option<String>,
    step: Option<String>,
    t0: Option<String>,
    t1: Option<String>,
    make: Option<String>,
    run: Option<u64>,
    clone: Option<String>,
    compiled: Option<u64>,
    hits: Option<u64>,
    units: Option<Vec<Unit>>,
    crates: Option<Vec<String>>,
    code: Option<i64>,
    formatter: Option<String>,
    src: Option<String>,
}

// A crate that a build went through: its name, which of its programs, and whether it was finished.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Unit {
    #[serde(rename = "crate")]
    name: String,
    kind: String,
    made: Option<bool>,
}

// The session that a `Phase` line names, and its step.
pub fn step(line: &str) -> Option<(String, Step)> {
    let row: Row = serde_json::from_str(line).ok()?;
    let name = row.step.unwrap_or_default();
    if row.ev != "Phase" || name == WHOLE {
        return None;
    }
    let began = row.t0.unwrap_or_default();
    let span = (ts(&began).ok()?, ts(&row.t1.unwrap_or_default()).ok()?);
    let units = |made: bool| {
        let all = row.units.iter().flatten();
        let units = all.filter(move |u| (u.made != Some(false)) == made);
        units.map(|u| format!("{} {}", u.name, u.kind))
    };
    let (finished, unfinished): (Vec<String>, Vec<String>) =
        (units(true).collect(), units(false).collect());
    let crates: HashSet<&str> = finished
        .iter()
        .filter_map(|u| u.split(' ').next())
        .collect();
    let crates = crates.len() as u64;
    let step = Step {
        span,
        step: name,
        make: row.make.unwrap_or_default(),
        run: row.run,
        tree: row.clone.unwrap_or_default(),
        compiled: row.compiled.unwrap_or(crates),
        hits: row.hits.unwrap_or(0),
        finished,
        unfinished,
        crates: row.crates.unwrap_or_default(),
        code: row.code.unwrap_or(0),
        // the commit hook's only work is to format what is committed
        formatter: row.formatter.unwrap_or_else(|| {
            let hook = row.src.as_deref() == Some("commit-hook");
            if hook { "wrote" } else { "" }.to_owned()
        }),
        began,
    };
    Some((row.sid.unwrap_or_default(), step))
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
    // The rebuilds of our own checking tool, no compile of the task's: how many, their seconds by the clock, and the crates they made.
    pub tools: u64,
    pub tools_s: f64,
    pub tool_crates: u64,
}

// What began: compiles that made at least one crate themselves, or that failed; those of them that failed; and test runs, with coverage or
// without, a run of several crates' tests one.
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

// The coverage compiles of `steps`: a group and its crates asked for again are one ([`Step::is_again`]).
fn covers(steps: &[&Step]) -> Vec<(f64, Made)> {
    let mut each: Vec<&Step> = steps.iter().copied().filter(|s| s.is_cover()).collect();
    each.sort_by(|a, b| a.span.0.total_cmp(&b.span.0));
    // each with whether it made a crate, and whether it failed
    let mut asked: Vec<(&Step, bool, bool)> = Vec::new();
    for s in each {
        let (made, broke) = (s.compiled > 0, s.is_broken());
        match asked.iter_mut().find(|g| s.is_again(g.0)) {
            Some(group) => group.1 |= made,
            None => asked.push((s, made, broke)),
        }
    }
    let real = asked.into_iter().filter(|a| a.1 || a.2);
    real.map(|(s, _, broke)| {
        let made = Made {
            compiles: 1,
            failed: u64::from(broke),
            tests: 0,
        };
        (s.span.0, made)
    })
    .collect()
}

// When each compile and each test run of the builder whose `steps` these are began, in no order.
pub fn made(steps: &[&Step]) -> Vec<(f64, Made)> {
    let run = |s: &Step| s.run.ok_or(s.span.0.to_bits());
    let mut runs: HashMap<_, [u64; 2]> = HashMap::new();
    // when the first compile of each run that failed began: cargo is then asked again, for the words of its errors, or crate by crate, and
    // that is the same failure unless it made a crate
    let mut broke: HashMap<_, f64> = HashMap::new();
    let all = || steps.iter().copied();
    let own = all().filter(|s| !s.is_cover() && !s.of_tool(all()));
    let own: Vec<&Step> = own.collect();
    for s in &own {
        let of = runs.entry(run(s)).or_default();
        *of = [of[0] + s.compiled, of[1] + s.hits];
        if s.is_broken() {
            let first = broke.entry(run(s)).or_insert(s.span.0);
            *first = s.span.0.min(*first);
        }
    }
    let mut out = covers(steps);
    for s in own {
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
    }
    let mut tests = HashMap::new();
    for s in steps {
        if s.step.starts_with("test") || s.step == "cover-run" {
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
    let mut runs: HashMap<(Option<u64>, bool), [u64; 2]> = HashMap::new();
    let mut units: HashMap<Option<u64>, [HashSet<&String>; 2]> = HashMap::new();
    let mut tools = Vec::new();
    let mut seen = HashSet::new();
    for (sid, s) in steps {
        let [finished, left] = units.entry(s.run).or_default();
        finished.extend(&s.finished);
        left.extend(&s.unfinished);
        let of_tool = s.of_tool(steps.iter().map(|t| t.1));
        let of = runs.entry((s.run, of_tool)).or_default();
        *of = [of[0] + s.compiled, of[1] + s.hits];
        if s.is_tool() {
            tools.push(s.span);
        }
        // the shared cache's step may begin as its build does
        let build = s.is_build() || s.is_tool();
        let key = build.then(|| ((*sid).to_owned(), s.began.clone()));
        // a coverage group that was stopped has two lines of one beginning
        let key = key.filter(|k| seen.insert(k.clone()));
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
    for ((_, of_tool), [compiled, hits]) in runs {
        out.fetched += hits.min(compiled);
        let made = compiled.saturating_sub(hits);
        if of_tool {
            out.tool_crates += made;
        } else {
            out.crates += made;
        }
    }
    out.tools = tools.len() as u64;
    out.tools_s = by_clock(tools);
    out
}

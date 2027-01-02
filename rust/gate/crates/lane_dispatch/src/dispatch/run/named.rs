// `make builders-start TASKS=`: the tasks the coordinating session names, started now by the way the runner starts its own picks
// ([`several::fill`]), each pick made once the last one's brief holds its tree, with no gap and no bound on how many are under
// way at once: twelve at once were measured (`docs/process/POOL_TREES_KEPT_BUSY/why.md`). Room in memory is asked for each.
//
// Each start writes the runner's own dispatch line, so the runner ends, resumes and reviews these builders as it does its own. A
// brief here holds its task's briefing lock, as the runner's does, so it is not ranked against the policy's pick: `REASON=` says why,
// and the move [`NAMED`] keeps it. Every other refusal of a brief stands, and is said.
// PROCESS: `BUILDER_SCHEDULING_POLICY.departure_refused`
// PROCESS: `POOL_TREES_KEPT_BUSY.named_started_together`

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_brief::pool_hold::run::start::kept_back;
use karo_lane_facts::agent;
use karo_text::builder_pool::Tree;
use serde_json::{json, Value};

use super::{launch, places, several, CGROUP, DISPATCHED};
use crate::dispatch::account::{KEY_VAR, ONE};
use crate::dispatch::{builder, PROGRAM};
use crate::{log, moves};

// The lane log's move of one ask: its tasks, its reason and its account.
pub const NAMED: &str = "run-named";

const USAGE: &str = "lane: make builders-start TASKS=\"standalone S1 S2 531 T03\" REASON=\"<why these, now>\" [ACCOUNT=inherit|julie|eli] [KIND=fix|measurement|build-half|closing-half]\n";
const KINDS: &[&str] = &["fix", "measurement", "build-half", "closing-half"];
// What a start reads of its caller's environment, read once before the starts: they run on threads, which the caller's own reader
// may not cross. A knob missing here keeps its default.
const READS: &[&str] = &[
    PROGRAM,
    builder::SHELL,
    CGROUP,
    launch::BRIEFING_KNOB,
    "HOME",
    "CLAUDE_CONFIG_DIR",
    KEY_VAR,
];

// The command's reply: a line for each task named, started or why not. Exit 1 where any did not start, 2 on a wrong ask.
#[must_use]
pub fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Reply {
    let var = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    let wrong = |why: &str| Reply {
        stdout: String::new(),
        stderr: format!("lane: {why}\n{USAGE}"),
        code: 2,
    };
    if agent::started_by(env(agent::ENV).as_deref()) {
        return wrong("the coordinating session alone starts builders by name");
    }
    let names: Vec<String> = match karo_lane::pool_hold::run::parse(&var("TASKS")) {
        Ok(named) => named.into_iter().map(|(n, _)| n).collect(),
        Err(why) => return wrong(&why),
    };
    let kind = Some(var("KIND")).filter(|k| !k.is_empty());
    let kind = kind.unwrap_or_else(|| "fix".to_owned());
    if !KINDS.contains(&kind.as_str()) {
        return wrong(&format!("KIND={kind} is no kind of builder"));
    }
    let reason = var("REASON");
    if !karo_base::escape::enough(&reason) {
        return wrong(
            "REASON= says in two words or more why these tasks start before the policy's pick",
        );
    }
    if karo_lane::pool_hold::run::dispatching(common).is_none() {
        return wrong("no runner would follow these builders to their end: make tiers SET=run-dispatch=runner first");
    }
    let one = Some(var("ACCOUNT")).filter(|a| !a.is_empty());
    let asked = json!({"move": NAMED, "tasks": names, "reason": reason, "account": one});
    let _ = log::written(common, now, moves::MOVE, &asked);
    let read = read(env, one);
    let env = |k: &str| read.iter().find(|(r, _)| *r == k)?.1.clone();
    let (made, why) = start(common, &env, now, (&names, &kind));
    said(&names, &made, &why)
}

// What a start reads of `env` ([`READS`]), with the account `one`.
fn read(
    env: &dyn Fn(&str) -> Option<String>,
    one: Option<String>,
) -> Vec<(&'static str, Option<String>)> {
    let read = READS.iter().map(|k| (*k, env(k)));
    read.chain([(ONE, one)]).collect()
}

// The tasks `names`, put at the front of the queue by `make pool-start` on the GM's words `gm` with no pause standing: each that a free builder
// can take is started at once, and a line for each says the tree it was started in or what it waits for. Unlike `make builders-start` it asks the
// runner's own walk what can start, so a full count briefs nothing and leaves no refusal, which would hold the task back once a place is free.
// PROCESS: `POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing`
#[must_use]
pub fn by_the_gm(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    (names, gm): (&[String], &str),
) -> String {
    let before: Vec<_> = names.iter().map(|n| tree_of(common, n)).collect();
    let wound = karo_lane::lane_hold::winding(common);
    let (mut made, mut stop) = (Vec::new(), wound.clone().unwrap_or_default());
    if wound.is_none() && karo_lane::tiers::run_dispatches(common) {
        (made, stop) = start_ready(common, &read(env, None), now, names);
    }
    let kept = kept_back(&crate::git::pool_tree(common), common, names);
    let mut out = String::new();
    for ((name, was), kept) in names.iter().zip(before).zip(kept) {
        let refused = made
            .iter()
            .find(|l| l["task"] == name.as_str() && l["move"] == super::REFUSED);
        let what = match (was, tree_of(common, name)) {
            (Some(tree), _) => format!("in hand already, in {tree}"),
            (None, Some(tree)) => format!("started, in {tree}"),
            (None, None) => {
                let refused = refused.and_then(|l| l["said"].as_str());
                let why = refused.map(str::to_owned).or(kept).unwrap_or_else(|| {
                    if wound.is_some() || stop == several::NO_MEMORY {
                        return stop.clone();
                    }
                    let (code, light) = (places::open(common), places::lights_open(common));
                    format!(
                        "no free builder can take it (places open: {code} for code, {light} light)"
                    )
                });
                format!("not started, at the front of the queue - {why}")
            }
        };
        let _ = writeln!(out, "pool-start: {name} - {what}");
    }
    let said: Vec<&str> = out.lines().collect();
    let asked = json!({"move": NAMED, "tasks": names, "reason": gm, "said": said});
    let _ = log::written(common, now, moves::MOVE, &asked);
    out
}

// The tree that holds the task `name` now.
fn tree_of(common: &Path, name: &str) -> Option<String> {
    let (key, task) = name.split_once(' ')?;
    let trees = karo_text::builder_pool::read(common);
    let holds = |t: &&Tree| t.feature == key && t.tasks.iter().any(|h| h == task);
    trees
        .iter()
        .find(holds)
        .map(|t| t.tree.display().to_string())
}

// Starts each of `names` that the runner's walk finds a free builder for, tried once each: the lines written, and why the last sweep began no more.
fn start_ready(
    common: &Path,
    read: &[(&str, Option<String>)],
    now: &str,
    names: &[String],
) -> (Vec<Value>, String) {
    let env = |k: &str| read.iter().find(|(r, _)| *r == k)?.1.clone();
    let left = RefCell::new(names.to_vec());
    let pick = |_: &[String], _: &[String]| {
        let of = |p: &karo_queue::handout::Pick| {
            let named = |t: &String| left.borrow().contains(&format!("{} {t}", p.key));
            !p.repair && p.tasks.iter().any(named)
        };
        let run = karo_lane::pool_hold::run::dispatching(common)?;
        let picked = super::of_verdict(crate::offer::named_verdict(common, &|p| !of(p)), &run)?;
        // a piece of work of several tasks, `900 T02,T03`, is tried once for them all
        let (key, tasks) = picked.0.split_once(' ')?;
        let tried = |n: &String| tasks.split(',').any(|t| *n == format!("{key} {t}"));
        left.borrow_mut().retain(|n| !tried(n));
        Some(picked)
    };
    let mut made = Vec::new();
    loop {
        let before = left.borrow().len();
        let filled = several::fill(common, &env, (now, 0.0), &pick, (before, None));
        made.extend(filled.made);
        let after = left.borrow().len();
        if after == 0 || after == before {
            return (made, filled.why);
        }
    }
}

// Starts each of `names` once as `kind`, and returns the lines written with why the last sweep began no more. A refusal ends a
// sweep of the runner's, whose next comes by itself; here the names not yet tried go on in another at once.
fn start(
    common: &Path,
    env: super::Env<'_>,
    now: &str,
    (names, kind): (&[String], &str),
) -> (Vec<Value>, String) {
    let left = RefCell::new(names.to_vec());
    let pick = |_: &[String], _: &[String]| {
        let mut left = left.borrow_mut();
        let name = (!left.is_empty()).then(|| left.remove(0))?;
        let (feature, task) = name.split_once(' ')?;
        let cmd = format!("make builder-brief T={task} F={feature} KIND={kind}");
        Some((name.clone(), cmd))
    };
    let mut made = Vec::new();
    loop {
        let before = left.borrow().len();
        let filled = several::fill(common, env, (now, 0.0), &pick, (before, None));
        made.extend(filled.made);
        let after = left.borrow().len();
        if after == 0 || after == before {
            return (made, filled.why);
        }
    }
}

// The reply on `names` given the lines `made`, `why` said of a name with none.
fn said(names: &[String], made: &[Value], why: &str) -> Reply {
    let (mut out, mut code) = (String::new(), 0);
    for name in names {
        let line = made
            .iter()
            .find(|l| l["task"] == name.as_str() && !l["move"].is_null());
        let text = |key: &str| line.and_then(|l| l[key].as_str()).unwrap_or_default();
        let _ = if text("move") == DISPATCHED {
            writeln!(out, "{name}: started in {}", text("builder"))
        } else {
            code = 1;
            let why = Some(text("said")).filter(|s| !s.is_empty()).unwrap_or(why);
            writeln!(out, "{name}: not started - {why}")
        };
    }
    Reply {
        stdout: out,
        stderr: String::new(),
        code,
    }
}

#[cfg(test)]
mod tests;

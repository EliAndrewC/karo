// A BUILDER FAR PAST THE USUAL TIME, and one whose task is likely to go past it, so that someone judges whether the work is worth a builder's
// place for so long (the GM, 2026-12-05). The questions are `docs/process/question-lists/slow-run.md`, its section on a builder.
//
// - Past: each time the run's length passes another [`bound`] of its kind of brief.
// - Likely: at its start, where the task's earlier builders together took that long already. Of 73 such runs 25 went past it, of the 4,215
//   others 140 (2026-12-13 to 2027-01-02).
//
// Each is a flag said once and never again for want of an answer: about eight a day, which go to the desk's helper, so few cost a turn.
//
// Every builder the lane's runner starts is read: a task's (`run-dispatch`), and a batch's fix-up and a promotion's repair, whose `owed` lines
// are `moved` and name their process. A builder that a session runs as its own helper is in no log, and is not seen.
//
// A run begins at the time its output's file bears, and ends at that file's last write: the lane's log has its start up to 40 minutes early and
// its end hours late where no runner was up to read it.
// PROCESS: COORDINATOR_KEPT_AWAKE.long_builder_said

use std::collections::HashMap;
use std::path::Path;
use std::time::UNIX_EPOCH;

use karo_lane::lane_wake::agent::MOVED;
use karo_lane::lane_wake::silent::{RUN_DISPATCHED, RUN_ENDED, TREE};
use serde_json::{json, Value};

use super::{flag, stall, Finding};

pub const KIND: &str = "long-builder";
// How long a builder may be at work before it is said, in seconds: the 95th in 100 of its kind of brief, up to the next half hour. From
// 2026-12-13 to 2027-01-02 that was 81 minutes for a fix (4,004 runs), 74 for a measurement, 88 for a closing half, 63 for a batch's fix-up, and
// 127 for a build half. 165 of 4,288 runs passed theirs.
// PROCESS: COORDINATOR_KEPT_AWAKE.long_builder_said
const BOUND_S: f64 = 5_400.0;
// PROCESS: COORDINATOR_KEPT_AWAKE.long_builder_said
const BUILD_HALF_S: f64 = 9_000.0;

// The bound of the builder that the line `l` started, by the kind its brief names.
fn bound(l: &Value) -> f64 {
    let brief = l["cmd"].as_str().unwrap_or_default();
    if brief.contains("KIND=build-half") {
        BUILD_HALF_S
    } else {
        BOUND_S
    }
}

// The name of the output file `log`, less its ending: the run's name for a flag.
fn name(log: &str) -> &str {
    let file = log.rsplit('/').next().unwrap_or_default();
    file.strip_suffix(".log").unwrap_or(file)
}

// When the run named `run` began, by the time its name ends with (`2027-01-02T091825Z`).
pub(super) fn begun(run: &str) -> Option<f64> {
    let (day, time) = run
        .split_at_checked(run.len().checked_sub(18)?)?
        .1
        .split_once('T')?;
    let (h, m, s) = (time.get(..2)?, time.get(2..4)?, time.get(4..)?);
    karo_os::iso::parse(&format!("{day}T{h}:{m}:{s}"))
}

// The ended runs of `lines` by task: how many, and the seconds they took.
fn ended(common: &Path, lines: &[Value]) -> HashMap<String, (usize, f64)> {
    let of = |mv: &'static str| lines.iter().filter(move |l| l["move"] == mv);
    let ends: HashMap<&str, f64> = of(RUN_ENDED)
        .filter_map(|l| {
            Some((
                l["agent_log"].as_str()?,
                karo_os::iso::parse(l["utc"].as_str()?)?,
            ))
        })
        .collect();
    let agents = karo_text::names::lane_dir(common).join(karo_lane_facts::launched::AGENTS);
    let mut out: HashMap<String, (usize, f64)> = HashMap::new();
    for l in of(RUN_DISPATCHED) {
        let log = l["agent_log"].as_str().unwrap_or_default();
        let Some((end, from)) = ends.get(log).zip(begun(name(log))) else {
            continue;
        };
        let written = std::fs::metadata(agents.join(format!("{}.log", name(log))));
        let written = written.and_then(|m| m.modified()).ok();
        let written = written.and_then(|t| t.duration_since(UNIX_EPOCH).ok());
        let to = written.map_or(*end, |t| t.as_secs_f64().min(*end));
        let sum = out.entry(l["task"].as_str().unwrap_or_default().to_owned());
        let sum = sum.or_default();
        *sum = (sum.0 + 1, sum.1 + (to - from).max(0.0));
    }
    out
}

// What the builder of the line `l` works, and the marker in its process's environment; none where `l` started none.
fn started(l: &Value) -> Option<(String, &str)> {
    let text = |k: &str| l[k].as_str();
    if l["move"] == RUN_DISPATCHED {
        return Some((text("task")?.to_owned(), text("marker")?));
    }
    // a fix-up is marked by its batch, a promotion's repair by its agent's name
    let of = text("batch").or_else(|| text("id"))?;
    let repair = text("repair").unwrap_or("?");
    let marker = text("agent").unwrap_or(of);
    (l["event"] == "owed" && l[MOVED] == true).then(|| (format!("repair {repair} of {of}"), marker))
}

// The finding of each builder at work at `now` (`proc`, the `/proc` read) that the watchdog's `log` has not said.
#[must_use]
pub fn found((common, proc): (&Path, &Path), log: &[Value], now: f64) -> Vec<Finding> {
    let tokens = [RUN_DISPATCHED, RUN_ENDED, MOVED].map(|m| format!("\"{m}\""));
    let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
    let lines = crate::log::holding(&crate::log::path(common), &tokens);
    let earlier = ended(common, &lines);
    let mut out: Vec<Finding> = Vec::new();
    for l in &lines {
        let Some((work, marker)) = started(l) else {
            continue;
        };
        if !karo_lane_facts::agent::lives(proc, l["pid"].as_u64().unwrap_or(0), marker) {
            continue;
        }
        let run = name(l["agent_log"].as_str().unwrap_or_default());
        let Some(from) = begun(run) else { continue };
        let (bound, took) = (bound(l), now - from);
        let (runs, before) = earlier.get(&work).copied().unwrap_or_default();
        let times = (took / bound).floor().max(0.0);
        let key = format!("{run} {times:.0}");
        // a repair that a later red joined has a second line of the same builder
        let said = stall::said(log, KIND, &key) || out.iter().any(|f| f.evidence["key"] == key);
        if (times < 1.0 && before < bound) || said {
            continue;
        }
        let (took, before, usual) = (took / 60.0, before / 60.0, bound / 60.0);
        let is = if times < 1.0 {
            "is likely to be at work far past the usual time"
        } else {
            "has been at work far past the usual time"
        };
        // `make run-stop` takes a task's builder alone
        let may = if l["move"] == RUN_DISPATCHED {
            "leave it, or stop it to be briefed again with less (make run-stop, the session alone)"
        } else {
            "find what holds it up: it is a repair's builder, which no command stops"
        };
        let tree = l[TREE].as_str().unwrap_or("?");
        out.push(Finding {
            kind: KIND,
            line: format!(
                "watchdog: the builder of {work} in {tree} {is} - {took:.0} minutes now, {before:.0} in {runs} builder(s) before it; 95 in 100 of its \
                 kind end within {usual:.0} - judge whether its work is worth that (docs/process/question-lists/slow-run.md, \"A builder\"), and \
                 {may}; {}",
                flag::ask(run)
            ),
            evidence: json!({"key": key, "flag": run, "one_off": true}),
        });
    }
    out
}

#[cfg(test)]
mod tests;

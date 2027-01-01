// WHAT EACH SMALL CHANGE COST, a row a task of 1 to 10 code lines: its minutes, turns, tokens, builds, processor seconds, memory and disk written, so that the daily
// run sees in the small tasks of the day whether the route itself has grown dear (RN-245). They are real tasks and no standing set (the GM, 2026-12-28).
// A cost that no log holds is told as unknown, never as none: a task worked before S3684 has no disk written.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_lane_facts::machine_load;
use serde_json::{json, Value};

use super::finished::Done;
use super::lines::Line;
use super::minutes;

// The costs in the order of the table: the name of each in a look's row, its heading, and its places after the point.
// PROCESS: NONE - how a table is laid out
const COSTS: [(&str, &str, usize); 7] = [
    (
        "minutes",
        "minutes at work (the GM, of a one-word fix: under 1 at the very most)",
        1,
    ),
    ("turns", "turns", 0),
    ("tokens", "tokens, millions", 1),
    ("builds", "builds that compiled", 0),
    ("cpu", "processor s, at least", 0),
    ("memory", "most memory of its tree, GiB", 2),
    ("disk", "written to disk, GiB, at least", 2),
];
const UNKNOWN: &str = "unknown";
// The most code lines of a change that the GM's words on a one-word fix are held to: one line put in place of another counts as two.
// PROCESS: GUESS
const ONE_LINE: u64 = 2;
// The minutes that such a change stays under: "less than a minute at the absolute most" (the GM, 2026-12-23, RN-245).
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
const AT_MOST: f64 = 1.0;
// PROCESS: NONE - the bytes of a GiB
const GIB: f64 = 1_073_741_824.0;

// The most memory each holder of a tree had in a sample since `from`, in GiB, by the sampler's `tree_pss`, which leaves out a builder that is a
// subagent of the session.
#[must_use]
pub fn memory(common: &Path, from: f64) -> BTreeMap<String, f64> {
    let mut most = BTreeMap::<String, f64>::new();
    machine_load::each_line(common, from, &mut |at, line| {
        let held = line.split_once("\"tree_pss\":").filter(|_| at >= from);
        let held = held.and_then(|(_, rest)| {
            let mut read = serde_json::Deserializer::from_str(rest).into_iter();
            read.next()?.ok()
        });
        let held: BTreeMap<String, f64> = held.unwrap_or_default();
        for (holder, bytes) in held {
            let peak = most.entry(holder).or_default();
            *peak = peak.max(bytes / GIB);
        }
    });
    most
}

// The costs of the task `d`, a change of `size` lines, by its own `lines` of the event logs; null where no log tells one.
#[must_use]
pub fn of(d: &Done, size: usize, lines: &[&Line], memory: &BTreeMap<String, f64>) -> Value {
    // a hand-in's last line holds all that it spent, what it built too
    let hand_in = |l: &&&Line| l.make.as_deref() == Some("builder-done") && !l.hands_in();
    let own = || lines.iter().filter(|l| !hand_in(l));
    let cpu = own().filter_map(|l| l.cpu).reduce(|a, b| a + b);
    let wrote = own().filter_map(|l| l.wrote).reduce(|a, b| a + b);
    let compiled = |l: &&&Line| l.makes() && l.compiled().next().is_some();
    let builds = (!lines.is_empty()).then(|| lines.iter().filter(compiled).count());
    // tasks worked as one may each have held the tree
    let each = d.tasks.iter().map(|t| format!("{} {t}", d.feature));
    let held = each
        .chain([d.name()])
        .filter_map(|n| memory.get(&n).copied());
    json!({"task": d.name(), "size": size, "minutes": d.clock.as_ref().map(|c| c.work), "turns": d.turns,
        "tokens": d.tokens.map(|t| t / 1e6), "builds": builds, "cpu": cpu, "memory": held.reduce(f64::max), "disk": wrote.map(|b| b / GIB),
        "figures": d.clock.as_ref().map(|c| &c.parts)})
}

// The table of the small changes of the look `row`, the most minutes first, with the middle of each cost; empty where the look was not asked for them.
#[must_use]
pub fn part(row: &Value) -> String {
    let Some(tasks) = row["small"].as_array() else {
        return String::new();
    };
    let mut out = "\n## What each change of 1 to 10 code lines cost\n\n".to_owned();
    if tasks.is_empty() {
        return out + "No such task finished.\n";
    }
    let mut tasks: Vec<&Value> = tasks.iter().collect();
    tasks.sort_by(|a, b| {
        let of = |t: &Value| t["minutes"].as_f64().unwrap_or(-1.0);
        of(b).total_cmp(&of(a))
    });
    out += "Lines are counted as for `work-min-to-10`. Unknown: no log holds it. Processor time and the disk leave out what no step told. Written is what was given to a disk's file system, also what was deleted at once. Memory is of the processes in the task's tree: a builder that runs within the session's own process is not in it.\n\n";
    let heads = COSTS.map(|c| c.1).join(" | ");
    let _ = writeln!(
        out,
        "| task | lines | {heads} |\n|---|---|{}",
        "---|".repeat(COSTS.len())
    );
    let said = |v: Option<f64>, places: usize| {
        v.map_or_else(|| UNKNOWN.to_owned(), |v| format!("{v:.places$}"))
    };
    for t in &tasks {
        let cells = COSTS.map(|(name, _, places)| said(t[name].as_f64(), places));
        let task = t["task"].as_str().unwrap_or_default();
        let _ = writeln!(out, "| {task} | {} | {} |", t["size"], cells.join(" | "));
    }
    let middles = COSTS.map(|(name, _, places)| {
        let mut of: Vec<f64> = tasks.iter().filter_map(|t| t[name].as_f64()).collect();
        of.sort_by(f64::total_cmp);
        said(of.get(of.len() / 2).copied(), places)
    });
    let _ = writeln!(
        out,
        "| the middle of those known | | {} |",
        middles.join(" | ")
    );
    out + &one_line(&tasks)
}

// The changes of one line among `tasks`, the most minutes first, each held to the GM's minute: one at it or over is past it, however low the mean.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
fn one_line(tasks: &[&Value]) -> String {
    let mut out = format!("\n## Changes of 1 or {ONE_LINE} code lines, each held to the GM's minute for a one-word fix\n\n");
    let of = tasks.iter().copied();
    let of: Vec<&Value> = of
        .filter(|t| t["size"].as_u64() <= Some(ONE_LINE))
        .collect();
    let timed = |t: &&Value| t["minutes"].is_number();
    let (timed, untimed): (Vec<&Value>, Vec<&Value>) = of.into_iter().partition(timed);
    let min = |t: &Value| t["minutes"].as_f64().unwrap_or_default();
    let past: Vec<&Value> = timed
        .iter()
        .copied()
        .filter(|t| min(t) >= AT_MOST)
        .collect();
    let _ = writeln!(
        out,
        "Not under {AT_MOST} minute at work: {} of {}; minutes unknown: {}.",
        past.len(),
        timed.len(),
        untimed.len()
    );
    let named = |t: &&Value| format!("{} {:.1}", t["task"].as_str().unwrap_or_default(), min(t));
    if !past.is_empty() {
        let each: Vec<String> = past.iter().map(named).collect();
        let _ = writeln!(out, "\nThose, in minutes: {}", each.join(", "));
        out += &minutes::went_to(&past);
    }
    out
}

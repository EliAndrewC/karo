// Validation week by week, so that its getting worse is seen, and the test faults that it was the first to meet in a crate that no change of its
// batch touched: promotion does not run those crates' tests.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation
//
// WHAT COUNTS AS SUCH A FAULT: a crate whose tests were red in a batch and not in the batch before it, no file of which is in the batch's changes. It
// is `below` where it is built, straight or through others, on a crate that a change did touch, by the manifests of the batch's snapshot. The cause
// of the red is not read: a test that fails by chance counts too. The checks that ran beside a batch's review have a `beside` line and no `run` line;
// it names no red unit, so those are read from the log that it kept.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use karo_gate_core::record::repo::git;
use serde_json::{json, Value};

use super::super::super::super::events::ts;
use super::super::promotions::read::text;
use super::read::Validation;

// The weeks told, back from the report's end.
// PROCESS: NONE (how far back a report looks)
const WEEKS: u32 = 5;
// PROCESS: NONE (the seconds of a week)
const WEEK_S: f64 = 7.0 * 86_400.0;
// `main` stands still where nothing reached it for longer: what a validation with a problem may take (V1 of review-validation.md).
// PROCESS: NONE (a bar of a report, holding nothing up)
const STILL_S: f64 = 2.0 * 3600.0;
// What the tests left out would cost one promotion, reckoned and not timed: 23.9 crates at 17 s of building, and 268 s of running for each 715 of
// building (s1991-callers and 516-t03-dependents-tests, under that rule's measurements). The crates were counted on the promotions from
// [`SPARED_FROM`] on; before it there were far fewer, so nothing is reckoned for a run before it.
// PROCESS: NONE (a measured figure that a report multiplies)
const SPARED_S: f64 = 23.9 * 17.0 * (1.0 + 268.0 / 715.0);
// PROCESS: NONE (the day, 2026-12-24, that the figure above was measured from)
const SPARED_FROM: f64 = 1_798_070_400.0;
// What the gate prints of a crate whose tests were red as they ran for coverage, its folder's name after it.
// PROCESS: NONE (the gate's own words, read here)
const RED_TESTS: &str = "the coverage run's TESTS failed on ";
const RED_CRATE: &str = "cover FAILED on ";

// The files that a batch's changes touched, and its manifests' lines that name a path, `<rev>:<file>:<line>`; none where git no longer has them.
pub type Seen = Option<(Vec<String>, String)>;

// What git has of a batch's changes, the last of which is its tip where no `snapshot` is named.
pub fn seen(root: &Path, changes: &[String], snapshot: &str) -> Seen {
    let mut ask = vec!["log", "--no-walk", "-m", "--first-parent"];
    ask.extend(["--name-only", "--format="]);
    ask.extend(changes.iter().map(String::as_str));
    let files = git(root, &ask);
    let tip = if snapshot.is_empty() {
        changes.last()?
    } else {
        snapshot
    };
    let named = ["grep", "-E", "path *= *\"", tip, "--", "*Cargo.toml"];
    let files: Vec<String> = files.lines().map(str::to_owned).collect();
    (!files.is_empty()).then(|| (files, git(root, &named)))
}

// The crate whose tests the red `unit` is of, by its folder: `<crate>/src/<file> test`, or `<crate> cover-run`, its tests run for coverage. A file's
// own `cover-run` is lines that no test reaches, and `<file> named by <test>` is told by that test's own unit.
fn tested(unit: &str) -> Option<&str> {
    let (at, step) = unit.rsplit_once(' ')?;
    if !at.starts_with("rust/") || at.contains(' ') || at.contains("//") {
        return None;
    }
    let inside = ["/src/", "/tests/"].iter().find_map(|p| at.split_once(p));
    match (step, inside) {
        ("test", Some((own, _))) => Some(own),
        ("test" | "cover-run", None) => Some(at),
        _ => None,
    }
}

// The crates that the log `said` of a run names as red in their tests, by their folders.
fn red_in(said: &str) -> Vec<&str> {
    let after = |words: &'static str| {
        let rows = said.lines().filter_map(move |l| l.split_once(words));
        rows.filter_map(|r| r.1.split_whitespace().next())
    };
    let named: BTreeSet<&str> = after(RED_TESTS).collect();
    after(RED_CRATE)
        .filter(|c| named.contains(c.rsplit('/').next().unwrap_or(c)))
        .collect()
}

// The folder `to`, read from the folder `from`.
fn joined(from: &str, to: &str) -> String {
    let mut out = PathBuf::new();
    for part in Path::new(from).join(to).components() {
        if part == Component::ParentDir {
            out.pop();
        } else {
            out.push(part);
        }
    }
    out.display().to_string()
}

// Each crate with those that its manifest names by their path.
fn built_on(manifests: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for l in manifests.lines() {
        let mut parts = l.splitn(3, ':').skip(1);
        let (Some(file), Some(line)) = (parts.next(), parts.next()) else {
            continue;
        };
        let own = file.trim_end_matches("Cargo.toml").trim_end_matches('/');
        let to = line.split_once("path").and_then(|p| p.1.split('"').nth(1));
        let to = to.map(|to| joined(own, to));
        out.entry(own.to_owned()).or_default().extend(to);
    }
    out
}

// Where the red crate `own` stands to what a batch changed: `own` where a file of it is, `below` where one it is built on has one, else `elsewhere`.
fn place(own: &str, files: &[String], on: &BTreeMap<String, Vec<String>>) -> &'static str {
    let touched = |c: &str| files.iter().any(|f| Path::new(f).starts_with(c));
    if touched(own) {
        return "own";
    }
    let (mut met, mut next) = (BTreeSet::new(), vec![own]);
    while let Some(c) = next.pop() {
        for d in on.get(c).into_iter().flatten() {
            if met.insert(d) {
                next.push(d);
            }
        }
    }
    if met.iter().any(|d| touched(d)) {
        "below"
    } else {
        "elsewhere"
    }
}

// What the lane's log has beside the batches themselves.
#[derive(Default)]
struct Marks {
    // While no batch was begun, by order: the last without an end where it still holds.
    off: Vec<(f64, f64)>,
    // When each run of promotion's checks ended.
    checks: Vec<f64>,
    // The batch of each change put out of one.
    refused: Vec<String>,
    snapshots: BTreeMap<String, String>,
    // How many runs each batch took, those beside its review among them.
    runs: BTreeMap<String, u64>,
    // Of each batch the red runs beside its review: when each ended, and the name of its log.
    beside: BTreeMap<String, Vec<(f64, String)>>,
}

fn marks(lines: &str) -> Marks {
    let mut out = Marks::default();
    let words = [
        "\"hold\"",
        "\"release\"",
        "\"run\"",
        "\"eject\"",
        "\"batch\"",
    ];
    // a `beside` and a `landed` line name their batch too
    let rows = lines
        .lines()
        .filter(|l| words.iter().any(|w| l.contains(w)));
    for r in rows.filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
        let Some(at) = r["utc"].as_str().and_then(|t| ts(t).ok()) else {
            continue;
        };
        let held = out.off.last().is_some_and(|o| o.1 == f64::MAX);
        match r["event"].as_str().unwrap_or_default() {
            "hold" if !held => out.off.push((at, f64::MAX)),
            "release" if held => out.off.iter_mut().rev().take(1).for_each(|o| o.1 = at),
            "run" if r["tier"] == "check" => out.checks.push(at),
            "landed" => {
                if let Some(n) = r["runs"].as_u64() {
                    out.runs.insert(text(&r["batch"]), n);
                }
            }
            "beside" if r["done"] != 0 => {
                let log = text(&r["attempt"]);
                let log = log.rsplit('/').next().unwrap_or_default().to_owned();
                let of = out.beside.entry(text(&r["batch"])).or_default();
                of.push((at, log));
            }
            "eject" => out.refused.push(text(&r["batch"])),
            "batch" => {
                let id = text(&r["batch"]);
                out.snapshots.entry(id).or_insert(text(&r["snapshot"]));
            }
            _ => {}
        }
    }
    out
}

fn both(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0.max(b.0), a.1.min(b.1))
}

fn long(a: (f64, f64)) -> f64 {
    (a.1 - a.0).max(0.0)
}

// How long `main` stood still in `week`, the longest that it had by the week's end, and how much of the first validation was switched off. `moved`
// is when the log begins, each time a batch reached `main`, and the report's end.
fn stood(week: (f64, f64), moved: &[f64], off: &[(f64, f64)]) -> [f64; 3] {
    let mut out = [0.0_f64; 3];
    for gap in moved.windows(2).map(|w| (w[0], w[1])) {
        let here = both(gap, week);
        if long(gap) <= STILL_S || long(here) <= 0.0 {
            continue;
        }
        out[0] += long(here);
        out[1] = out[1].max(here.1 - gap.0);
        out[2] += off.iter().map(|o| long(both(*o, here))).sum::<f64>();
    }
    out
}

// Of each batch that was run, in their order, the crates whose tests were red in it, each with the end of the first run that it was red in.
fn reds<'a>(
    all: &'a [Validation],
    marks: &Marks,
    log: &dyn Fn(&str) -> String,
) -> Vec<(&'a Validation, BTreeMap<String, f64>)> {
    let none = Vec::new();
    let mut out = Vec::new();
    for v in all {
        let beside = marks.beside.get(&v.own.id).unwrap_or(&none);
        if v.own.runs.is_empty() && beside.is_empty() {
            continue;
        }
        let mut red: BTreeMap<String, f64> = BTreeMap::new();
        let mut met = |c: &str, at: f64| {
            let first = red.entry(c.to_owned()).or_insert(at);
            *first = first.min(at);
        };
        for (at, name) in beside {
            red_in(&log(name)).iter().for_each(|c| met(c, *at));
        }
        for r in &v.own.runs {
            let named = r.red.iter().filter_map(|u| tested(u));
            named.for_each(|c| met(c, r.span.1));
        }
        out.push((v, red));
    }
    out
}

// The faults first met in `week`: each crate red in a batch and not in the one before, with where it stands, the seconds from its red to the next
// time that `main` moved, and whether git still had the batch.
fn faults(
    week: (f64, f64),
    reds: &[(&Validation, BTreeMap<String, f64>)],
    moved: &[f64],
    see: &dyn Fn(&Validation) -> Seen,
) -> Vec<Value> {
    let none = BTreeMap::new();
    let (mut out, mut before) = (Vec::new(), &none);
    for (v, red) in reds {
        let new = red
            .iter()
            .filter(|(c, at)| !before.contains_key(*c) && **at > week.0 && **at <= week.1);
        let new: Vec<(&str, f64)> = new.map(|(c, at)| (c.as_str(), *at)).collect();
        before = red;
        if new.is_empty() {
            continue;
        }
        let had = see(v).map(|(files, manifests)| (files, built_on(&manifests)));
        for (c, at) in new {
            let of = had.as_ref().map_or("unread", |(f, on)| place(c, f, on));
            let next = moved.iter().find(|m| **m >= at).map(|m| m - at);
            out.push(json!({"batch": v.own.id, "crate": c, "of": of, "at": at, "mend": next}));
        }
    }
    out
}

// A row for each of the last weeks that the log reaches, the latest first, back from `hi`; `all` is every batch of the log `lines`, `see` is [`seen`]
// and `log` gives the text of a run's kept log by its name.
pub fn table(
    lines: &str,
    all: &[Validation],
    hi: f64,
    (see, log): (&dyn Fn(&[String], &str) -> Seen, &dyn Fn(&str) -> String),
) -> Vec<Value> {
    let marks = marks(lines);
    let Some(first) = all.first().map(|v| v.own.from) else {
        return Vec::new();
    };
    let ended = |v: &&Validation| v.over(hi);
    let landed = all.iter().filter(|v| v.reached).filter(ended);
    let mut moved: Vec<f64> = landed.filter_map(|v| v.own.to).collect();
    moved.sort_by(f64::total_cmp);
    let edges = [vec![first], moved.clone(), vec![hi]].concat();
    let look = |v: &Validation| {
        let tip = marks.snapshots.get(&v.own.id).map_or("", String::as_str);
        see(&v.own.changes, tip)
    };
    let reds = reds(all, &marks, log);
    let mut out = Vec::new();
    for n in 0..WEEKS {
        let to = hi - f64::from(n) * WEEK_S;
        let week = (first.max(to - WEEK_S), to);
        if long(week) <= 0.0 {
            break;
        }
        let over = |v: &&Validation| v.over(to) && v.own.to > Some(week.0);
        let own: Vec<&Validation> = all.iter().filter(over).collect();
        let reached = own.iter().filter(|v| v.reached);
        let runs = reached.clone().filter_map(|v| marks.runs.get(&v.own.id));
        let runs: u64 = runs.sum();
        let refused = marks.refused.iter();
        let refused = refused.filter(|id| own.iter().any(|v| v.own.id == **id));
        let [still, longest, off] = stood(week, &edges, &marks.off);
        let faults = faults(week, &reds, &moved, &look);
        let of = |p: &str| faults.iter().filter(|f| f["of"] == p).count();
        // several of one batch were mended in the one time
        let below = faults.iter().filter(|f| f["of"] == "below");
        let mend: BTreeMap<String, f64> = below
            .filter_map(|f| Some((f["batch"].to_string(), f["mend"].as_f64()?)))
            .collect();
        let checks = marks.checks.iter();
        let checks = checks
            .filter(|at| **at > week.0.max(SPARED_FROM) && **at <= to)
            .count();
        let counts = json!({"own": of("own"), "below": of("below"), "elsewhere": of("elsewhere"), "unread": of("unread")});
        let apart: Vec<&Value> = faults.iter().filter(|f| f["of"] != "own").collect();
        out.push(json!({"from": week.0, "to": to, "ended": own.len(), "reached": reached.count(), "runs": runs, "refused": refused.count(),
            "still": still, "longest": longest, "off": off, "faults": counts, "apart": apart, "mend": mend.values().sum::<f64>(), "checks": checks,
            "spared": f64::from(u32::try_from(checks).unwrap_or(u32::MAX)) * SPARED_S}));
    }
    out
}

#[cfg(test)]
mod tests;

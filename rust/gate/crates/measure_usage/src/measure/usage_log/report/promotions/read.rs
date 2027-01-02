// The promotions that the lane's log holds, and the steps that the event logs hold of their checks.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

use super::super::super::super::events::ts;
use super::super::super::phases::each;

pub struct Check {
    pub name: String,
    pub span: (f64, f64),
    pub code: i64,
}

// One run of promotion's checks, by its own runner or, with a `repair`, by the builder that mends a red one.
#[derive(Default)]
pub struct Run {
    pub span: (f64, f64),
    // When the log said how it went: after a red one the runner first asks whether `develop` fails the same tests.
    pub said: f64,
    pub code: i64,
    pub red: Vec<String>,
    pub checks: Vec<Check>,
    pub repair: Option<String>,
    pub attempt: String,
}

// When a repair's builder was started, the repair and the builder's tree.
pub struct Sent {
    pub at: f64,
    pub repair: String,
    pub tree: String,
}

#[derive(Default)]
pub struct Promotion {
    pub id: String,
    pub from: f64,
    // When `develop` held it; none while it is under way, or where it never got there.
    pub to: Option<f64>,
    pub changes: Vec<String>,
    pub runs: Vec<Run>,
    pub sent: Vec<Sent>,
}

impl Promotion {
    pub fn secs(&self) -> f64 {
        self.to.map_or(0.0, |to| to - self.from)
    }

    // Whether a check of it was red or a repair was made for it.
    pub fn problem(&self) -> bool {
        !self.sent.is_empty() || self.runs.iter().any(|r| r.code != 0 || r.repair.is_some())
    }

    // The repairs that it needed, each once.
    pub fn repairs(&self) -> Vec<String> {
        let own = self.runs.iter().filter_map(|r| r.repair.clone());
        let mut all: Vec<String> = self
            .sent
            .iter()
            .map(|s| s.repair.clone())
            .chain(own)
            .collect();
        let mut seen = Vec::new();
        all.retain(|r| {
            !seen.contains(r) && {
                seen.push(r.clone());
                true
            }
        });
        all
    }
}

pub fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}

pub fn texts(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().map(text).collect()
}

// The checks `beside` each other as one; none where there is none.
fn at_once(beside: &[&Value]) -> Option<Value> {
    let mut names: Vec<String> = beside.iter().map(|c| text(&c["target"])).collect();
    names.sort();
    let minutes = beside.iter().filter_map(|c| c["minutes"].as_f64());
    let red = beside.iter().filter_map(|c| c["code"].as_i64());
    let code = red.fold(0, |all, c| if all == 0 { c } else { all });
    (!names.is_empty()).then(|| json!({"target": names.join(" and "), "minutes": minutes.fold(0.0, f64::max), "code": code}))
}

// A `run` line of the promotion taken at `from`, written at `at`. It holds how long each check took and not when: they ran one after another, but
// for those marked `together`, which began at once: these are one check here, named by all of them and as long as the longest. The
// runner's line says how long after the promotion was taken the first began; a repair's was written as the last ended.
fn run(r: &Value, (from, at): (Option<f64>, f64)) -> Run {
    let each = r["checks"].as_array().into_iter().flatten();
    let (beside, mut own): (Vec<&Value>, Vec<&Value>) = each.partition(|c| c["together"] == true);
    let one = at_once(&beside);
    own.extend(&one);
    let took = |c: &Value| c["minutes"].as_f64().unwrap_or(0.0) * 60.0;
    let all: f64 = own.iter().map(|c| took(c)).sum();
    let began = r["setup_minutes"]
        .as_f64()
        .zip(from)
        .map(|(m, from)| from + m * 60.0);
    let mut end = began.map_or(at, |b| at.min(b + all));
    let mut checks = Vec::new();
    for c in own.into_iter().rev() {
        let from = end - took(c);
        checks.push(Check {
            name: text(&c["target"]),
            span: (from, end),
            code: c["code"].as_i64().unwrap_or(0),
        });
        end = from;
    }
    checks.reverse();
    Run {
        span: (end, checks.last().map_or(at, |c| c.span.1)),
        said: at,
        code: r["code"].as_i64().unwrap_or(0),
        red: texts(&r["red"]),
        checks,
        repair: r["repair"].as_str().map(str::to_owned),
        attempt: text(&r["attempt"]),
    }
}

// The promotions of the lane's log `lines`, in the order they began.
pub fn promotions(lines: &str) -> Vec<Promotion> {
    let mut all: BTreeMap<String, Promotion> = BTreeMap::new();
    let rows = lines.lines().filter(|l| l.contains("\"check-"));
    for r in rows.filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
        let id = r["id"].as_str().or(r["batch"].as_str()).unwrap_or_default();
        let Some(at) = r["utc"].as_str().and_then(|t| ts(t).ok()) else {
            continue;
        };
        if r["event"] == "snapshot" && id.starts_with("check-") {
            all.entry(id.to_owned()).or_insert_with(|| Promotion {
                id: id.to_owned(),
                from: at,
                changes: texts(&r["changes"]),
                ..Promotion::default()
            });
            continue;
        }
        let Some(p) = all.get_mut(id) else {
            continue;
        };
        match r["event"].as_str().unwrap_or_default() {
            "run" => {
                let mut run = run(&r, (Some(p.from).filter(|_| p.runs.is_empty()), at));
                // the log's minutes are rounded, and no check began before what stands before it ended
                let floor = p.runs.last().map_or(p.from, |r| r.said);
                run.span.0 = run.span.0.clamp(floor, at);
                for c in &mut run.checks {
                    c.span = (c.span.0.max(floor), c.span.1.max(floor));
                }
                p.runs.push(run);
            }
            "moved" | "promoted" => p.to = Some(at),
            "move" if r["move"] == "dispatch" => p.sent.push(Sent {
                at,
                repair: text(&r["repair"]),
                tree: text(&r["builder"]),
            }),
            _ => {}
        }
    }
    let mut all: Vec<Promotion> = all.into_values().collect();
    all.sort_by(|a, b| a.from.total_cmp(&b.from));
    all
}

// One step that a check logged.
#[derive(Clone)]
pub struct Step {
    pub span: (f64, f64),
    pub kind: String,
    // The suite, the crate or the crates it was about; empty where the log names none.
    pub name: String,
    pub code: i64,
    // Whether a repair's builder ran it, and in which tree.
    pub again: bool,
    pub tree: String,
    // The validation that it is a step of, where it was told apart as the logs were read.
    pub of: Option<String>,
    pub row: Value,
}

impl Step {
    pub fn secs(&self) -> f64 {
        self.span.1 - self.span.0
    }
}

// The step of the event-log line `l`. A `run` step is left out: it opens with its make, whenever the command it is of began.
pub fn step(l: &str) -> Option<Step> {
    if !l.contains("\"Phase\"")
        || !(l.contains("\"check-tier\"") || l.contains("\"promotion-fix\""))
    {
        return None;
    }
    let row: Value = serde_json::from_str(l).ok()?;
    let again = row["make"] == "promotion-fix";
    if !(again || row["make"] == "check-tier") {
        return None;
    }
    logged(row, again)
}

// The step of the event log's `row`, none of another event.
pub fn logged(row: Value, again: bool) -> Option<Step> {
    let kind = text(&row["step"]);
    if row["ev"] != "Phase" || kind == "run" {
        return None;
    }
    let at = |key: &str| ts(row[key].as_str()?).ok();
    let crates = texts(&row["crates"]);
    let name = match (row["name"].as_str(), crates.as_slice()) {
        (Some(name), _) => name.to_owned(),
        (None, [one]) => one.clone(),
        _ => String::new(),
    };
    Some(Step {
        span: (at("t0")?, at("t1")?),
        kind,
        name,
        code: row["code"].as_i64().unwrap_or(0),
        again,
        tree: text(&row["clone"]),
        of: None,
        row,
    })
}

// The steps of every promotion's checks from `since` to `until`, in the order they began.
pub fn steps(common: &Path, (since, until): (f64, f64)) -> Vec<Step> {
    let mut all = Vec::new();
    each(common, (since, until), &mut |text| {
        all.extend(text.lines().filter_map(step))
    });
    all.retain(|s| s.span.1 >= since);
    all.sort_by(|a, b| a.span.0.total_cmp(&b.span.0));
    all
}

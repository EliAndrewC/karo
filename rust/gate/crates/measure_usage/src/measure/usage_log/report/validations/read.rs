// The validations that the logs hold: the batches of the lane's log, and a practice run by the folder that its logs were kept in.
//
// WHAT A BATCH'S STEPS RAN ON is on the `run` line of the lane's log that they fall in: `ran_on`, the name of the whole tree as that run
// began, or on a red one of before 534 T11 `content`, the same. A green one of before then names none, nor does one that a second runner
// ended for a dead one.
//
// THE FOLDER OF A PRACTICE RUN, `<git common dir>/karo-practice-runs/<its name>/`, is what whoever makes the run keeps:
// - `steps.jsonl`, a line for each scripted step: `leg` (one time through validation's steps), `step` (its name), `t0`, `t1` (UTC), `code`
//   (its exit), `tree` (the folder it ran in, as the event log has it); `stage`, one of [`STAGES`], where all of it is of one; `make`, where the
//   event log's lines of it carry that target; and `content`, a name of what it ran on (`git rev-parse HEAD^{tree}`, all being committed),
//   without which nobody can tell a step done again for nothing. A line `{"note": "<text>"}` is told at the head of the report as it is.
// - `karo-events/*.jsonl`, the event logs of the trees that it ran in, whose `Phase` lines are the steps inside those.

use std::collections::BTreeMap;
use std::path::Path;

use karo_os::iso;
use serde_json::{json, Value};

use super::super::super::super::events::ts;
use super::super::super::phases::each;
use super::super::promotions::read::{logged, text, texts, Check, Promotion, Run, Sent, Step};
use super::stages::{self, STAGES};

// The folder under the git common directory that holds the practice runs.
pub const KEPT: &str = "karo-practice-runs";
const STEPS: &str = "steps.jsonl";
// The folder of the tree in which the lane's runner validates a batch.
// PROCESS: NONE (the runner's own folder, read here)
const RUNNERS: &str = "land";
// The one check of a run: a batch's gate is one command, whose steps the event log has.
const GATE: &str = "gate";

// One validation, told by the parts of a promotion.
pub struct Validation {
    pub own: Promotion,
    // Whether `main` held it at its end.
    pub reached: bool,
    // Whether it is over, on `main` or not.
    pub ended: bool,
    // What each of its runs ran on, in their order, null where the log does not name it.
    pub contents: Vec<Value>,
}

impl Validation {
    // Whether it was over by `at`.
    pub fn over(&self, at: f64) -> bool {
        self.ended && self.own.to.is_some_and(|to| to <= at)
    }
}

fn run(span: (f64, f64), code: i64) -> Run {
    let name = GATE.to_owned();
    Run {
        span,
        said: span.1,
        code,
        red: Vec::new(),
        checks: vec![Check { name, span, code }],
        repair: None,
        attempt: String::new(),
    }
}

fn middle(s: &Step) -> f64 {
    f64::midpoint(s.span.0, s.span.1)
}

// The batches of the lane's log `lines`, in the order they began. One that is still open ends with its last line.
pub fn batches(lines: &str) -> Vec<Validation> {
    let mut all: BTreeMap<String, Validation> = BTreeMap::new();
    let rows = lines.lines().filter(|l| l.contains("\"batch\""));
    for r in rows.filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
        let id = text(&r["batch"]);
        let Some(at) = r["utc"].as_str().and_then(|t| ts(t).ok()) else {
            continue;
        };
        if r["event"] == "batch" {
            let own = Promotion {
                id: id.clone(),
                from: at,
                changes: texts(&r["changes"]),
                ..Promotion::default()
            };
            let (reached, ended) = (false, false);
            all.entry(id).or_insert(Validation {
                own,
                reached,
                ended,
                contents: Vec::new(),
            });
            continue;
        }
        // a line written of it later, a repair folded into another batch's, moves no end
        let Some(v) = all.get_mut(&id).filter(|v| !v.ended) else {
            continue;
        };
        v.own.to = Some(at);
        match r["event"].as_str().unwrap_or_default() {
            "run" => {
                // the line is written as the run ends, its minutes rounded to the tenth
                let floor = v.own.runs.last().map_or(v.own.from, |r| r.span.1);
                let from = at - r["minutes"].as_f64().unwrap_or(0.0) * 60.0;
                let mut one = run((from.clamp(floor, at), at), r["code"].as_i64().unwrap_or(0));
                one.red = texts(&r["red"]);
                one.attempt = text(&r["attempt"]);
                v.own.runs.push(one);
                let named = ["ran_on", "content"].iter().map(|k| &r[*k]);
                let named = named.into_iter().find(|c| c.is_string());
                v.contents.push(named.cloned().unwrap_or_default());
            }
            "move" if r["move"] == "dispatch" => v.own.sent.push(Sent {
                at,
                repair: text(&r["repair"]),
                tree: text(&r["builder"]),
            }),
            "landed" => {
                v.ended = true;
                v.reached = r["landed"].as_array().is_some_and(|l| !l.is_empty());
            }
            _ => {}
        }
    }
    let mut all: Vec<Validation> = all.into_values().collect();
    all.sort_by(|a, b| a.own.from.total_cmp(&b.own.from));
    all
}

// The step of the event log's line `l`.
fn event(l: &str) -> Option<Step> {
    if !l.contains("\"Phase\"") {
        return None;
    }
    logged(serde_json::from_str(l).ok()?, false)
}

// Lays on `s` its stage, `own` where that is given, and whether it holds other steps.
fn lay(s: &mut Step, own: Option<&str>) {
    let stage = stages::stage(s);
    s.row["over"] = json!(stages::holds(s));
    s.row["mixed"] = json!(stages::mixed(s));
    s.row["stage"] = json!(own.unwrap_or(stage));
}

// The steps that the event log's `text` has of the runs of `all`, each knowing its batch and its stage.
pub fn steps_of(text: &str, all: &[Validation]) -> Vec<Step> {
    let mut out: Vec<Step> = Vec::new();
    let folder = format!("/{RUNNERS}\"");
    for mut s in text
        .lines()
        .filter(|l| l.contains(&folder))
        .filter_map(event)
    {
        let at = middle(&s);
        let run = |v: &Validation| {
            let mut runs = v.own.runs.iter();
            runs.position(|r| (r.span.0..=r.span.1).contains(&at))
        };
        let found = all.iter().find_map(|v| Some((v, run(v)?)));
        let Some((v, n)) = found.filter(|_| s.tree.rsplit('/').next() == Some(RUNNERS)) else {
            continue;
        };
        s.of = Some(v.own.id.clone());
        s.row["content"] = v.contents[n].clone();
        // what a mended batch does once more is a stage of its own, but for its push
        let more = n > 0 && stages::stage(&s) != "push";
        lay(&mut s, more.then_some("again"));
        out.push(s);
    }
    stages::waits(&mut out);
    out
}

// Those of the event logs under `common` from `since` to `until`, in the order they began.
pub fn steps(common: &Path, (since, until): (f64, f64), all: &[Validation]) -> Vec<Step> {
    let mut out = Vec::new();
    each(common, (since, until), &mut |text| {
        out.extend(steps_of(text, all));
    });
    out.sort_by(|a, b| a.span.0.total_cmp(&b.span.0));
    out
}

// A practice run: each leg of it as a validation, their steps, and what is to be said of the whole.
#[derive(Default)]
pub struct Practice {
    pub legs: Vec<Validation>,
    pub steps: Vec<Step>,
    pub notes: Vec<String>,
}

// The scripted step of the line `row` of `steps.jsonl`.
fn scripted(mut row: Value) -> Option<Step> {
    let at = |key: &str| ts(row[key].as_str()?).ok();
    let span = (at("t0")?, at("t1")?);
    let leg = row["leg"].as_str().map(str::to_owned);
    let leg = leg.unwrap_or_else(|| row["leg"].to_string());
    let (name, tree) = (text(&row["step"]), text(&row["tree"]));
    let stage = STAGES.iter().find(|s| row["stage"] == **s);
    // one that no stage was named of holds steps of several
    row["mixed"] = json!(stage.is_none());
    row["stage"] = json!(stage.unwrap_or(&"others"));
    Some(Step {
        span,
        kind: "script".to_owned(),
        name,
        code: row["code"].as_i64().unwrap_or(0),
        again: false,
        tree,
        of: Some(format!("leg {leg}")),
        row,
    })
}

// The practice run of the `lines` of `steps.jsonl`; `events` shows each of its event logs.
pub fn practice_of(
    lines: &str,
    events: &mut dyn FnMut(&mut dyn FnMut(&str)),
) -> Result<Practice, String> {
    let mut out = Practice::default();
    let mut top: Vec<Step> = Vec::new();
    for (n, l) in lines.lines().enumerate().filter(|l| !l.1.is_empty()) {
        let failed = |why: &str| format!("{STEPS}, line {}: {why}", n + 1);
        let row: Value = serde_json::from_str(l).map_err(|e| failed(&e.to_string()))?;
        if let Some(note) = row["note"].as_str() {
            out.notes.push(note.to_owned());
        } else {
            top.push(scripted(row).ok_or_else(|| failed("its `t0` or `t1` is no time"))?);
        }
    }
    let mut inner: Vec<Step> = Vec::new();
    events(&mut |text| {
        for mut s in text.lines().filter_map(event) {
            let at = middle(&s);
            let own = |t: &&mut Step| {
                t.tree == s.tree
                    && (t.span.0..=t.span.1).contains(&at)
                    && (t.row["make"].is_null() || t.row["make"] == s.row["make"])
            };
            let Some(t) = top.iter_mut().find(own) else {
                continue;
            };
            t.row["over"] = json!(true);
            s.of.clone_from(&t.of);
            s.row["content"] = t.row["content"].clone();
            // what the push's own scripts run is of the push, whatever it is
            lay(&mut s, Some("push").filter(|p| t.row["stage"] == *p));
            inner.push(s);
        }
    });
    stages::waits(&mut inner);
    let mut legs: BTreeMap<String, (f64, f64, i64)> = BTreeMap::new();
    for t in &top {
        let id = t.of.clone().unwrap_or_default();
        let one = legs.entry(id).or_insert((f64::MAX, 0.0, 0));
        *one = (one.0.min(t.span.0), one.1.max(t.span.1), one.2.max(t.code));
    }
    if legs.is_empty() {
        return Err(format!("{STEPS} has no step"));
    }
    for (id, (from, to, code)) in legs {
        let own = Promotion {
            id,
            from,
            to: Some(to),
            runs: vec![run((from, to), code)],
            ..Promotion::default()
        };
        let (reached, ended) = (false, true);
        out.legs.push(Validation {
            own,
            reached,
            ended,
            contents: Vec::new(),
        });
    }
    out.steps = top.into_iter().chain(inner).collect();
    out.steps.sort_by(|a, b| a.span.0.total_cmp(&b.span.0));
    Ok(out)
}

// The names of the practice runs kept under `common`, in their order; a folder that has no steps yet is none.
pub fn kept(common: &Path) -> Vec<String> {
    let all = std::fs::read_dir(common.join(KEPT));
    let all = all.into_iter().flatten().flatten();
    let all = all.filter(|d| d.path().join(STEPS).is_file());
    let mut names: Vec<String> = all
        .map(|d| d.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// The practice run whose logs are in `folder`.
pub fn practice(folder: &Path) -> Result<Practice, String> {
    let at = folder.join(STEPS);
    let lines = std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))?;
    practice_of(&lines, &mut |see| each(folder, (0.0, iso::now()), see))
}

#[cfg(test)]
mod passed_over_tests {
    // Catches a line of no time, of an unknown batch or of an unknown event making or moving a validation, and an event of another kind
    // read as a step.
    // Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
    #[test]
    fn a_line_that_says_nothing_of_a_batch_is_passed_over() {
        let log = [
            r#"{"event":"batch","batch":"b1","utc":"never"}"#,
            r#"{"event":"run","batch":"b2","utc":"2026-01-01T00:00:00Z"}"#,
            r#"{"event":"batch","batch":"b3","utc":"2026-01-01T00:00:00Z"}"#,
            r#"{"event":"noise","batch":"b3","utc":"2026-01-01T00:01:00Z"}"#,
        ]
        .join("\n");
        let all = super::batches(&log);
        assert_eq!((all.len(), all[0].own.runs.len()), (1, 0));
        assert!(super::event(r#"{"ev":"Other"}"#).is_none());
    }
}

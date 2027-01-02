// `make validation-report RUN=<name>` or `SINCE=<utc> [UNTIL=<utc>]`: how long a validation took, the full check that moves `develop` to `main`, and
// what each step of it cost (534 T09). It is the report on promotions ([`super::promotions`]) with validation's steps, its page and its short text
// made by the same code ([`super::as_page`]), of templates that take from the same parts, `.settings/report-parts.*`.
//
// WHAT IS TOLD: a batch by its name (`lane-633`), a practice run by that of the folder that its logs were kept in ([`read::practice`]), or a stretch
// of time: every batch that was over or begun in it, ranked as promotions are, and after them each practice run that ended in it ([`practices`]), by
// its own text. A practice run is told leg by leg: each leg is one time through validation's steps.
//
// A stretch of time has also the last weeks up to its end, side by side ([`weeks`]).
//
// NOTHING HERE STARTS A VALIDATION: it reads logs alone.

use std::path::Path;

use karo_lane_facts::machine_load::processor;
use serde_json::{json, Value};

use super::super::super::shared::iso_of;
use super::super::secs;
use super::as_page::{self, template, Form};
use super::common_of;
use super::promotions::read::{Promotion, Step};
use super::promotions::{join, lane_log, lay_again, machine, ranked, stands_out, whole};
use super::ttt::{page, repairs, Recompiled, Repaired};
use crate::Reply;
use read::Validation;

mod read;
mod stages;
mod weeks;

// The report's command and its two templates.
const FORM: Form = Form {
    command: "validation-report",
    page: "validation-report.html.jinja",
    text: "validation-report.txt.jinja",
    whole: "The report, every step told",
};

// What is told: the kind of report, its name, and what whoever kept a practice run's logs says of them.
struct Told<'a> {
    of: &'static str,
    name: &'a str,
    notes: &'a [String],
}

// Every value that the templates have, of `all` and their steps. In a report of a stretch those that were over in it are ranked, the ones that
// did not reach `main` in tables of their own, since a stage slow in those alone would be seen in no figure else; the ranks name those told; a batch or a practice run asked by its name is told whatever came of it.
fn report(
    what: &Told,
    all: &[Validation],
    steps: &mut Vec<Step>,
    (lo, hi): (f64, f64),
    mend: &dyn Fn(&[String], f64) -> Vec<Repaired>,
) -> Value {
    let window = what.of == "window";
    // one not over by the end is in no figure, so no step of it counts as done again
    let open = |s: &Step| {
        all.iter()
            .any(|v| s.of.as_ref() == Some(&v.own.id) && !v.over(hi))
    };
    steps.retain(|s| !window || !open(s));
    let redone = stages::mark_again(steps, what.of != "practice");
    let steps = &*steps;
    let ended = |v: &&Validation| !window || v.over(hi);
    let off = |v: &&Validation| window && !v.reached;
    let (mut failed, mut done): (Vec<&Promotion>, Vec<&Promotion>) = (Vec::new(), Vec::new());
    for v in all.iter().filter(ended) {
        let of = if off(&v) { &mut failed } else { &mut done };
        of.push(&v.own);
    }
    let open = all.iter().filter(|v| !ended(v));
    let open: Vec<Value> = open
        .map(|v| json!({"id": v.own.id, "from": v.own.from}))
        .collect();
    let (kinds, chosen) = if window {
        let named = |(stage, secs)| ((stage, String::new()), secs);
        let held = |p: &Promotion| stages::held(p, steps).into_iter().map(named).collect();
        let ran = |p: &Promotion| stages::lengths(p, steps).into_iter().map(named).collect();
        let (mut kinds, mut chosen) = (Vec::new(), Vec::new());
        for (of, reached) in [(&mut done, true), (&mut failed, false)] {
            of.sort_by(|a, b| a.secs().total_cmp(&b.secs()));
            let (own, told) = ranked(of, &held);
            for (mut kind, ran) in own.into_iter().zip(ranked(of, &ran).0) {
                join(&mut kind, json!({"ran": ran["rows"], "reached": reached}));
                if reached || kind["count"] != 0 {
                    kinds.push(kind);
                }
            }
            chosen.extend(told);
        }
        (kinds, chosen)
    } else {
        (Vec::new(), done.iter().map(|p| (*p, Vec::new())).collect())
    };
    let ids: Vec<String> = chosen.iter().flat_map(|c| c.0.repairs()).collect();
    let made = mend(&ids, chosen.iter().map(|c| c.0.from).fold(hi, f64::min));
    let mut told = Vec::new();
    for (p, ranks) in &chosen {
        let mut one = whole(p, ranks, steps, &made);
        let reached = all.iter().any(|v| v.own.id == p.id && v.reached);
        let more = json!({"reached": reached, "stages": stages::table(p, steps), "lacks": stages::lacks(p, steps)});
        join(&mut one, more);
        told.push(one);
    }
    let sum = |of: &[&Promotion]| of.iter().map(|p| p.secs()).sum::<f64>();
    let off = json!({"count": failed.len(), "sum": sum(&failed)});
    let mut out = json!({"of": what.of, "name": what.name, "notes": what.notes, "from": lo, "to": hi, "count": done.len(), "sum": sum(&done), "off": off,
        "kinds": kinds, "open": open, "told": told, "redone": redone, "practices": [], "weeks": []});
    join(&mut out, stands_out(&[done, failed].concat(), steps));
    out
}

// The report on the batches of the lane's log: the one `name`, or with none those begun in `span` or over in it, so that of stretches that follow one
// another exactly one has each in its figures.
fn batches(
    root: &Path,
    (common, home): (&Path, &Path),
    (name, span): (&str, (f64, f64)),
    again: Recompiled,
) -> Result<Value, String> {
    let log = lane_log(common)?;
    let mut all = read::batches(&log);
    let one = !name.is_empty();
    let weeks = if one {
        Vec::new()
    } else {
        let see = |changes: &[String], tip: &str| weeks::seen(root, changes, tip);
        let kept = |name: &str| {
            std::fs::read_to_string(common.join("karo-lane/attempts").join(name))
                .unwrap_or_default()
        };
        weeks::table(&log, &all, span.1, (&see, &kept))
    };
    all.retain(|v| {
        if one {
            v.own.id == name
        } else {
            v.own.from < span.1 && (v.own.from >= span.0 || v.ended && v.own.to > Some(span.0))
        }
    });
    let span = match all.first().filter(|_| one) {
        Some(v) => (v.own.from, v.own.to.unwrap_or(v.own.from)),
        None if one => {
            let folder = common.join(read::KEPT).join(name);
            return Err(format!(
                "no validation is called `{name}`: the lane's log has no such batch, and there is no folder {} of a practice run",
                folder.display()
            ));
        }
        None => span,
    };
    let first = all.iter().map(|v| v.own.from).fold(span.0, f64::min);
    let logs = (first, span.1);
    let mut steps = read::steps(common, logs, &all);
    lay_again(&mut steps, (common, None), logs, again)?;
    let mend = |ids: &[String], from: f64| repairs(root, common, home, ids, (from, span.1));
    let what = Told {
        of: if one { "batch" } else { "window" },
        name,
        notes: &[],
    };
    let mut out = report(&what, &all, &mut steps, span, &mend);
    out["weeks"] = json!(weeks);
    Ok(out)
}

// `values` with what the processor was let do from their start to their end, or to `now` where what they tell is not over: the sampler's lines are in
// the shared folder, those of a practice run's hours too.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
fn with_processor(mut values: Value, common: &Path, now: u64) -> Value {
    let at = |k: &str| values[k].as_f64().unwrap_or_default();
    let (from, to) = (at("from"), at("to"));
    let to = if to > from { to } else { secs(now) };
    values["processor"] = processor::told(common, (from, to));
    values
}

fn nobody(_: &[String], _: f64) -> Vec<Repaired> {
    Vec::new()
}

// The report on the practice `run` called `name`; `lay` lays on its steps, of a span, what each compiled again.
fn practice(
    mut run: read::Practice,
    name: &str,
    lay: &dyn Fn(&mut [Step], (f64, f64)) -> Result<(), String>,
) -> Result<Value, String> {
    let from = run.legs.iter().map(|v| v.own.from).fold(f64::MAX, f64::min);
    let to = run.legs.iter().filter_map(|v| v.own.to);
    let span = (from, to.fold(0.0, f64::max));
    lay(&mut run.steps, span)?;
    let what = Told {
        of: "practice",
        name,
        notes: &run.notes,
    };
    let told = report(&what, &run.legs, &mut run.steps, span, &nobody);
    Ok(told)
}

// What git has of a batch of the made-up logs: nothing.
fn unread(_: &[String], _: &str) -> weeks::Seen {
    None
}

// Made-up logs whose answers are known, for the check of the templates and the tests.
const LANE: &str = include_str!("validations/sample-lane.jsonl");
const LANE_STEPS: &str = include_str!("validations/sample-lane-steps.jsonl");
const LEGS: &str = include_str!("validations/sample-legs.jsonl");
const LEG_STEPS: &str = include_str!("validations/sample-leg-steps.jsonl");

// The values of the made-up batches over a stretch, of one of them by itself, of the practice run, and of a stretch with none.
fn samples() -> Vec<Value> {
    let all = read::batches(LANE);
    let mut steps = read::steps_of(LANE_STEPS, &all);
    let lo = all.first().map_or(0.0, |v| v.own.from);
    let span = (lo, lo + 86_400.0);
    let what = |of, name| Told {
        of,
        name,
        notes: &[],
    };
    let run = read::practice_of(LEGS, &mut |see| see(LEG_STEPS)).unwrap_or_default();
    let mut window = report(&what("window", ""), &all, &mut steps, span, &nobody);
    window["processor"] = machine();
    window["weeks"] = json!(weeks::table(LANE, &all, span.1, (&unread, &str::to_owned)));
    let fault =
        json!({"batch": "lane-1", "crate": "rust/a", "of": "below", "at": lo, "mend": 60.0});
    let mut last = fault.clone();
    last["mend"] = Value::Null;
    window["weeks"][0]["apart"] = json!([fault, last]);
    window["practices"] = json!([{"name": "sample", "unread": null, "page": "validation-report.sample", "text": "its text"}, {"name": "x", "unread": "why", "page": null, "text": null}]);
    let mut told = vec![
        window,
        report(
            &what("batch", "lane-1"),
            &all[..1],
            &mut steps,
            span,
            &nobody,
        ),
        practice(run, "sample", &|_, _| Ok(())).unwrap_or_default(),
        report(&what("window", ""), &[], &mut Vec::new(), span, &nobody),
    ];
    told[3]["processor"] = Value::Null;
    told
}

// Each practice run that ended in `span`: its name, its page and its text, both kept as if it had been asked by its name; or why one could not be read,
// whenever it was, since its times are not known then.
fn practices(
    (root, common): (&Path, &Path),
    (span, now): ((f64, f64), u64),
    again: Recompiled,
) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for name in read::kept(common) {
        let folder = common.join(read::KEPT).join(&name);
        let run = match read::practice(&folder) {
            Ok(run) => run,
            Err(why) => {
                out.push(json!({"name": name, "unread": why, "page": null, "text": null}));
                continue;
            }
        };
        let to = run.legs.iter().filter_map(|v| v.own.to);
        let to = to.fold(0.0, f64::max);
        if to <= span.0 || to > span.1 {
            continue;
        }
        let lay = |steps: &mut [Step], of| lay_again(steps, (common, Some(&folder)), of, again);
        let values = with_processor(practice(run, &name, &lay)?, common, now);
        let (page, text) = as_page::part(&FORM, root, common, (&name, &values))?;
        out.push(json!({"name": name, "unread": null, "page": page, "text": text}));
    }
    Ok(out)
}

fn run(
    root: &Path,
    (name, asked): (&str, (&str, &str)),
    home: &Path,
    now: u64,
    again: Recompiled,
) -> Result<String, String> {
    let common = common_of(root)?;
    if name.contains('/') || name.starts_with('.') {
        return Err(format!("RUN={name}: a run is asked by its name, no path"));
    }
    let folder = common.join(read::KEPT).join(name);
    let (own, values) = if name.is_empty() {
        let span = as_page::span(asked.0, asked.1, now)?;
        let own = page::name((&iso_of(span.0), &iso_of(span.1)));
        let mut values = batches(root, (&common, home), ("", span), again)?;
        values["practices"] = json!(practices((root, &common), (span, now), again)?);
        (own, values)
    } else if folder.is_dir() {
        // held against what any tree had made before the run too, as the shared logs have it
        let lay =
            |steps: &mut [Step], span| lay_again(steps, (&common, Some(&folder)), span, again);
        let run = read::practice(&folder)?;
        (name.to_owned(), practice(run, name, &lay)?)
    } else {
        let one = batches(root, (&common, home), (name, (0.0, 0.0)), again)?;
        (name.to_owned(), one)
    };
    let values = with_processor(values, &common, now);
    as_page::write(&FORM, root, &common, (&own, &values), None)
}

// `karo-gate measure validation-report [--root <tree>] --run <name>`, or `--since <utc> [--until <utc>]`, `--text <page>`, `--check`.
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, again: Recompiled) -> Reply {
    let faults = |root: &Path| template::faults(root, [FORM.page, FORM.text], &samples());
    let run =
        |root: &Path, window: (&str, &str), name: &str| run(root, (name, window), home, now, again);
    as_page::named(&FORM, args, ("batch or practice run", &faults), &run)
}

#[cfg(test)]
mod tests;

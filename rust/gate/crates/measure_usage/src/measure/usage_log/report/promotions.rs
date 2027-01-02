// `make promotion-report SINCE=<utc> [UNTIL=<utc>]`: how long each promotion took from its snapshot to its place on `develop`, and what each step
// of it cost (S3354), as `make ttt` tells it of the tasks: a page for the GM, and a short text for a model.
//
// PROMOTIONS WITH A PROBLEM STAND APART from those without: one has a problem where a check of it was red or a repair was made for it. Of each
// kind the 10th percentile, the middle, the 90th and the longest by their whole time are promotions that ran: they are the columns of its table, and
// are told step by step ([`told`], [`laid`]).
//
// THE PROGRAM ONLY COUNTS. Every word, order, table and color is of two templates under `.settings/` ([`super::as_page`]), so that a change of wording
// needs no build. The page is written, named and kept as that of `make ttt` is ([`super::ttt::page`]), which also tells the repair's builder.
// `make validation-report` ([`super::validations`]) tells a validation by the same code.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use karo_lane_facts::machine_load::processor;
use serde_json::{json, Value};

use super::super::super::shared::iso_of;
use super::as_page::{self, template, Form};
use super::ttt::{page, repairs, Recompiled, Repaired};
use super::{common_of, BACK_S};
use crate::Reply;
use read::{Promotion, Step};
use told::Part;

mod idle;
mod laid;
pub(super) mod read;
pub(super) mod told;

// The report's command and its two templates.
const FORM: Form = Form {
    command: "promotion-report",
    page: "promotion-report.html.jinja",
    text: "promotion-report.txt.jinja",
    whole: "The report, every step told",
};

// The four promotions of each kind that are told, by the tenths of the way through the shortest first.
// PROCESS: NONE (the GM's own four ranks, quoted in S3354)
// no setting: "max" is the longest of the promotions told, no effort of a model
const RANKS: [(&str, usize); 4] = [("p10", 1), ("p50", 5), ("p90", 9), ("max", 10)];

// A step is named as far longer than its own middle one from this many times it, this many seconds and this many runs of it on.
// PROCESS: GUESS (check-5119's sync-with-main.sh took 1,204 s, 142 s in its repair; at 3 times a loaded machine alone reaches no list)
const LONG: (f64, f64, usize) = (3.0, 30.0, 3);

// The table's row of the whole time.
// PROCESS: NONE (a name, not a setting)
const WHOLE: (&str, String) = ("whole", String::new());

// From when to when each promotion of the lane's log `lines` that had a problem was under way, for who asks what waited through one
// (`karo_gate_pace`). One that never reached `develop` was over as the next began; the last of the log has no end yet.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
#[must_use]
pub fn with_a_problem(lines: &str) -> Vec<(f64, f64)> {
    let all = read::promotions(lines);
    let next = all.iter().skip(1).map(|p| p.from).chain([f64::INFINITY]);
    let each = all.iter().zip(next).filter(|(p, _)| p.problem());
    each.map(|(p, next)| (p.from, p.to.unwrap_or(next)))
        .collect()
}

// The one of `sorted` that stands `tenths` of the way.
fn at_rank<T>(sorted: &[T], tenths: usize) -> Option<&T> {
    sorted.get((sorted.len() * tenths).div_ceil(10).checked_sub(1)?)
}

// A row of figures: of `each`, in seconds, the four ranks, how many there are and their sum.
fn row(kind: &str, name: &str, mut each: Vec<f64>) -> Value {
    each.sort_by(f64::total_cmp);
    let sum: f64 = each.iter().sum();
    let mut out = json!({"kind": kind, "name": name, "count": each.len(), "sum": sum});
    for (rank, tenths) in RANKS {
        out[rank] = json!(at_rank(&each, tenths));
    }
    out
}

// The kind and the name of a row of the table.
pub(super) type Key = (&'static str, String);

// How the time of one promotion splits into rows of the table, which add up to it.
pub(super) type Split<'a> = &'a dyn Fn(&Promotion) -> BTreeMap<Key, f64>;

// What a part is called in the table: a check that ran again is a row of its own.
fn key(part: &Part) -> Key {
    match part.run {
        Some((0, _)) => ("check", part.name.clone()),
        Some(_) => ("check again", part.name.clone()),
        None => (part.kind, String::new()),
    }
}

// The seconds of each part of `p`.
fn took(p: &Promotion) -> BTreeMap<Key, f64> {
    let mut own = BTreeMap::new();
    for part in told::parts(p) {
        *own.entry(key(&part)).or_default() += part.secs();
    }
    own
}

// The table of the promotions `all`, of one kind: a row for the whole time, then for each part of it, the costliest first. A row has the seconds of the
// promotions `told`, so that each of their columns adds up, and its own four ranks over all that had it.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
fn figures(all: &[&Promotion], told: &[&Promotion], split: Split) -> Vec<Value> {
    let took = |p: &Promotion| {
        let mut own = split(p);
        own.insert(WHOLE, p.secs());
        own
    };
    let mut parts: BTreeMap<(&str, String), Vec<f64>> = BTreeMap::new();
    for (key, secs) in all.iter().flat_map(|p| took(p)) {
        parts.entry(key).or_default().push(secs);
    }
    let told: Vec<_> = told.iter().map(|p| took(p)).collect();
    let parts = parts.into_iter().map(|(key, each)| {
        let mut row = row(key.0, &key.1, each);
        row["told"] = told.iter().map(|own| json!(own.get(&key))).collect();
        row
    });
    let mut rows: Vec<Value> = parts.collect();
    let sum = |v: &Value| v["sum"].as_f64().unwrap_or(0.0);
    // the whole costs as much as all the others, and stands first where one part is all of it
    rows.sort_by(|a, b| {
        let whole = |v: &Value| v["kind"] == WHOLE.0;
        (whole(b).cmp(&whole(a))).then(sum(b).total_cmp(&sum(a)))
    });
    rows
}

// The promotion `p` whole, the `ranks` that it holds.
pub(super) fn whole(p: &Promotion, ranks: &[&str], steps: &[Step], made: &[Repaired]) -> Value {
    let mut parts = Vec::new();
    let mut logs: HashMap<&str, String> = HashMap::new();
    for part in told::parts(p) {
        let own = told::inside(steps, p, &part);
        let at = part.run.map_or("", |r| r.1.attempt.as_str());
        let log = logs
            .entry(at)
            .or_insert_with(|| std::fs::read_to_string(at).unwrap_or_default());
        let builder = made
            .iter()
            .find(|r| part.kind == "builder" && r.id == part.name);
        let bullets = match builder {
            Some(r) => laid::mended(r, part.span),
            None if part.run.is_some() => laid::laid(&own, part.span, log),
            None => Vec::new(),
        };
        parts.push(
            json!({"kind": part.kind, "name": part.name, "secs": part.secs(), "code": part.code,
            "try": part.run.map_or(0, |r| r.0 + 1), "steps": bullets, "cache": laid::cached(&own)}),
        );
    }
    let repairs = p.repairs();
    let own: Vec<&Repaired> = made.iter().filter(|r| repairs.contains(&r.id)).collect();
    let turns: usize = own.iter().map(|r| r.turns).sum();
    let tokens: i64 = own.iter().map(|r| r.tokens).sum();
    let red: Vec<&String> = p.runs.iter().flat_map(|r| &r.red).collect();
    json!({"id": p.id, "ranks": ranks, "problem": p.problem(), "from": p.from, "to": p.to, "secs": p.secs(), "changes": p.changes.len(),
        "runs": p.runs.len(), "red": red, "repairs": repairs, "turns": turns, "tokens": tokens, "model_told": !own.is_empty(),
        "together": together(&[p]), "sum": parts.iter().map(told::secs).sum::<f64>(), "parts": parts})
}

// The promotions that a report on the span tells: those begun in it, and those begun before it that reached `develop` in it or later. Of stretches
// that follow one another exactly one so has each in its figures, that in which it was over; by its beginning alone, one that spans the line between
// two was in neither's.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
fn within(p: &Promotion, (lo, hi): (f64, f64)) -> bool {
    p.from < hi && (p.from >= lo || p.to > Some(lo))
}

// How long changes waited with no promotion under way, before each of the promotions `all` that began in the span: a wait over the line between two
// stretches is so told whole by the one in which it ended. `first` has when the first change of each promotion was committed.
fn idle(
    all: &[Promotion],
    (lo, hi): (f64, f64),
    first: &dyn Fn(&Promotion) -> Option<f64>,
) -> Value {
    let (mut secs, mut count) = (0.0, 0);
    let own = all.windows(2);
    for two in own.filter(|two| two[1].from >= lo && two[1].from < hi) {
        let (Some(end), Some(waited)) = (two[0].to, first(&two[1])) else {
            continue;
        };
        let gap = two[1].from - waited.max(end);
        if gap > 0.0 {
            secs += gap;
            count += 1;
        }
    }
    json!({"secs": secs, "count": count})
}

// The checks of every run, which ran one after another: their time, that of the longest of each run, and so what side by side would save at most.
fn together(all: &[&Promotion]) -> Value {
    let (mut sum, mut longest, mut runs) = (0.0, 0.0, 0);
    for run in all.iter().flat_map(|p| &p.runs) {
        let each = run.checks.iter().map(|c| c.span.1 - c.span.0);
        sum += each.clone().sum::<f64>();
        longest += each.fold(0.0, f64::max);
        runs += 1;
    }
    json!({"runs": runs, "secs": sum, "longest": longest, "saved": sum - longest})
}

// What these steps compiled again: crates that promotion's tree had made before from the same code, and of the same libraries; those that another
// tree had; and those whose own code was the same, a library under them having changed (`karo_gate_pace`'s `recompiled`, laid on each step).
fn twice(steps: &[&Step]) -> Vec<Value> {
    let kinds = ["own", "other", "needed"].into_iter().enumerate();
    let told = |(n, kind): (usize, &str)| {
        let of = |at: usize| {
            steps
                .iter()
                .filter_map(move |s| s.row["again"][n][at].as_f64())
                .sum::<f64>()
        };
        json!({"kind": kind, "count": of(0), "secs": of(1)})
    };
    kinds.map(told).collect()
}

// The compiles that found nothing to do.
fn nothing(steps: &[&Step]) -> Value {
    let own = steps.iter().filter(|s| s.row["compiled"] == 0);
    row("build", "", own.map(|s| s.secs()).collect())
}

// The compiles, test programs and suites of which a run took far longer than the middle one of their own name. A compile that found nothing to
// do is no run of it.
fn long(steps: &[&Step]) -> Vec<Value> {
    let mut by: BTreeMap<(&str, &str), Vec<&Step>> = BTreeMap::new();
    let ran = |s: &&&Step| {
        matches!(&*s.kind, "build" | "test" | "suite")
            && s.row["compiled"] != 0
            && !s.name.is_empty()
    };
    for s in steps.iter().filter(ran) {
        by.entry((&s.kind, &s.name)).or_default().push(s);
    }
    let mut out = Vec::new();
    for ((kind, name), mut own) in by {
        own.sort_by(|a, b| b.secs().total_cmp(&a.secs()));
        let middle = at_rank(&own, 5).map_or(0.0, |s| s.secs());
        let far =
            |s: &&&Step| own.len() >= LONG.2 && s.secs() >= LONG.1 && s.secs() >= LONG.0 * middle;
        let one = |s: &&Step| json!({"from": s.span.0, "secs": s.secs(), "failed": s.failed()});
        let each: Vec<Value> = own.iter().filter(far).map(one).collect();
        if let Some(first) = each.first() {
            out.push(json!({"kind": kind, "name": name, "secs": told::secs(first), "middle": middle, "runs": own.len(), "each": each}));
        }
    }
    out.sort_by(|a, b| told::secs(b).total_cmp(&told::secs(a)));
    out
}

// The promotions that a table's columns are, each with the ranks that it holds.
type Chosen<'a> = Vec<(&'a Promotion, Vec<&'static str>)>;

// Of `done`, the shortest first: the table of those without a problem and of those with one, and the promotions that are its columns.
pub(super) fn ranked<'a>(done: &[&'a Promotion], split: Split) -> (Vec<Value>, Chosen<'a>) {
    let (mut kinds, mut chosen) = (Vec::new(), Chosen::new());
    for problem in [false, true] {
        let own = done.iter().copied().filter(|p| p.problem() == problem);
        let own: Vec<&Promotion> = own.collect();
        let four = RANKS.map(|(rank, tenths)| (rank, at_rank(&own, tenths).copied()));
        let four = four.into_iter().filter_map(|(rank, p)| Some((rank, p?)));
        let four: Vec<(&str, &Promotion)> = four.collect();
        let (heads, each): (Vec<Value>, Vec<&Promotion>) = four
            .iter()
            .map(|(rank, p)| (json!({"rank": rank, "id": p.id}), *p))
            .unzip();
        let rows = figures(&own, &each, split);
        kinds.push(json!({"problem": problem, "count": own.len(), "told": heads, "rows": rows}));
        for (rank, p) in four {
            // one promotion of several ranks is told once
            match chosen.iter_mut().find(|c| c.0.id == p.id) {
                Some(one) => one.1.push(rank),
                None => chosen.push((p, vec![rank])),
            }
        }
    }
    (kinds, chosen)
}

// What stands out in the steps of `done`, and the limits that it is told by.
pub(super) fn stands_out(done: &[&Promotion], steps: &[Step]) -> Value {
    let mut own: Vec<&Step> = Vec::new();
    for p in done {
        for part in told::parts(p) {
            own.extend(told::inside(steps, p, &part));
        }
    }
    // before 2026-12-25 no build's line named its crates: nothing compiled again is known then, which is not that nothing was
    let mut builds = own.iter().filter(|s| s.kind == "build").peekable();
    let named = builds.peek().is_none() || builds.any(|s| s.row["units"].is_array());
    json!({"bare_limit": told::BARE_S, "twice": twice(&own), "crates_named": named, "nothing": nothing(&own),
        "rerun": idle::rerun(done, steps), "alone": idle::lonely(done, steps),
        "long": long(&own), "long_times": LONG.0, "long_secs": LONG.1})
}

// Every value that the templates have, of the promotions of the lane's log `lines` that are [`within`] the span.
// `mend` tells the repairs of the promotions told, from a time on.
fn report(
    (lines, steps): (&str, &[Step]),
    (lo, hi): (f64, f64),
    first: &dyn Fn(&Promotion) -> Option<f64>,
    mend: &dyn Fn(&[String], f64) -> Vec<Repaired>,
) -> Value {
    let mut all = read::promotions(lines);
    let idle = idle(&all, (lo, hi), first);
    all.retain(|p| within(p, (lo, hi)));
    let ended = |p: &&Promotion| p.to.is_some_and(|to| to <= hi);
    let mut done: Vec<&Promotion> = all.iter().filter(ended).collect();
    let open = all.iter().filter(|p| !ended(p));
    let open: Vec<Value> = open.map(|p| json!({"id": p.id, "from": p.from})).collect();
    done.sort_by(|a, b| a.secs().total_cmp(&b.secs()));
    let (kinds, chosen) = ranked(&done, &took);
    let ids: Vec<String> = chosen.iter().flat_map(|c| c.0.repairs()).collect();
    let made = mend(&ids, chosen.iter().map(|c| c.0.from).fold(hi, f64::min));
    let each = chosen.iter();
    let told: Vec<Value> = each
        .map(|(p, ranks)| whole(p, ranks, steps, &made))
        .collect();
    let sum: f64 = done.iter().map(|p| p.secs()).sum();
    let mut out = json!({"from": lo, "to": hi, "count": done.len(), "sum": sum, "kinds": kinds, "idle": idle, "open": open,
        "told": told, "together": together(&done)});
    join(&mut out, stands_out(&done, steps));
    out
}

// `more`'s names and values put into `out`.
pub(super) fn join(out: &mut Value, more: Value) {
    if let (Some(out), Value::Object(more)) = (out.as_object_mut(), more) {
        out.extend(more);
    }
}

// When the first of the changes of each promotion was committed, by the repository `root`: `staging` had something to promote from then on.
fn committed(root: &Path, all: &[Promotion]) -> HashMap<String, f64> {
    let mut words = vec!["log", "--no-walk=unsorted", "--format=%H %ct"];
    words.extend(
        all.iter()
            .flat_map(|p| p.changes.iter().map(String::as_str)),
    );
    // with no commit named, git would tell the last one
    let said = if all.iter().all(|p| p.changes.is_empty()) {
        String::new()
    } else {
        karo_gate_core::record::repo::git(root, &words)
    };
    let of = said.lines().filter_map(|l| l.split_once(' '));
    let of: HashMap<&str, f64> = of.filter_map(|(c, t)| Some((c, t.parse().ok()?))).collect();
    let first = |p: &Promotion| {
        let each = p.changes.iter().filter_map(|c| of.get(c.as_str()).copied());
        each.reduce(f64::min)
    };
    all.iter()
        .filter_map(|p| Some((p.id.clone(), first(p)?)))
        .collect()
}

// A made-up log of a promotion without a problem and of one with, and their steps, for the check of the templates and the tests.
const SAMPLE: (&str, &str) = (
    include_str!("promotions/sample-lane.jsonl"),
    include_str!("promotions/sample-steps.jsonl"),
);
// The day of [`SAMPLE`], 2026-12-31.
// PROCESS: NONE (the date that the made-up lines carry, not a setting)
const DAY: f64 = 1_798_675_200.0;

// A made-up processor whose cap moved, for the check of the templates.
pub(super) fn machine() -> Value {
    let row = json!({"from": "a", "to": "b", "speed": "1.38 GHz", "temperature": "81 C", "cap": "25.0 W"});
    let mut moved = row.clone();
    let more = json!({"low_w": "20", "low": "1.0", "hours": "2.0", "each": [row, row]});
    join(&mut moved, more);
    moved
}

// The values of [`SAMPLE`], every one of them filled; those of it with no step logged; and those of a stretch with no promotion.
fn samples() -> Vec<Value> {
    let steps: Vec<Step> = SAMPLE.1.lines().filter_map(read::step).collect();
    let mend = |ids: &[String], from: f64| -> Vec<Repaired> {
        let under = json!([{"secs": 40.0, "name": "side by side", "under": [{"secs": 40.0, "name": "compiling", "under": []}]},
            {"secs": 20.0, "name": "the model thinking", "under": []}, {"secs": null, "name": "said `no`", "under": []}]);
        // the second runs on into the checks
        let step = |at: f64, secs: f64| json!({"from": from + at, "secs": secs, "name": "reading the code", "turns": 2, "compiles": 1, "tests": 1, "under": under});
        let one = |id: &String| Repaired {
            id: id.clone(),
            turns: 2,
            tokens: 1_500_000,
            steps: vec![step(4500.0, 60.0), step(5000.0, 900.0)],
        };
        ids.iter().map(one).collect()
    };
    let none = |_: &[String], _: f64| Vec::new();
    let first = |p: &Promotion| Some(p.from - 120.0);
    let span = (DAY, DAY + 86_400.0);
    let with = |mut values: Value, processor: Value| {
        values["processor"] = processor;
        values
    };
    vec![
        with(report((SAMPLE.0, &steps), span, &first, &mend), machine()),
        with(report((SAMPLE.0, &[]), span, &first, &none), Value::Null),
        with(report(("", &[]), span, &first, &none), Value::Null),
    ]
}

// The lane's log.
pub(super) fn lane_log(common: &Path) -> Result<String, String> {
    let lines = std::fs::read_to_string(common.join("karo-lane/lane.jsonl"));
    lines.map_err(|e| format!("the lane's log: {e}"))
}

// Lays on each step of the span what it compiled again of the same code, as [`twice`] reads it: by the shared logs, and by those kept in the
// folder `own` where the steps are of a practice run.
pub(super) fn lay_again(
    steps: &mut [Step],
    (common, own): (&Path, Option<&Path>),
    (lo, hi): (f64, f64),
    again: Recompiled,
) -> Result<(), String> {
    let mut again = again(common, own, (lo - BACK_S, hi))?;
    // each build's once: a coverage group that was stopped has two lines of one beginning
    for s in steps {
        let key = (read::text(&s.row["sid"]), read::text(&s.row["t0"]));
        s.row["again"] = json!(again.remove(&key));
    }
    Ok(())
}

fn run(
    root: &Path,
    (since, until): (&str, &str),
    home: &Path,
    now: u64,
    again: Recompiled,
) -> Result<String, String> {
    let common = common_of(root)?;
    let (lo, hi) = as_page::span(since, until, now)?;
    let lines = lane_log(&common)?;
    let mut all = read::promotions(&lines);
    all.retain(|p| within(p, (lo, hi)));
    // one begun before the span is told from its own beginning
    let logs = (all.iter().map(|p| p.from).fold(lo, f64::min), hi);
    let mut steps = read::steps(&common, logs);
    lay_again(&mut steps, (&common, None), logs, again)?;
    let first = committed(root, &all);
    let first = |p: &Promotion| first.get(&p.id).copied();
    let mend = |ids: &[String], from: f64| repairs(root, &common, home, ids, (from, hi));
    let mut values = report((&lines, &steps), (lo, hi), &first, &mend);
    values["processor"] = processor::told(&common, (lo, hi));
    let of = page::name((&iso_of(lo), &iso_of(hi)));
    as_page::write(&FORM, root, &common, (&of, &values), None)
}

// `karo-gate measure promotion-report [--root <tree>] --since <utc> [--until <utc>]`, or `--text <page>`, or `--check` of the templates.
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, again: Recompiled) -> Reply {
    let faults = |root: &Path| template::faults(root, [FORM.page, FORM.text], &samples());
    let run = |root: &Path, window: (&str, &str)| run(root, window, home, now, again);
    as_page::answer(&FORM, args, &faults, &run)
}

#[cfg(test)]
mod tests;

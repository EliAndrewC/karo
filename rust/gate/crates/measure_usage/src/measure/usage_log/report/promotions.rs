// `make promotion-report SINCE=<utc> [UNTIL=<utc>]`: how long each promotion took from its snapshot to its place on `develop`, and what each step
// of it cost (S3354), as `make ttt` tells it of the tasks: a page for the GM, and a short text for a model.
//
// PROMOTIONS WITH A PROBLEM STAND APART from those without: one has a problem where a check of it was red or a repair was made for it. Of each
// kind the 10th percentile, the middle, the 90th and the longest are told step by step ([`told`]), which are promotions that ran, by rank.
//
// THE PROGRAM ONLY COUNTS. Every word, order, table and color is of two templates under `.settings/` ([`template`]), so that a change of wording
// needs no build. The page is written, named and kept as that of `make ttt` is ([`super::ttt::page`]), which also tells the repair's builder.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use super::super::super::events::ts;
use super::super::super::reply;
use super::super::super::shared::{iso_of, since_of};
use super::super::secs;
use super::ttt::{page, repairs, Recompiled, Repaired};
use super::{common_of, BACK_S};
use crate::Reply;
use karo_gate_core::record::args::{parse_with, Spec};
use read::{Promotion, Step};
use told::Part;

mod idle;
mod read;
mod template;
mod told;

// The four promotions of each kind that are told, by the tenths of the way through the shortest first.
// PROCESS: NONE (the GM's own four ranks, quoted in S3354)
const RANKS: [(&str, usize); 4] = [("p10", 1), ("p50", 5), ("p90", 9), ("max", 10)];

// A step is named as far longer than its own middle one from this many times it, this many seconds and this many runs of it on.
// PROCESS: GUESS (check-5119's sync-with-main.sh took 1,204 s, 142 s in its repair; at 3 times a loaded machine alone reaches no list)
const LONG: (f64, f64, usize) = (3.0, 30.0, 3);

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

// What a part is called in the table: a check that ran again is a row of its own.
fn key(part: &Part) -> (&'static str, String) {
    match part.run {
        Some((0, _)) => ("check", part.name.clone()),
        Some(_) => ("check again", part.name.clone()),
        None => (part.kind, String::new()),
    }
}

// The figures of the promotions `all`, of one kind: the whole time, then each part of it, the costliest first.
fn figures(all: &[&Promotion]) -> Vec<Value> {
    let mut parts: BTreeMap<(&str, String), Vec<f64>> = BTreeMap::new();
    for p in all {
        let mut own: BTreeMap<(&str, String), f64> = BTreeMap::new();
        for part in told::parts(p) {
            *own.entry(key(&part)).or_default() += part.secs();
        }
        for (key, secs) in own {
            parts.entry(key).or_default().push(secs);
        }
    }
    let parts = parts.into_iter();
    let mut rows: Vec<Value> = parts.map(|((k, name), each)| row(k, &name, each)).collect();
    let sum = |v: &Value| v["sum"].as_f64().unwrap_or(0.0);
    rows.sort_by(|a, b| sum(b).total_cmp(&sum(a)));
    rows.insert(0, row("whole", "", all.iter().map(|p| p.secs()).collect()));
    rows
}

// The promotion `p` whole, the `ranks` that it holds.
fn whole(p: &Promotion, ranks: &[&str], steps: &[Step], made: &[Repaired]) -> Value {
    let mut parts = Vec::new();
    let mut logs: HashMap<&str, String> = HashMap::new();
    for part in told::parts(p) {
        let own = told::inside(steps, p, &part);
        let at = part.run.map_or("", |r| r.1.attempt.as_str());
        let log = logs
            .entry(at)
            .or_insert_with(|| std::fs::read_to_string(at).unwrap_or_default());
        let bare = part
            .run
            .map(|_| told::bare(&own, part.span))
            .unwrap_or_default();
        let unnamed: f64 = bare.iter().map(told::secs).sum();
        let bare: Vec<Value> = bare
            .into_iter()
            .filter(|b| told::secs(b) > told::BARE_S)
            .collect();
        let builder = made
            .iter()
            .find(|r| part.kind == "builder" && r.id == part.name);
        // its steps that began in this part: the checks that it ran are told as those
        let inside =
            |s: &&Value| (part.span.0..part.span.1).contains(&s["from"].as_f64().unwrap_or(0.0));
        let model: Vec<&Value> = builder
            .iter()
            .flat_map(|r| &r.steps)
            .filter(inside)
            .collect();
        parts.push(json!({"kind": part.kind, "name": part.name, "from": part.span.0, "secs": part.secs(), "code": part.code,
            "try": part.run.map_or(0, |r| r.0 + 1), "steps": told::listed(&own, log), "covered": part.secs() - unnamed,
            "unnamed": unnamed, "bare": bare, "model": model}));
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

// How long changes waited with no promotion under way: `first` has when the first change of each promotion was committed.
fn idle(all: &[Promotion], first: &dyn Fn(&Promotion) -> Option<f64>) -> Value {
    let (mut secs, mut count) = (0.0, 0);
    for two in all.windows(2) {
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

// Every value that the templates have, of the promotions of the lane's log `lines` that began in the span, and of which reached `develop` in it.
// `mend` tells the repairs of the promotions told, from a time on.
fn report(
    (lines, steps): (&str, &[Step]),
    (lo, hi): (f64, f64),
    first: &dyn Fn(&Promotion) -> Option<f64>,
    mend: &dyn Fn(&[String], f64) -> Vec<Repaired>,
) -> Value {
    let mut all = read::promotions(lines);
    all.retain(|p| p.from >= lo && p.from < hi);
    let idle = idle(&all, first);
    let ended = |p: &&Promotion| p.to.is_some_and(|to| to <= hi);
    let mut done: Vec<&Promotion> = all.iter().filter(ended).collect();
    let open = all.iter().filter(|p| !ended(p));
    let open: Vec<Value> = open.map(|p| json!({"id": p.id, "from": p.from})).collect();
    done.sort_by(|a, b| a.secs().total_cmp(&b.secs()));
    let (mut kinds, mut chosen) = (Vec::new(), Vec::<(&Promotion, Vec<&str>)>::new());
    for problem in [false, true] {
        let own = done.iter().copied().filter(|p| p.problem() == problem);
        let own: Vec<&Promotion> = own.collect();
        kinds.push(json!({"problem": problem, "count": own.len(), "rows": figures(&own)}));
        for (rank, tenths) in RANKS {
            let Some(p) = at_rank(&own, tenths) else {
                continue;
            };
            // one promotion of several ranks is told once
            match chosen.iter_mut().find(|c| c.0.id == p.id) {
                Some(one) => one.1.push(rank),
                None => chosen.push((p, vec![rank])),
            }
        }
    }
    let ids: Vec<String> = chosen.iter().flat_map(|c| c.0.repairs()).collect();
    let made = mend(&ids, chosen.iter().map(|c| c.0.from).fold(hi, f64::min));
    let each = chosen.iter();
    let told: Vec<Value> = each
        .map(|(p, ranks)| whole(p, ranks, steps, &made))
        .collect();
    let mut own: Vec<&Step> = Vec::new();
    for p in &done {
        for part in told::parts(p) {
            own.extend(told::inside(steps, p, &part));
        }
    }
    let sum: f64 = done.iter().map(|p| p.secs()).sum();
    json!({"from": lo, "to": hi, "count": done.len(), "sum": sum, "kinds": kinds, "idle": idle, "open": open, "told": told,
        "bare_limit": told::BARE_S, "together": together(&done), "twice": twice(&own), "nothing": nothing(&own),
        "rerun": idle::rerun(&done, steps), "alone": idle::lonely(&done, steps),
        "long": long(&own), "long_times": LONG.0, "long_secs": LONG.1})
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

// The values of [`SAMPLE`], every one of them filled; those of it with no step logged; and those of a stretch with no promotion.
fn samples() -> Vec<Value> {
    let steps: Vec<Step> = SAMPLE.1.lines().filter_map(read::step).collect();
    let mend = |ids: &[String], from: f64| -> Vec<Repaired> {
        let step = json!({"from": from + 4500.0, "secs": 60.0, "name": "reading the code", "turns": 2, "compiles": 1, "tests": 1,
            "rows": [{"name": "the model thinking", "secs": 60.0}], "beside": [{"name": "compiling", "secs": 9.0}]});
        let one = |id: &String| Repaired {
            id: id.clone(),
            turns: 2,
            tokens: 1_500_000,
            steps: vec![step.clone()],
        };
        ids.iter().map(one).collect()
    };
    let none = |_: &[String], _: f64| Vec::new();
    let first = |p: &Promotion| Some(p.from - 120.0);
    let span = (DAY, DAY + 86_400.0);
    vec![
        report((SAMPLE.0, &steps), span, &first, &mend),
        report((SAMPLE.0, &[]), span, &first, &none),
        report(("", &[]), span, &first, &none),
    ]
}

fn run(
    root: &Path,
    (since, until): (&str, &str),
    home: &Path,
    now: u64,
    again: Recompiled,
) -> Result<String, String> {
    let common = common_of(root)?;
    let hi = if until.is_empty() {
        secs(now)
    } else {
        ts(until)?
    };
    let lo = ts(&since_of(since, secs(now))?)?;
    if lo >= hi {
        return Err(format!(
            "SINCE={} is not before its end, {}",
            iso_of(lo),
            iso_of(hi)
        ));
    }
    let lane = common.join("karo-lane");
    let lines = std::fs::read_to_string(lane.join("lane.jsonl"));
    let lines = lines.map_err(|e| format!("the lane's log: {e}"))?;
    let mut steps = read::steps(&common, lo);
    let again = again(&common, (lo - BACK_S, hi))?;
    for s in &mut steps {
        let key = (read::text(&s.row["sid"]), read::text(&s.row["t0"]));
        s.row["again"] = json!(again.get(&key));
    }
    let mut all = read::promotions(&lines);
    all.retain(|p| p.from >= lo && p.from < hi);
    let first = committed(root, &all);
    let first = |p: &Promotion| first.get(&p.id).copied();
    let mend = |ids: &[String], from: f64| repairs(root, &common, home, ids, from);
    let values = report((&lines, &steps), (lo, hi), &first, &mend);
    let (said, note) = template::filled(root, &lane, template::PAGE, &values)?;
    let (text, other) = template::filled(root, &lane, template::TEXT, &values)?;
    let dir = page::dirs(root, &common).swap_remove(0);
    let name = format!("promotions-{}", page::name((&iso_of(lo), &iso_of(hi))));
    let (at, name) = page::put(&dir, &name, (&said, &text))?;
    // the lines above the first empty one are what the command prints
    let mut out = format!("{}\n", text.split("\n\n").next().unwrap_or_default());
    for note in [note, other].into_iter().flatten() {
        let _ = writeln!(out, "\n{note}");
    }
    let _ = writeln!(
        out,
        "\nFor a model, never the page: make promotion-report TEXT={name}"
    );
    let _ = writeln!(out, "\nThe report, every step told: {}", page::link(&at));
    Ok(out)
}

// The short text kept beside the page `name`.
fn kept(root: &Path, name: &str) -> Result<String, String> {
    let dirs = page::dirs(root, &common_of(root)?);
    let file = format!("{name}{}", page::SOURCE);
    let mut found = dirs
        .iter()
        .filter_map(|d| std::fs::read_to_string(d.join(&file)).ok());
    let none = || {
        format!("no page `{name}` is kept: make promotion-report SINCE= prints the name of the one it makes")
    };
    found.next().ok_or_else(none)
}

// `karo-gate measure promotion-report [--root <tree>] --since <utc> [--until <utc>]`, or `--text <page>`, or `--check` of the templates.
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, again: Recompiled) -> Reply {
    let [since, until, root, text] = ["--since", "--until", "--root", "--text"].map(Spec::value);
    let p = match parse_with(args, &[since, until, root, text, Spec::flag("--check")], 0) {
        Ok(p) => p,
        Err(why) => {
            let usage = format!("usage: karo-gate measure promotion-report [--root <tree>] --since 24h|ISO [--until ISO] | --text <page> | --check\n{why}\n");
            return reply(String::new(), usage, 2);
        }
    };
    let root = Path::new(p.text("--root", "."));
    let window = (p.text("--since", "24h"), p.text("--until", ""));
    let said = if p.on("--check") {
        let faults = template::faults(root, &samples());
        if faults.is_empty() {
            Ok("promotion-report: its two templates read and fill\n".to_owned())
        } else {
            Err(faults.join("\n"))
        }
    } else if p.text("--text", "").is_empty() {
        run(root, window, home, now, again)
    } else {
        kept(root, p.text("--text", ""))
    };
    match said {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(String::new(), format!("promotion-report: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;

// The stages of a validation: which one each logged step is of, how long each held the validation, what ran beside it, what it waited for and
// what it did again.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use super::super::promotions::read::{Promotion, Step};
use super::super::promotions::told::{parts, secs};

// Every stage, in the order that validation comes to them.
pub const STAGES: [&str; 11] = [
    "forming", "fixes", "tools", "lint", "coverage", "tests", "suites", "others", "repair",
    "again", "push",
];
// The time in which no step was logged.
const BARE: &str = "bare";

// The steps that wait for what another one has.
const WAITS: [&str; 2] = ["slot-wait", "lock-wait"];
// Those beside them of which a second one is no work done again: they check nothing, but for `guard-cases`, the cases that a hook suite hands to
// one program. Its line names the program and not the suite, so those of two suites read alike; the suite itself is counted.
const KEEPING: [&str; 10] = [
    "slot-tell",
    "slot-small",
    "kept-read",
    "times-back",
    "times-kept",
    "shared-began",
    "shared-back",
    "cache-stop",
    "cover-read",
    "guard-cases",
];

// One stage beside another for less than this is not told.
// PROCESS: GUESS (the ends of two steps logged by different programs)
const BESIDE_S: f64 = 1.0;

fn waiting(s: &Step) -> bool {
    WAITS.contains(&&*s.kind)
}

fn works(s: &Step) -> bool {
    !waiting(s) && !KEEPING.contains(&&*s.kind)
}

// The stage of a logged step, by its kind, what ran it and the target that it was run for.
pub fn stage(s: &Step) -> &'static str {
    let phase = |word: &str| s.kind == "static" && s.name.starts_with(word);
    match &*s.kind {
        "tool-build" => "tools",
        "push" | "after-push" => "push",
        _ if s.row["make"] == "lint-fix" => "fixes",
        "lint" => "lint",
        "cover-run" | "cover-build" | "cover-read" => "coverage",
        "test" | "test-standing" | "build" => "tests",
        "suite" | "guard-cases" | "suite-pick" | "suite-checks" | "hooks-test" => "suites",
        _ if phase("rust lint") => "lint",
        _ if phase("rust cover") => "coverage",
        _ if s.row["make"] == "hooks-test" => "suites",
        _ => "others",
    }
}

// Whether other steps are logged inside it, so that it covers nothing itself.
pub fn holds(s: &Step) -> bool {
    match s.row["src"].as_str().unwrap_or_default() {
        "land" | "gate" => !matches!(
            &*s.kind,
            "push" | "after-push" | "claims" | "counters-inert" | "reference"
        ),
        "preflight" => true,
        "static" => ["rust lint", "rust cover", "rust format"]
            .iter()
            .any(|w| s.name.starts_with(w)),
        _ => false,
    }
}

// Whether it holds steps of several stages, and so speaks for none.
pub fn mixed(s: &Step) -> bool {
    let whole = matches!(s.row["src"].as_str(), Some("land" | "gate"));
    whole && holds(s) && !matches!(&*s.kind, "hooks-test" | "preflight")
}

// Gives each wait that names nothing its stage: the tools' where it was for a build of them, else that of lint or of coverage where one alone of
// the two was under way.
pub fn waits(steps: &mut [Step]) {
    let under = |s: &&Step| s.over() && (s.row["stage"] == "lint" || s.row["stage"] == "coverage");
    let holders: Vec<Step> = steps.iter().filter(under).cloned().collect();
    for s in steps.iter_mut() {
        if !waiting(s) || s.row["stage"] != "others" {
            continue;
        }
        let middle = f64::midpoint(s.span.0, s.span.1);
        let on = |h: &&Step| h.tree == s.tree && (h.span.0..=h.span.1).contains(&middle);
        let mut on = holders.iter().filter(on);
        if s.row["wide"].is_string() {
            s.row["stage"] = json!("tools");
        } else if let (Some(one), None) = (on.next(), on.next()) {
            s.row["stage"] = one.row["stage"].clone();
        }
    }
}

// An earlier step: when it ended, whether it had failed, its content and what it was of.
type Before = (f64, bool, Value, Option<String>);

// Marks each step that had been done before in the same report: `known` where both ran on the same content, not so where the logs do not name
// what one of them ran on, which is never asked of two batches (`apart`), taken from different work; with when the earlier one ended and whether it had failed. A step
// that ran before, in the same batch where `apart`, on another content is marked `edited`: a content is named for the whole tree, so the edit may not have touched what the step
// reads, and the logs cannot say. Tells how many of each and their time, by name the
// costliest first.
pub fn mark_again(steps: &mut [Step], apart: bool) -> Value {
    let mut seen: BTreeMap<(String, String, String), Vec<Before>> = BTreeMap::new();
    let mut by: BTreeMap<(String, String), (u64, f64, u64)> = BTreeMap::new();
    let (mut unknown, mut red, mut edited) = ((0, 0.0), (0, 0.0), (0, 0.0));
    // they stand in the order they began
    for s in steps.iter_mut() {
        s.row["same"] = Value::Null;
        s.row["edited"] = json!(false);
        if !works(s) {
            continue;
        }
        let content = s.row["content"].clone();
        let key = (s.kind.clone(), s.name.clone(), s.row["crates"].to_string());
        let before = seen.entry(key).or_default();
        let ended = before.iter().filter(|b| b.0 <= s.span.0);
        let known = |b: &&Before| !content.is_null() && b.2 == content;
        let same = ended.clone().rfind(known);
        let open = |b: &&Before| content.is_null() || b.2.is_null();
        let mut own = ended.clone().filter(|b| !apart || b.3 == s.of);
        let maybe = own.clone().rfind(open);
        if let Some((end, failed, ..)) = same.or(maybe) {
            s.row["same"] = json!({"known": same.is_some(), "ended": end, "failed": failed});
            if !s.over() && same.is_none() {
                unknown = (unknown.0 + 1, unknown.1 + s.secs());
            } else if !s.over() {
                let one = by.entry((s.kind.clone(), s.name.clone())).or_default();
                *one = (one.0 + 1, one.1 + s.secs(), one.2 + u64::from(*failed));
                if *failed {
                    red = (red.0 + 1, red.1 + s.secs());
                }
            }
        } else if !s.over() && own.next().is_some() {
            s.row["edited"] = json!(true);
            edited = (edited.0 + 1, edited.1 + s.secs());
        }
        before.push((s.span.1, s.failed(), content, s.of.clone()));
    }
    let count: u64 = by.values().map(|v| v.0).sum();
    let sum = total(by.values().map(|v| v.1));
    let each = by.into_iter();
    let mut each: Vec<Value> = each
        .map(|((kind, name), (n, s, r))| json!({"kind": kind, "name": name, "count": n, "secs": s, "red": r}))
        .collect();
    each.sort_by(|a, b| secs(b).total_cmp(&secs(a)));
    json!({"count": count, "secs": sum, "red": red.0, "red_secs": red.1, "unknown": unknown.0, "unknown_secs": unknown.1,
        "edited": edited.0, "edited_secs": edited.1, "each": each})
}

// The stage of a part in which no check ran.
fn between(kind: &str) -> &'static str {
    match kind {
        "setup" => "forming",
        "move" => "push",
        _ => "repair",
    }
}

// The steps of `p`, but for one that holds steps of several stages.
fn of<'a>(p: &Promotion, steps: &'a [Step]) -> Vec<&'a Step> {
    let own = steps.iter().filter(|s| s.of.as_ref() == Some(&p.id));
    own.filter(|s| s.row["mixed"] != true || !s.over())
        .collect()
}

fn staged(s: &Step) -> &str {
    s.row["stage"].as_str().unwrap_or_default()
}

// Which stage held `p` at each moment, so that the times add up to its whole. Of several at once it is the one whose running steps end last, as
// the validation goes on only when that is done; a step that holds others speaks for its stage where a step of that stage runs too, or no
// step but such a one does.
pub fn held(p: &Promotion, steps: &[Step]) -> BTreeMap<&'static str, f64> {
    let own = of(p, steps);
    let mut out: BTreeMap<&'static str, f64> = BTreeMap::new();
    for part in parts(p) {
        if part.run.is_none() {
            *out.entry(between(part.kind)).or_default() += part.secs();
            continue;
        }
        let mut edges: Vec<f64> = own.iter().flat_map(|s| [s.span.0, s.span.1]).collect();
        edges.retain(|at| (part.span.0..=part.span.1).contains(at));
        edges.extend([part.span.0, part.span.1]);
        edges.sort_by(f64::total_cmp);
        for two in edges.windows(2) {
            let on = own
                .iter()
                .filter(|s| s.span.0 <= two[0] && s.span.1 >= two[1]);
            let on: Vec<&Step> = on.copied().collect();
            let real = on.iter().filter(|s| !s.over()).map(|s| staged(s));
            let real: BTreeSet<&str> = real.collect();
            let may = on
                .iter()
                .filter(|s| real.is_empty() || real.contains(staged(s)));
            let last = may.max_by(|a, b| a.span.1.total_cmp(&b.span.1));
            let last = last.and_then(|s| STAGES.iter().find(|n| **n == staged(s)));
            *out.entry(last.copied().unwrap_or(BARE)).or_default() += two[1] - two[0];
        }
    }
    out
}

// `spans` with those that touch made one.
fn joined(mut spans: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (from, to) in spans {
        match out.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => out.push((from, to)),
        }
    }
    out
}

// The sum of `each`, that of none being 0 and not the -0 of `sum`.
fn total(each: impl Iterator<Item = f64>) -> f64 {
    each.fold(0.0, |a, b| a + b)
}

// How long a span of `a` and one of `b` ran at once.
fn both(a: &[(f64, f64)], b: &[(f64, f64)]) -> f64 {
    let each = a
        .iter()
        .flat_map(|x| b.iter().map(|y| x.1.min(y.1) - x.0.max(y.0)));
    total(each.filter(|s| *s > 0.0))
}

// When each stage of `p` ran, by its steps wherever they ran and by the parts in which no check did.
fn spans<'a>(p: &Promotion, own: &[&'a Step]) -> BTreeMap<&'a str, Vec<(f64, f64)>> {
    let mut spans: BTreeMap<&str, Vec<(f64, f64)>> = BTreeMap::new();
    for s in own {
        spans.entry(staged(s)).or_default().push(s.span);
    }
    for part in parts(p).iter().filter(|q| q.run.is_none()) {
        spans.entry(between(part.kind)).or_default().push(part.span);
    }
    let each = spans.into_iter();
    each.map(|(k, v)| (k, joined(v))).collect()
}

// How long each stage of `p` ran, whatever ran beside it: unlike what each held it up, these do not add up to the whole.
pub fn lengths(p: &Promotion, steps: &[Step]) -> Vec<(&'static str, f64)> {
    let spans = spans(p, &of(p, steps));
    let each = STAGES.into_iter();
    each.filter_map(|name| Some((name, spans.get(name).map(|at| both(at, at))?)))
        .collect()
}

// The table of `p`: a row for each stage, one with no step too, and one for the time that no step covers.
pub fn table(p: &Promotion, steps: &[Step]) -> Vec<Value> {
    let own = of(p, steps);
    let spans = spans(p, &own);
    let held = held(p, steps);
    let row = |name: &'static str| {
        let time = held.get(name).copied().unwrap_or(0.0);
        let at = spans.get(name).cloned().unwrap_or_default();
        let from = at.first().map(|s| s.0);
        let mine = own.iter().filter(|s| staged(s) == name && !s.over());
        let mine: Vec<&&Step> = mine.collect();
        let others = spans.iter().filter(|(k, _)| **k != name);
        let mut beside: Vec<Value> = others
            .map(|(k, b)| json!({"name": k, "secs": both(&at, b)}))
            .filter(|b| secs(b) >= BESIDE_S)
            .collect();
        beside.sort_by(|a, b| secs(b).total_cmp(&secs(a)));
        let before = own.iter().filter(|s| !s.over() && staged(s) != name);
        let before = before.filter(|s| from.is_some_and(|from| s.span.1 <= from));
        let after = before.max_by(|a, b| a.span.1.total_cmp(&b.span.1));
        let after = after.map(|s| json!({"kind": s.kind, "name": s.name}));
        let sum = |test: &dyn Fn(&Step) -> bool| {
            let each = mine.iter().filter(|s| test(s)).map(|s| s.secs());
            json!({"count": each.clone().count(), "secs": total(each)})
        };
        json!({"name": name, "ran": from.is_some() || time > 0.0, "from": from, "to": at.last().map(|s| s.1), "secs": both(&at, &at), "held": time,
            "steps": mine.len(), "failed": sum(&Step::failed), "waits": sum(&waiting), "beside": beside, "after": after,
            "again": sum(&|s| s.row["same"]["known"] == true), "unknown": sum(&|s| s.row["same"]["known"] == false),
            "edited": sum(&|s| s.row["edited"] == true)})
    };
    STAGES.into_iter().chain([BARE]).map(row).collect()
}

// What the logs of `p` do not hold: its stages with no step, how many of its steps name no content, and its trees where there is more than one.
pub fn lacks(p: &Promotion, steps: &[Step]) -> Value {
    let own = of(p, steps);
    let work = own.iter().filter(|s| !s.over() && works(s));
    let bare = work.clone().filter(|s| s.row["content"].is_null());
    let trees: BTreeSet<&str> = own.iter().map(|s| &*s.tree).collect();
    let rows = table(p, steps).into_iter();
    let idle = rows.filter(|r| r["ran"] == false && r["name"] != BARE);
    let idle: Vec<Value> = idle.map(|r| r["name"].clone()).collect();
    json!({"stages": idle, "content": bare.count(), "steps": work.count(), "trees": trees})
}

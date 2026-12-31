// What a promotion's checks may have done for nothing: a suite or a test program run once more after it had passed, and the time that one step of
// a check ran by itself. The logs say neither what a step ran on nor what else was ready to run, so both are told as the most there can be.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::read::{Promotion, Step};
use super::told::{inside, parts, secs, Part};

// A check that ran one thing by itself is told by name where ending that would save this many seconds or more.
// PROCESS: GUESS (that of a step far longer than its own middle one, `LONG`)
const TOLD_S: f64 = 30.0;

// The suites and test programs that ran once more in the promotion where they had passed: how many, and by name, the costliest first.
pub fn rerun(all: &[&Promotion], steps: &[Step]) -> Value {
    let mut by: BTreeMap<(&str, &str), (u64, f64)> = BTreeMap::new();
    for p in all {
        let mut passed: BTreeMap<(&str, &str), bool> = BTreeMap::new();
        for part in parts(p) {
            let own = inside(steps, p, &part).into_iter();
            for s in own.filter(|s| matches!(&*s.kind, "suite" | "test") && !s.name.is_empty()) {
                let key = (&*s.kind, &*s.name);
                if passed.insert(key, !s.failed()) == Some(true) {
                    let one = by.entry(key).or_default();
                    *one = (one.0 + 1, one.1 + s.secs());
                }
            }
        }
    }
    let count: u64 = by.values().map(|v| v.0).sum();
    let sum: f64 = by.values().map(|v| v.1).sum();
    let each = by.into_iter();
    let mut each: Vec<Value> = each
        .map(|((kind, name), (n, s))| json!({"kind": kind, "name": name, "count": n, "secs": s}))
        .collect();
    each.sort_by(|a, b| secs(b).total_cmp(&secs(a)));
    json!({"count": count, "secs": sum, "each": each})
}

// The seconds that each of `steps`, by their start, ran with no other of them beside it.
fn alone<'a>(steps: &[&'a Step]) -> Vec<(&'a Step, f64)> {
    let mut edges: Vec<f64> = steps.iter().flat_map(|s| [s.span.0, s.span.1]).collect();
    edges.sort_by(f64::total_cmp);
    let mut out: Vec<(&Step, f64)> = steps.iter().map(|s| (*s, 0.0)).collect();
    for two in edges.windows(2) {
        let mut on = out
            .iter_mut()
            .filter(|(s, _)| s.span.0 <= two[0] && s.span.1 >= two[1]);
        if let (Some(one), None) = (on.next(), on.next()) {
            one.1 += two[1] - two[0];
        }
    }
    out
}

// How long the check `part` of `p` ran one step by itself, that step, and the most that running it beside the others would save: a check takes no less
// than its longest step. None for a check of fewer steps than two.
fn lone(p: &Promotion, part: &Part, steps: &[Step]) -> Option<Value> {
    let own: Vec<&Step> = inside(steps, p, part)
        .into_iter()
        .filter(|s| !s.over())
        .collect();
    let longest = own.iter().map(|s| s.secs()).fold(0.0, f64::max);
    let each = alone(&own);
    let sum: f64 = each.iter().map(|e| e.1).sum();
    let (most, by) = each
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|_| own.len() > 1)?;
    let saved = sum.min(part.secs() - longest).max(0.0);
    Some(
        json!({"id": p.id, "check": part.name, "from": part.span.0, "secs": sum, "saved": saved, "whole": part.secs(),
        "kind": most.kind, "name": most.name, "most": by}),
    )
}

// That of every check of `all`: the sums, and those checks by name that it cost the most.
pub fn lonely(all: &[&Promotion], steps: &[Step]) -> Value {
    let mut each: Vec<Value> = Vec::new();
    for p in all {
        each.extend(parts(p).iter().filter_map(|part| lone(p, part, steps)));
    }
    let saved = |v: &Value| v["saved"].as_f64().unwrap_or(0.0);
    let sums = json!({"count": each.len(), "secs": each.iter().map(secs).sum::<f64>(), "saved": each.iter().map(saved).sum::<f64>()});
    each.retain(|v| saved(v) >= TOLD_S);
    each.sort_by(|a, b| saved(b).total_cmp(&saved(a)));
    json!({"sums": sums, "each": each, "least": TOLD_S})
}

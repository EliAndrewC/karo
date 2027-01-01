// THE FIGURES OF A LOOK'S TASKS SPLIT BY THE POWER CAP they were built under: on the evening of 2026-12-31 the processor ran at 0.55 GHz under
// 18 W and at 1.39 under 25, and one mean over all the hours showed its reader neither.
//
// A task stands by the mean cap while its own steps ran. One with no step, or no sample, stands on neither side.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

use std::collections::BTreeMap;
use std::fmt::Write as _;

use karo_lane_facts::machine_load::LOW_W;
use serde_json::{json, Value};

use super::limits::Limit;

#[expect(clippy::cast_precision_loss, reason = "a count of tasks")]
fn mean(of: &[f64]) -> f64 {
    of.iter().sum::<f64>() / of.len() as f64
}

// How many tasks of `row` were built at [`LOW_W`] or less and how many above it, and the mean a task of each limited figure on either side; null
// where one side has none.
#[must_use]
pub fn read(row: &Value, limits: &[Limit]) -> Value {
    let tasks = row["tasks"].as_array().map_or(&[][..], Vec::as_slice);
    let side = |low: bool| -> Vec<&Value> {
        let is = |t: &&Value| t["cap_w"].as_f64().is_some_and(|w| (w <= LOW_W) == low);
        tasks.iter().filter(is).collect()
    };
    let (low, high) = (side(true), side(false));
    if low.is_empty() || high.is_empty() {
        return Value::Null;
    }
    let of = |side: &[&Value], name: &str| {
        let each: Vec<f64> = side
            .iter()
            .filter_map(|t| t["figures"][name].as_f64())
            .collect();
        (!each.is_empty()).then(|| (mean(&each) * 10.0).round() / 10.0)
    };
    let each = limits.iter().filter_map(|l| {
        let (a, b) = (of(&low, &l.name)?, of(&high, &l.name)?);
        (a > 0.0 || b > 0.0).then(|| (l.name.clone(), [a, b]))
    });
    json!({"low": low.len(), "high": high.len(), "figures": each.collect::<BTreeMap<_, _>>()})
}

// The part of the page: nothing where all tasks were built under like caps.
#[must_use]
pub fn part(row: &Value) -> String {
    let by = &row["by_cap"];
    let Some(figures) = by["figures"].as_object() else {
        return String::new();
    };
    let mut out = format!(
        "\nTWO POWER CAPS: {} tasks were built at {LOW_W} W or less and {} above it, where the processor runs up to twice as fast or more. A time of the first is not laid to its task before it is held against the second:\n\n| a task, at the mean | at {LOW_W} W or less | above |\n|---|---|---|\n",
        by["low"], by["high"]
    );
    for (name, of) in figures {
        let _ = writeln!(out, "| {name} | {} | {} |", of[0], of[1]);
    }
    out
}

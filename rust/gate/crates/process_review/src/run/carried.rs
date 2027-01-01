// THE FINDINGS CARRIED OVER: what a run's limit left unasked is kept in its closing row, with its words and the lines it is about, and stands at the
// head of the next run under the names `K1`, `K2` and on.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply

use serde_json::{json, Value};

use super::{filed, page, tokens, Settings};

fn all(of: &[Value]) -> impl Iterator<Item = &Value> {
    of[0]["carried"].as_array().into_iter().flatten()
}

// The finding carried over that the run `of` calls `id`.
#[must_use]
pub fn entry<'a>(of: &'a [Value], id: &str) -> Option<&'a Value> {
    all(of).find(|c| c["id"] == id)
}

// What the next run takes over from the rows `before` it: what the last closed run kept, named anew.
#[must_use]
pub fn taken(before: &[Value]) -> Vec<Value> {
    let last = before.iter().rev().find(|r| r["closed"] == true);
    let kept = last.and_then(|r| r["carried"].as_array());
    kept.into_iter()
        .flatten()
        .enumerate()
        .map(|(n, c)| {
            let mut c = c.clone();
            c["id"] = json!(format!("K{}", n + 1));
            c
        })
        .collect()
}

// What makes two findings of two runs one: the step, or the question of a report. A line a report numbers has neither, its number being another's the next day.
fn key(c: &Value) -> Option<String> {
    if let Some(step) = c["item"]["step"].as_str() {
        return Some(format!("step {step}"));
    }
    if c["item"].is_object() || c["landed"].is_object() {
        return None;
    }
    Some(format!(
        "question {} {}",
        c["report"].as_str()?,
        c["was"].as_str()?
    ))
}

// The finding `id` of the run `of` as it would be carried over.
fn kept(of: &[Value], id: &str) -> Value {
    if let Some(c) = entry(of, id) {
        let mut c = c.clone();
        c["runs"] = json!(c["runs"].as_u64().unwrap_or(0) + 1);
        return c;
    }
    let item = filed::item(of, id);
    let mut reports = of[0]["reports"].as_array().into_iter().flatten();
    let report = reports.find(|r| super::words(&r["ids"]).iter().any(|i| i == id));
    let landed = of[0]["landed"].as_array().into_iter().flatten();
    json!({
        "id": id,
        "was": id,
        "said": of.iter().find_map(|r| r["answers"][id].as_str()),
        "report": report.map(|r| &r["name"]),
        "file": report.map(|r| &r["file"]),
        "item": item,
        "behind": filed::behind(of, id),
        "first": filed::leads(of, id),
        "landed": landed.into_iter().find(|l| l["task"] == id),
        "runs": 1,
    })
}

// The findings of the run `of` in the order they are asked: those carried over first, in the order they were kept, then `fresh`. One carried over that
// is called wrong again is asked once, at its place at the head.
#[must_use]
pub fn at_head(of: &[Value], fresh: Vec<String>) -> Vec<String> {
    let old: Vec<&Value> = all(of).collect();
    let keys: Vec<String> = old.iter().filter_map(|c| key(c)).collect();
    let fresh = fresh.into_iter().filter(|id| {
        let mut now = kept(of, id);
        now["was"] = json!(id);
        key(&now).is_none_or(|k| !keys.contains(&k))
    });
    let head = old
        .iter()
        .filter_map(|c| c["id"].as_str().map(str::to_owned));
    head.chain(fresh).collect()
}

// Ends the run `of` in `row`: whether its limit was met, and what it had not asked about.
pub fn close(set: &Settings, of: &[Value], row: &mut Value) {
    #[allow(
        clippy::cast_precision_loss,
        reason = "the count is far under 2^52, compared whole"
    )]
    let limited = tokens(of) as f64 >= set.number("tokens");
    row["limited"] = json!(limited);
    let left: Vec<Value> = page::carried_on(of).iter().map(|id| kept(of, id)).collect();
    row["carried"] = json!(left);
}

// One line on a finding carried over.
#[must_use]
pub fn told(c: &Value) -> String {
    let word = |k: &str| c[k].as_str().unwrap_or_default();
    let step = c["item"]["step"]
        .as_str()
        .map_or_else(String::new, |s| format!(" `{s}`"));
    let text = c["file"]
        .as_str()
        .map_or_else(String::new, |f| format!("; its report's text: {f}"));
    format!(
        "- {}: {} of the report {}{step}, {}; waiting for {} runs{text}\n",
        word("id"),
        word("was"),
        word("report"),
        word("said"),
        c["runs"]
    )
}

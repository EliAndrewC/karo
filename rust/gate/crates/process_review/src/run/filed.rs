// WHAT A RUN FILES, chosen by the program: the removals first, then the tasks of a report that leads ([`leads`]), then those whose steps lose the largest share of a day, all of them, the
// ones left by the run before among them. Past the week's soft cap, or once over half of the last ten did not help, it files none. What is left over
// stands on the page. Answers with one title are one task.
//
// A finding on a file of the GM's own is no task: it is told to them, whatever the cap, and the page has it. One that names a line of ours as well is
// filed too, for our part alone.
// PROCESS: PROCESS_REVIEWED_DAILY.start_load_read_monthly
//
// Each is left for promotion's runner to file (`karo_lane_facts::watch_filing`), as a note where a task of the same step stands open.
// PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks

use karo_lane_facts::shown;
use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::{carried, landed, rows, words, Place, Settings, CAUSE};

// The numbered line `id` of the run `of`; of a finding carried over, the line it was.
#[must_use]
pub fn item<'a>(of: &'a [Value], id: &str) -> Option<&'a Value> {
    if let Some(c) = carried::entry(of, id) {
        return Some(&c["item"]).filter(|i| i.is_object());
    }
    of[0]["items"].as_array()?.iter().find(|i| i["id"] == id)
}

// Whether `id` is a question of a report that leads (`first` in the settings): what a run left of it over is kept till it is filed, since one read once
// a month is not asked again the next day. So are the bugs filed against those fixed.
// PROCESS: PROCESS_REVIEWED_DAILY.bugs_against_fixes
// PROCESS: PROCESS_REVIEWED_DAILY.start_load_read_monthly
#[must_use]
pub fn leads(of: &[Value], id: &str) -> bool {
    if let Some(c) = carried::entry(of, id) {
        return c["first"] == true;
    }
    let mut reports = of[0]["reports"].as_array().into_iter().flatten();
    item(of, id).is_none()
        && reports.any(|r| r["first"] == true && words(&r["ids"]).iter().any(|i| i == id))
}

// The larger of the shares of a day's step time and of its tokens that `item` loses.
#[must_use]
pub fn share(item: &Value, of: &[Value]) -> f64 {
    let total = of[0]["total"].as_f64().filter(|t| *t > 0.0);
    let time = total.map_or(0.0, |t| item["loss_s"].as_f64().unwrap_or_default() / t);
    time.max(item["tokens_share"].as_f64().unwrap_or_default())
}

// The lines of the run `of` that the finding `id` is about: its own; or, of a question on a report that numbers its own lines, those its answer names.
#[must_use]
pub fn behind<'a>(of: &'a [Value], id: &str) -> Vec<&'a Value> {
    if let Some(own) = item(of, id) {
        return vec![own];
    }
    if let Some(c) = carried::entry(of, id) {
        return c["behind"].as_array().into_iter().flatten().collect();
    }
    let said = of.iter().find_map(|r| r["answers"][id].as_str());
    let named: Vec<&str> = said
        .unwrap_or_default()
        .split(|c: char| !c.is_alphanumeric())
        .collect();
    let items = of[0]["items"].as_array().into_iter().flatten();
    let own = items.filter(|i| i["line"] == true);
    own.filter(|i| named.iter().any(|n| i["id"] == **n))
        .collect()
}

// The lines that `id` names for what it loses: those behind it, and, of a question, the steps its answer names, by their numbers after the word
// `line` or `lines`, or by their names in backquotes. A step so named counts for the order alone: a task of the question is for no one step.
#[must_use]
pub fn named<'a>(of: &'a [Value], id: &str) -> Vec<&'a Value> {
    let mut out = behind(of, id);
    if item(of, id).is_some() || carried::entry(of, id).is_some() {
        return out;
    }
    let said = of
        .iter()
        .find_map(|r| r["answers"][id].as_str())
        .unwrap_or_default();
    let mut numbers = Vec::new();
    let mut listing = false;
    for word in said
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        if word == "line" || word == "lines" {
            listing = true;
        } else if listing && word.bytes().all(|b| b.is_ascii_digit()) {
            numbers.push(word);
        } else if word != "and" {
            listing = false;
        }
    }
    let items = of[0]["items"].as_array().into_iter().flatten();
    out.extend(items.filter(|i| {
        let step = i["step"].as_str();
        numbers.iter().any(|n| i["id"] == *n)
            || step.is_some_and(|s| said.contains(&format!("`{s}`")))
    }));
    out
}

// The steps that got slower and of which the cause reader's `row` says that nothing is owed: their time now is their past from here on. One whose runs the
// heat held back is left out, since the time of those hours is no measure of the step.
#[must_use]
pub fn nothing(of: &[Value], row: &Value) -> Vec<String> {
    let causes = row["causes"].as_array().into_iter().flatten();
    let ids = causes
        .filter(|c| c["kind"] == "NOTHING")
        .flat_map(|c| words(&c["of"]));
    let slower = ids
        .filter_map(|id| item(of, &id).filter(|i| i["flag"] == "slower" && i["low_cap"] != true));
    slower
        .filter_map(|i| i["step"].as_str().map(str::to_owned))
        .collect()
}

// What the run `of` would file, the most pressing first.
fn wanted(of: &[Value], all: &[Value]) -> Vec<Value> {
    let causes = of.iter().filter(|r| r["took"] == CAUSE);
    let causes = causes.filter_map(|r| r["causes"].as_array()).flatten();
    let (mut out, mut tasks) = (Vec::new(), Vec::new());
    let causes: Vec<&Value> = causes.collect();
    for (at, c) in causes.iter().enumerate() {
        let mut ids = words(&c["of"]);
        if c["kind"] == "TASK" {
            // a later asking gives a cause that it has seen answered the same title: one task, of all that either names
            let same = |o: &&&Value| o["kind"] == "TASK" && o["title"] == c["title"];
            if causes[..at].iter().any(|o| same(&o)) {
                continue;
            }
            ids = causes
                .iter()
                .filter(same)
                .flat_map(|o| words(&o["of"]))
                .collect();
        }
        if c["kind"] == "OUT" {
            let landed = of[0]["landed"].as_array().into_iter().flatten();
            let kept = of[0]["carried"].as_array().into_iter().flatten();
            let landed = landed.chain(kept.map(|k| &k["landed"]));
            for l in landed.filter(|l| ids.iter().any(|i| l["task"] == **i)) {
                let task = l["task"].as_str().unwrap_or_default();
                let title = format!(
                    "{task} is taken out, which did not lower {}",
                    l["step"].as_str().unwrap_or_default()
                );
                let now = format!("{} s, and {} s before it", l["after"], l["before"]);
                out.push(json!({"mark": format!("the daily review, {task} taken out"), "title": title, "now": now, "should": "the step as it was", "by": format!("make {}", landed::asks(&l["step"], l["tail"] == true).join(" ")), "why": c["why"]}));
            }
        } else if c["kind"] == "TASK" {
            let mut items: Vec<&Value> = Vec::new();
            for i in ids.iter().flat_map(|i| behind(of, i)) {
                if !items.contains(&i) {
                    items.push(i);
                }
            }
            // a slow step of hours in which the processor was held back says nothing of the step: no task for such steps alone
            // PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
            if !items.is_empty() && items.iter().all(|i| i["low_cap"] == true) {
                continue;
            }
            items.sort_by(|a, b| share(b, of).total_cmp(&share(a, of)));
            let mut t = json!({"title": c["title"], "now": c["now"], "should": c["should"], "by": c["by"], "why": c["why"]});
            t["share"] = json!(items.iter().map(|i| share(i, of)).sum::<f64>());
            let theirs = items.iter().filter(|i| i["theirs"] == true).count();
            t["theirs"] = json!(theirs > 0);
            t["first"] = json!(ids.iter().any(|i| leads(of, i)));
            t["ours"] = json!(theirs < items.len().max(1));
            let mut of_what = c["title"].as_str().unwrap_or_default();
            if let Some(first) = items.iter().find(|i| i["step"].is_string()) {
                let tail = first["flag"] == "tail";
                let figure = if tail { "loss_s" } else { "figure" };
                (t["step"], t["figure"]) = (first["step"].clone(), first[figure].clone());
                t["tail"] = json!(tail);
                of_what = first["step"].as_str().unwrap_or_default();
            }
            t["mark"] = json!(format!("the daily review, {of_what}"));
            tasks.push(t);
        }
    }
    // what the run before had left, once more: a step's only while the step still stands out, a leading report's till it is filed
    let last = all
        .iter()
        .rev()
        .find(|r| r["closed"] == true && r["run"] != of[0]["run"]);
    let flagged = |s: &Value| {
        of[0]["items"]
            .as_array()
            .is_some_and(|l| l.iter().any(|i| i["step"] == *s))
    };
    for left in last
        .and_then(|r| r["left"].as_array())
        .into_iter()
        .flatten()
    {
        let stands = if left["step"].is_string() {
            flagged(&left["step"])
        } else {
            left["again"] != true || left["first"] == true
        };
        let known = tasks
            .iter()
            .chain(&out)
            .any(|t: &Value| t["mark"] == left["mark"]);
        if stands && !known {
            let mut left = left.clone();
            left["again"] = json!(true);
            left["theirs"] = json!(false); // told by its own run
            tasks.push(left);
        }
    }
    let of_day = |t: &Value| t["share"].as_f64().unwrap_or_default();
    tasks.sort_by(|a, b| of_day(b).total_cmp(&of_day(a)));
    out.extend(tasks);
    out
}

fn filing(t: &Value, (utc, n): (&str, usize), page: &str) -> Filing {
    let text = |k: &str| t[k].as_str().unwrap_or_default();
    Filing {
        key: format!("review-{utc}-{n}"),
        mark: text("mark").to_owned(),
        title: text("title").to_owned(),
        note: format!("now {}, should be {}, by `{}`: {}. The daily review of {utc}, {page}", text("now"), text("should"), text("by"), text("why")),
        asks: format!("Take the cause away. The change carries a `looks` trigger whose first figure is `{}`; one that does not lower it is taken out again.", text("by")),
        step: text("step").to_owned(),
        ..Filing::default()
    }
}

// Ends the run `of` in `row`: its tasks filed, and those left over with why.
//
// # Errors
// A filing could not be written.
pub fn close(
    place: &Place<'_>,
    set: &Settings,
    of: &[Value],
    row: &mut Value,
    capped: bool,
) -> Result<(), String> {
    let mut all = rows(&place.common);
    all.extend(
        of.iter()
            .filter(|r| r["n"] == 0 && !all.contains(r))
            .cloned()
            .collect::<Vec<_>>(),
    );
    let stopped = landed::stopped(set, &all);
    let mut filed = wanted(of, &all);
    let told: Vec<Value> = filed
        .iter()
        .filter(|t| t["theirs"] == true)
        .cloned()
        .collect();
    filed.retain(|t| t["ours"] != false);
    for t in filed.iter_mut().filter(|t| t["theirs"] == true) {
        let why = t["why"].as_str().unwrap_or_default();
        t["why"] = json!(format!("{why}. Only our pages are to change: the GM's own file is theirs, and they have been told"));
    }
    let most = if capped || stopped { 0 } else { filed.len() };
    let left = filed.split_off(most.min(filed.len()));
    let utc = of[0]["run"].as_str().unwrap_or_default();
    let page = place.of_run(utc, ".md");
    for (n, t) in filed.iter().enumerate() {
        let kept = filing(t, (utc, n), &page.display().to_string()).keep(&place.common);
        kept.map_err(|e| format!("a filing could not be written: {e}"))?;
    }
    for t in &told {
        let text = |k: &str| t[k].as_str().unwrap_or_default();
        shown::to_tell(&place.common, &format!("- a proposal for your own file, which nobody else changes: {}. Now {}, it could be {}. {} ({})", text("title"), text("now"), text("should"), text("why"), page.display()));
    }
    let proposed = of
        .iter()
        .flat_map(|r| r["causes"].as_array().into_iter().flatten());
    for p in proposed.filter(|c| c["kind"] == "PROPOSE") {
        let why = p["why"].as_str().unwrap_or_default();
        shown::to_tell(
            &place.common,
            &format!(
                "- the daily review proposes, of its own limit: {why} ({})",
                page.display()
            ),
        );
    }
    row["told"] = json!(told);
    row["closed"] = json!(true);
    if !left.is_empty() {
        let why = if stopped {
            "over half of the last tasks filed did not help, so none is filed any more"
        } else {
            "the week's soft cap is reached, so none is filed"
        };
        row["why_left"] = json!(why);
    }
    // told once, as it begins
    let told = all.iter().any(|r| r["stopped"] == true);
    if stopped {
        row["stopped"] = json!(true);
        if !told {
            let n = set.count("judged");
            shown::to_tell(&place.common, &format!("- the daily review files no more tasks: over half of its last {n} did not lower the time they were for ({})", page.display()));
        }
    }
    (row["filed"], row["left"]) = (json!(filed), json!(left));
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{behind, leads, wanted, CAUSE};

    // Catches a finding carried over losing its lines or its lead, and a change of an earlier run that did not lower its step left in.
    // Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
    #[test]
    fn a_carried_finding_keeps_its_lines_its_lead_and_its_landed_change() {
        let landed = json!({"task": "S9", "step": "a", "before": 1, "after": 2});
        let of = [json!({"carried": [
            {"id": "K1", "first": true, "behind": [{"id": "3"}]},
            {"id": "K2", "first": false, "landed": landed}]})];
        assert!(leads(&of, "K1") && !leads(&of, "K2"));
        assert_eq!(behind(&of, "K1"), [&json!({"id": "3"})]);
        let cause = json!({"took": CAUSE, "causes": [{"kind": "OUT", "of": ["S9"], "why": "w"}]});
        let out = wanted(&[of[0].clone(), cause], &[]);
        assert_eq!(out.len(), 1, "{out:?}");
        assert_eq!(out[0]["title"], "S9 is taken out, which did not lower a");
    }
}

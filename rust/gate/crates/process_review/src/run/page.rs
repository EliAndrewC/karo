// THE PAGE OF A RUN, written anew at each of its steps: what stands out under the checklist it belongs to, what became of the tasks filed before,
// then what was answered, filed and left, and what it cost.
// PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks

use std::fmt::Write as _;

use karo_lane_facts::machine_load::processor;
use serde_json::Value;

use super::{carried, tokens, words, Settings};

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

// One numbered line: the step, its runs, its times, what was expected, its own past and what a day loses.
fn numbered(i: &Value) -> String {
    let word = |k: &str| i[k].as_str().unwrap_or_default();
    let mut out = format!(
        "{}. `{}`: {} runs, median {} s, longest {} s",
        word("id"),
        word("step"),
        i["runs"],
        i["figure"],
        i["longest"]
    );
    let flag = match word("flag") {
        "above" => "far above what is expected",
        "below" => "far below what is expected",
        "slower" => "slower than its own past",
        "tail" => "a few runs far slower than the rest",
        other => other,
    };
    let _ = write!(
        out,
        "; {flag}; expected {}",
        i["should"].as_str().unwrap_or("not known")
    );
    // its loss is that of several days' slow runs, and `longest` is of the last day alone
    if let Some(slowest) = i["slowest"][0].as_str() {
        let _ = write!(
            out,
            "; {} of {} runs were slow, one of them {slowest}",
            i["slow"], i["slow_of"]
        );
    }
    if i["past"].is_number() {
        let _ = write!(out, "; the week before {} s", i["past"]);
    }
    if i["since"].is_string() {
        let _ = write!(out, "; since {}", word("since"));
    }
    let waited = if i["waited"] == true {
        "someone waited"
    } else {
        "nobody waited"
    };
    let _ = write!(out, "; a day loses {} s, {waited}", i["loss_s"]);
    if i["low_cap"] == true {
        out += "; LOW POWER CAP: half or more of its runs behind this had a processor held back by its heat, so no task is filed for it alone";
    }
    if i["kind_unknown"] == true {
        out += "; UNKNOWN KIND: half or more of its runs behind this had a processor held back by its heat, and it logs no processor time, so whether that slowed it is not known";
    }
    if !word("by").is_empty() {
        let _ = write!(out, "; what is to fall is the number of `{}`", word("by"));
    }
    if !word("task").is_empty() {
        let _ = write!(out, "; {} is open for it", word("task"));
    }
    out + "\n"
}

// The steps of the report `r` that stand out and lose too little for anyone to be asked of them, by name alone: many of one kind may still have one cause.
fn small(first: &Value, r: &Value) -> String {
    let all = list(&first["items"]).filter(|i| i["report"] == r["name"] && i["id"].is_null());
    let all: Vec<(&str, f64, &Value)> = all
        .filter_map(|i| {
            let loses = i["loss_s"].as_f64().unwrap_or_default();
            Some((i["step"].as_str()?, loses, &i["figure"]))
        })
        .collect();
    if all.is_empty() {
        return String::new();
    }
    let named = all.iter().map(|(s, l, m)| format!("`{s}` {l:.0}, {m}"));
    let named: Vec<String> = named.collect();
    format!("\nNobody is asked of these {} by themselves, as each loses under {:.0} s a day, {:.0} s in all; each with what a day loses and its median: {}.\n", all.len(), r["least"].as_f64().unwrap_or_default(), all.iter().map(|(_, l, _)| l).sum::<f64>(), named.join("; "))
}

// Whether a cause was given for the finding `id`.
fn caused(of: &[Value], id: &String) -> bool {
    of.iter()
        .any(|r| list(&r["causes"]).any(|c| words(&c["of"]).contains(id)))
}

// The findings that the cause reader is still to be asked of: in no asking of its, and named in no answer of its own accord. Of an ended run they
// are what its limit left, which the next run takes over.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
#[must_use]
pub fn carried_on(of: &[Value]) -> Vec<String> {
    let asked = super::asked(of);
    let wrong = super::wrong(of).into_iter();
    wrong
        .filter(|id| !asked.contains(id) && !caused(of, id))
        .collect()
}

// The findings of an ended run that were neither asked about nor carried to the next one: none, unless the run is at fault.
#[must_use]
pub fn dropped(of: &[Value]) -> Vec<String> {
    let kept = of.last().map(|r| list(&r["carried"]));
    let kept: Vec<&str> = kept
        .into_iter()
        .flatten()
        .filter_map(|c| c["id"].as_str())
        .collect();
    let mut left = carried_on(of);
    left.retain(|id| !kept.contains(&id.as_str()));
    left
}

// What an ended run has no answer to: each checklist that nobody read, and each finding or question that its agent said nothing of, a cause's
// among them. What the reader of causes was not yet asked of is carried over ([`carried_on`]).
#[must_use]
pub fn unanswered(of: &[Value]) -> Vec<String> {
    let unread = list(&of[0]["reports"]).filter(|r| !of.iter().any(|t| t["of"] == r["ids"]));
    let unread =
        unread.map(|r| format!("the checklist {}", r["name"].as_str().unwrap_or_default()));
    let read = of.iter().filter(|r| r["answers"].is_object());
    let silent = read.flat_map(|r| {
        words(&r["of"])
            .into_iter()
            .filter(|id| !r["answers"][id].is_string())
    });
    let wrong = super::asked(of).into_iter().filter(|id| !caused(of, id));
    unread
        .chain(silent)
        .chain(wrong.map(|id| format!("the cause of {id}")))
        .collect()
}

// The questions that a reader found no answer to in their report.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
#[must_use]
pub fn untold(of: &[Value]) -> Vec<String> {
    let answers = of.iter().filter_map(|r| r["answers"].as_object()).flatten();
    let untold = answers.filter(|(_, said)| {
        said.as_str()
            .is_some_and(|s| s.starts_with(super::said::UNTOLD))
    });
    untold.map(|(id, _)| id.clone()).collect()
}

#[allow(
    clippy::cast_precision_loss,
    reason = "the count is far under 2^52, shown rounded"
)]
fn points(set: &Settings, n: u64) -> f64 {
    n as f64 / set.number("tokens-a-point").max(1.0)
}

fn task(t: &Value) -> String {
    let word = |k: &str| t[k].as_str().unwrap_or_default();
    format!(
        "- {}: now {}, should be {}, by `{}`: {}\n",
        word("title"),
        word("now"),
        word("should"),
        word("by"),
        word("why")
    )
}

// The page of the run `of`, its rows.
#[must_use]
pub fn text(set: &Settings, of: &[Value]) -> String {
    let first = &of[0];
    let mut out = format!(
        "# The daily review of {}\n\nOver the hours since {}.\n",
        first["run"].as_str().unwrap_or_default(),
        first["since"].as_str().unwrap_or_default()
    );
    // PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
    // a run that an older build opened kept no reading, which is not to have had no sample
    if let Some(of) = first.get("processor") {
        let _ = write!(out, "\n{}\n", processor::words(of));
    }
    for s in words(&first["skipped"]) {
        let _ = writeln!(out, "- skipped: {s}");
    }
    // the count of the GM's wishes that nobody designated; none where the whole queue is handed out
    // PROCESS: POOL_TREES_KEPT_BUSY.wishes_outside_said
    if first["wishes"].is_array() {
        let all = words(&first["wishes"]);
        let _ = writeln!(out, "\nWishes of the GM's open for two days or more, neither started, designated nor held: {}. {}", all.len(), all.join(", "));
    }
    reports_told(first, &mut out);
    if list(&first["carried"]).next().is_some() {
        out += "\n## Carried from the run before\n\n";
        for c in list(&first["carried"]) {
            out += &carried::told(c);
        }
    }
    figures_read_again(set, first, &mut out);
    answered(of, &mut out);
    if of.last().unwrap_or(first)["closed"] == true {
        closed(of, of.last().unwrap_or(first), &mut out);
    }
    if of.last().unwrap_or(first)["closed"] == true {
        out += "\n## The review itself\n\n";
        out += &itself(set, of);
        out += of.last().unwrap_or(first)["review_tasks"]
            .as_str()
            .unwrap_or_default();
    }
    let used = tokens(of);
    let _ = write!(
        out,
        "\nIts agents used {used} tokens of {}, {:.2} points of the week; its reports took {} s.\n",
        set.number("tokens"),
        points(set, used),
        first["seconds"]
    );
    out
}

// Each report of the run, its flags and what it lacks.
fn reports_told(first: &Value, out: &mut String) {
    for r in list(&first["reports"]) {
        let name = r["name"].as_str().unwrap_or_default();
        let _ = write!(
            out,
            "\n## {name}\n\nIts text: {}\n\n",
            r["file"].as_str().unwrap_or_default()
        );
        for l in words(&r["lacks"]) {
            let _ = writeln!(out, "Parts of that text may be missing: {l}\n");
        }
        let flags = list(&first["items"]).filter(|i| i["report"] == name && i["line"] != true);
        for i in flags.filter(|i| i["id"].is_string()) {
            *out += &numbered(i);
        }
        *out += &small(first, r);
        let own = list(&first["items"]).filter(|i| i["report"] == name && i["line"] == true);
        let own = own.count();
        if own > 0 {
            let _ = writeln!(out, "Its {own} numbered lines stand in its text.");
        }
    }
}

// The tasks filed before, each figure read again.
fn figures_read_again(set: &Settings, first: &Value, out: &mut String) {
    if list(&first["landed"]).next().is_some() {
        *out += "\n## Tasks filed before, their figures read again\n\n";
    }
    for l in list(&first["landed"]) {
        let (helped, cost) = (
            l["helped"] == true,
            points(set, l["tokens"].as_u64().unwrap_or(0)),
        );
        let short = helped
            && l["after"].as_f64()
                > l["should"]
                    .as_str()
                    .and_then(|s| s.split_whitespace().find_map(|w| w.parse().ok()))
                    .or(l["after"].as_f64());
        let said = match (helped, short) {
            (true, true) => "it helped, by less than was promised",
            (true, false) => "it helped",
            _ if l["helped"].is_null() => {
                "not settled, as it varies too much to tell yet: it is read again at the next run"
            }
            _ => "it did not help",
        };
        let _ = writeln!(out, "- {} for `{}`: {} s before, {} s now, {} s from day to day, promised {}; {cost:.2} points of the week; {said}", l["task"].as_str().unwrap_or_default(), l["step"].as_str().unwrap_or_default(), l["before"], l["after"], l["varies"], l["should"].as_str().unwrap_or("nothing"));
    }
}

// What was answered at each later row of the run `of`.
fn answered(of: &[Value], out: &mut String) {
    if of.len() > 1 {
        *out += "\n## What was answered\n\n";
    }
    for row in &of[1..] {
        for (id, said) in row["answers"].as_object().into_iter().flatten() {
            let _ = writeln!(out, "- {id}: {}", said.as_str().unwrap_or_default());
        }
        for c in list(&row["causes"]) {
            let what = c["title"]
                .as_str()
                .or(c["why"].as_str())
                .unwrap_or_default();
            let _ = writeln!(
                out,
                "- {}: {} {what}",
                words(&c["of"]).join(", "),
                c["kind"].as_str().unwrap_or_default()
            );
        }
        for (what, field) in [
            ("their size estimated", "estimated"),
            ("their time now is their past", "nothing"),
        ] {
            let steps = words(&row[field]);
            if !steps.is_empty() {
                let _ = writeln!(out, "- {what}: {}", steps.join(", "));
            }
        }
        if let Some(why) = row["failed"].as_str() {
            let _ = writeln!(out, "- {why}");
        }
    }
}

// What a closed run `of` says of what was not answered or told, and of what it filed, `last` its last row.
fn closed(of: &[Value], last: &Value, out: &mut String) {
    let silent = unanswered(of);
    if !silent.is_empty() {
        let _ = writeln!(out, "- not answered: {}", silent.join(", "));
    }
    if list(&last["carried"]).next().is_some() {
        *out += "\n## Carried to the next run, which asks them first\n\n";
        for c in list(&last["carried"]) {
            *out += &carried::told(c);
        }
        out.push('\n');
    }
    let untold = untold(of);
    if !untold.is_empty() {
        let _ = writeln!(
            out,
            "- not told by its report, so not passed: {}",
            untold.join(", ")
        );
    }
    for (title, field) in [
        ("Filed", "filed"),
        ("Told to the GM, whose file it is", "told"),
        ("Left for the next run", "left"),
    ] {
        if list(&last[field]).next().is_some() {
            let why = last["why_left"].as_str().filter(|_| field == "left");
            let why = why.map_or_else(String::new, |w| format!("{w}\n\n"));
            let _ = write!(out, "\n## {title}\n\n{why}");
        }
        for t in list(&last[field]) {
            *out += &task(t);
        }
    }
}

// What the run `of` tells of the review itself: its tokens against its limit and by agent, whether the limit ended it, what it carries over and
// for how many runs, and what was not answered.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
#[must_use]
pub fn itself(set: &Settings, of: &[Value]) -> String {
    let (first, last) = (&of[0], of.last().unwrap_or(&of[0]));
    #[allow(
        clippy::cast_precision_loss,
        reason = "the count is far under 2^52, shown rounded"
    )]
    let million = |n: u64| n as f64 / 1e6;
    let limit = first["limit"]
        .as_f64()
        .unwrap_or_else(|| set.number("tokens"))
        / 1e6;
    let mut by = std::collections::BTreeMap::new();
    for row in &of[1..] {
        *by.entry(row["took"].as_str().unwrap_or_default())
            .or_insert(0) += row["tokens"].as_u64().unwrap_or(0);
    }
    let by: Vec<String> = by
        .iter()
        .map(|(agent, n)| format!("{agent} {:.2}", million(*n)))
        .collect();
    let met = match (last["closed"] == true, last["limited"] == true) {
        (false, _) => "not closed",
        (true, true) => "met",
        (true, false) => "not met",
    };
    let kept: Vec<&Value> = list(&last["carried"]).collect();
    let longest = kept
        .iter()
        .filter_map(|c| c["runs"].as_u64())
        .max()
        .unwrap_or(0);
    let mut silent = unanswered(of);
    silent.extend(
        of.iter()
            .filter_map(|r| r["failed"].as_str().map(str::to_owned)),
    );
    let silent = if silent.is_empty() {
        "none".to_owned()
    } else {
        silent.join(", ")
    };
    format!(
        "- {}: {:.2} of {limit:.2} million tokens ({}); the limit {met}; carried over {} findings, the oldest for {longest} runs; not answered or failed: {silent}\n",
        first["run"].as_str().unwrap_or_default(),
        million(tokens(of)),
        by.join(", "),
        kept.len()
    )
}

// What became of the tasks that the review filed, by the rows `all`.
#[must_use]
pub fn tasks_of_the_review(all: &[Value]) -> String {
    let each = |field: &'static str| all.iter().flat_map(move |r| list(&r[field]));
    let judged = each("landed").filter(|l| !l["helped"].is_null());
    let judged: Vec<bool> = judged.map(|l| l["helped"] == true).collect();
    format!(
        "Tasks the review filed: {}; landed and judged: {}; of those, lowered their figure: {}\n",
        each("filed").count(),
        judged.len(),
        judged.iter().filter(|h| **h).count()
    )
}

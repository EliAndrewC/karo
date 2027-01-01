// THE PAGE OF A RUN, written anew at each of its steps: what stands out under the checklist it belongs to, what became of the tasks filed before,
// then what was answered, filed and left, and what it cost.
// PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks

use std::fmt::Write as _;

use serde_json::Value;

use super::{tokens, words, Settings};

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
    if !word("by").is_empty() {
        let _ = write!(out, "; what is to fall is the number of `{}`", word("by"));
    }
    if !word("task").is_empty() {
        let _ = write!(out, "; {} is open for it", word("task"));
    }
    out + "\n"
}

// What an ended run has no answer to: each checklist that nobody read, and each finding or question that its agent said nothing of or that nobody
// was asked of.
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
    let caused = |id: &String| {
        of.iter()
            .any(|r| list(&r["causes"]).any(|c| words(&c["of"]).contains(id)))
    };
    let wrong = super::wrong(of).into_iter().filter(|id| !caused(id));
    unread
        .chain(silent)
        .chain(wrong.map(|id| format!("the cause of {id}")))
        .collect()
}

#[allow(clippy::cast_precision_loss)]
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
    for s in words(&first["skipped"]) {
        let _ = writeln!(out, "- skipped: {s}");
    }
    for r in list(&first["reports"]) {
        let name = r["name"].as_str().unwrap_or_default();
        let _ = write!(
            out,
            "\n## {name}\n\nIts text: {}\n\n",
            r["file"].as_str().unwrap_or_default()
        );
        for i in list(&first["items"]).filter(|i| i["report"] == name && i["line"] != true) {
            out += &numbered(i);
        }
        let own = list(&first["items"]).filter(|i| i["report"] == name && i["line"] == true);
        let own = own.count();
        if own > 0 {
            let _ = writeln!(out, "Its {own} numbered lines stand in its text.");
        }
    }
    if list(&first["landed"]).next().is_some() {
        out += "\n## Tasks filed before, their figures read again\n\n";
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
    if of.len() > 1 {
        out += "\n## What was answered\n\n";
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
    let last = of.last().unwrap_or(first);
    if last["closed"] == true {
        let silent = unanswered(of);
        if !silent.is_empty() {
            let _ = writeln!(out, "- not answered: {}", silent.join(", "));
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
                out += &task(t);
            }
        }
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

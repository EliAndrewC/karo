// THE REPORT AS A MODEL READS IT (S3116; the GM, 2026-12-30: "a text-only version in a format you'd find more token-efficient ... which still has all
// of the relevant data"): the lines of the page with no form, short words for times and counts, in two levels. THE FIRST holds the table,
// what each task took and its steps, each with a number; THE SECOND every small step of them, with what the page shows under the mouse
// written out. Both are made of the report's own text, as the page is, and never of the page.
// PROCESS: TASK_USAGE_LOGGED.ttt_page_for_the_gm

use std::fmt::Write as _;
use std::path::Path;

use super::look::time;
use super::whole::{pieces, Piece};
use super::{ids_of, page, short};

// How the file of the second level ends, after the page's name.
pub const STEPS: &str = "-steps.txt";

// The heads of the two lists of what could have gone together, the first by how it opens. The first level holds what stands under them by
// name (S3123: a count alone told a model that there were some, and not which), up to those that had to wait, which open with the third.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered
pub const TURNS: &str = "Turns that could have been one with the turn before, in one command:";
pub const ALONE: &str =
    "Steps inside one command that ran one at a time, and could have run at the same time as others (each added up over the builder's commands):";
pub const WAITED: &str = "the others could not";

const FORMS: &str = "2h3m, 2m5s, 0.4s: a time. After a step's: 3t, turns of the model that began in it; 2c, compiles; 1f, those of them that failed; 2r, test runs.";

// A time in its short form.
fn brief(clock: &str) -> String {
    clock
        .replace(" min", "m")
        .replace(" h", "h")
        .replace(" s", "s")
        .replace(' ', "")
}

// `said` with the time that it opens with in its short form.
fn timed(said: &str) -> String {
    let (under, rest) = said.strip_prefix("under ").map_or(("", said), |r| ("<", r));
    match time(rest) {
        Some((_, end)) => {
            let after = rest[end..].strip_prefix(':').unwrap_or(&rest[end..]);
            format!("{under}{}{after}", brief(&rest[..end]))
        }
        None => said.to_owned(),
    }
}

// `3 turns, 1 compile` as `3t 1c`.
fn counts(said: &str) -> String {
    let each = said.split(", ").filter_map(|one| {
        let (n, what) = one.split_once(' ')?;
        // `1 compile that failed`, and `2 compiles, 1 of them failed`
        if what == "compile that failed" {
            return Some("1c 1f".to_owned());
        }
        if what == "of them failed" {
            return Some(format!("{n}f"));
        }
        let letter = [("turn", 't'), ("compile", 'c'), ("test run", 'r')];
        let letter = letter.iter().find(|l| what.starts_with(l.0))?;
        Some(format!("{n}{}", letter.1))
    });
    each.collect::<Vec<_>>().join(" ")
}

// The step whose line is `item`, by the number `n`.
fn step(item: &str, n: usize) -> Option<String> {
    let (title, began) = item.strip_prefix("**")?.rsplit_once("** (")?;
    let (clock, title) = title.split_once(": ")?;
    let began = counts(began.trim_end_matches(')'));
    Some(format!(
        "{n}. {} {began}: {}",
        timed(clock),
        title.replace('`', "")
    ))
}

// The report `text` line by line, each with whether the first level holds it. A task's steps are numbered on through its builders.
fn lines(text: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    // whether the lines are of a task's steps, and the last one's number
    let (mut steps, mut n) = (false, 0);
    // whether they are of what could have gone together
    let mut together = false;
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with("|---"))
    {
        let (mut said, mut whole) = (String::new(), Vec::new());
        for piece in pieces(line) {
            match piece {
                Piece::Said(text) => said += text,
                // a line cut short is told in full where it stands, and a command under its row
                Piece::Cut(shown, all) if shown.ends_with("...") => said += &all,
                Piece::Cut(shown, all) => {
                    said += shown;
                    whole.push(all);
                }
            }
        }
        let bare = said.trim_start();
        let deep = (said.len() - bare.len()) / 2;
        let item = bare.strip_prefix("* ");
        if let Some(title) = said.strip_prefix("## ") {
            (steps, n, together) = (false, 0, false);
            out.push((String::new(), true));
            out.push((format!("## {}", timed(title)), true));
        } else if let Some(row) = said.strip_prefix("| ").and_then(|l| l.strip_suffix(" |")) {
            out.push((row.to_owned(), true));
        } else if let Some(told) = item.and_then(|i| step(i, n + 1)) {
            n += 1;
            out.push((told, true));
        } else if let Some(item) = item {
            together &= !item.starts_with(WAITED);
            let told = format!(
                "{}- {}",
                " ".repeat(deep),
                timed(item).replace(['`'], "").replace("**", "")
            );
            out.push((told, !steps || together));
        } else {
            steps |= said == short::HAPPENED;
            together = said == ALONE || said.starts_with(TURNS);
            out.push((said.replace('`', ""), true));
        }
        for line in whole.iter().flat_map(|w| w.lines()) {
            out.push((format!("{}| {line}", " ".repeat(deep + 1)), false));
        }
    }
    out
}

// The two levels of the report `text`, whose page is `name`.
pub fn both(text: &str, name: &str) -> [String; 2] {
    let lines = lines(text);
    let of = |first: bool| {
        let each = lines.iter().filter(|l| l.1 || !first);
        each.fold(String::new(), |out, l| out + &l.0 + "\n")
    };
    let first = format!(
        "{FORMS}\nThe small steps of each, what ran beside them and the whole commands: make ttt TEXT={name} STEP=<task>.<n>, or STEP=<task>\n{}",
        of(true)
    );
    let steps = format!(
        "{FORMS} After `|`: the whole command of the line above.\n{}",
        of(false)
    );
    [first, steps]
}

// Of `steps`, the second level, the task or the one step that `asked` names: `S2457`, `S2457.12`.
fn part(steps: &str, asked: &str) -> Option<String> {
    let of = |task: &str| {
        let is = |s: &&str| {
            let name = s
                .split(' ')
                .nth(1)
                .unwrap_or_default()
                .trim_end_matches(',');
            name == task || ids_of(name).iter().any(|id| id == task)
        };
        steps.split("\n## ").skip(1).find(is)
    };
    if let Some(all) = of(asked) {
        return Some(format!("## {}\n", all.trim_end()));
    }
    let (task, n) = asked.rsplit_once('.')?;
    let task = of(task)?;
    let numbered = |l: &str| {
        l.split_once(". ")
            .is_some_and(|(n, _)| n.parse::<usize>().is_ok())
    };
    let own = task
        .lines()
        .skip_while(|l| !l.strip_prefix(n).is_some_and(|r| r.starts_with(". ")));
    let mut out = String::new();
    for (at, line) in own.enumerate() {
        // the next step, or what is told after the last
        if at > 0 && (numbered(line) || !line.starts_with([' ', '-'])) {
            break;
        }
        let _ = writeln!(out, "{line}");
    }
    Some(out).filter(|o| !o.is_empty())
}

// What `make ttt TEXT=<name>` prints: the first level of that page's text form under `common`, or what `asked` names of the second.
pub fn read(common: &Path, name: &str, asked: &str) -> Result<String, String> {
    let name = name.rsplit('/').next().unwrap_or_default();
    let name = name.trim_end_matches(".html").trim_end_matches(".txt");
    let end = if asked.is_empty() { ".txt" } else { STEPS };
    let at = page::dir(common).join(format!("{name}{end}"));
    let text = std::fs::read_to_string(&at).map_err(|e| {
        // `2026-12-30T072000Z` is the time 2026-12-30T07:20:00Z
        let utc = |t: &str| match (t.get(..13), t.get(13..15), t.get(15..)) {
            (Some(hour), Some(min), Some(sec)) => format!("{hour}:{min}:{sec}"),
            _ => "<UTC>".to_owned(),
        };
        let (from, to) = name.split_once("-to-").unwrap_or_default();
        format!(
            "no text form of the page {name} ({e}): make ttt SINCE={} UNTIL={} writes one",
            utc(from),
            utc(to)
        )
    })?;
    if asked.is_empty() {
        return Ok(text);
    }
    part(&text, asked).ok_or_else(|| {
        format!("STEP={asked} names no task or step told there: make ttt TEXT={name} lists them, as STEP=<task> or STEP=<task>.<n>")
    })
}

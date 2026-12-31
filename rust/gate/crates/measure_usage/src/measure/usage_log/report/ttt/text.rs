// THE REPORT AS A MODEL READS IT (S3116; the GM, 2026-12-30: "a text-only version in a format you'd find more token-efficient"): the lines of the
// page with no form, short words for times and counts, in two levels. THE FIRST holds the table, what each task took and its steps, each with a
// number; THE SECOND, asked for by a task or a step, every small step of it.
//
// THE SHORT FORM is what is printed (S3231; the GM, 2026-12-31: "I don't think that it is efficient for you to be reading all of that, at least not by
// default"): short steps in a row are one line, no command's text stands in it, and what [`Line::seldom`] marks is left out. THE FULL FORM, for
// `FULL=1`, holds all that the page does, with what it shows under the mouse written out. Both are made of the report's own text, kept beside
// the page, as they are asked for.
// PROCESS: TASK_USAGE_LOGGED.ttt_page_for_the_gm, TASK_USAGE_LOGGED.ttt_text_short_unless_asked

use std::fmt::Write as _;
use std::path::PathBuf;

use super::ids_of;
use super::look::time;
use super::page::SOURCE;
use super::short;
use super::told::short_clock;
use super::whole::{self, pieces, Piece};

// The heads of the two lists of what could have gone together, the first by how it opens. The full first level holds what stands under them by
// name (S3123: a count alone told a model that there were some, and not which), up to those that had to wait, which open with the third.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered
pub const TURNS: &str = "Turns that could have been one with the turn before, in one command:";
pub const ALONE: &str =
    "Steps inside one command that ran one at a time, and could have run at the same time as others (each added up over the builder's commands):";
pub const WAITED: &str = "the others could not";

const FORMS: &str = "2h3m, 2m5s, 0.4s: a time. After a step's: 3t, turns of the model that began in it; 2c, compiles; 1f, those of them that failed; 2r, test runs.";

// The head of the figures of the machine over all the tasks, and what is said of a table of ranks.
pub const BUSY: &str =
    "How busy the machine was, from the start of the first task to the end of the last:";
pub const RANKED: &str = "Each row is ranked by itself, so a column is not one task.";
const RANKS: &str = "each task | 10th percentile | ";

// How long a step that is joined to the short ones beside it takes at most, in seconds.
// SOURCE: the GM, 2026-12-31: "all individually under one second".
// PROCESS: TASK_USAGE_LOGGED.ttt_text_short_unless_asked
const SHORT_S: f64 = 1.0;

// What a line says that tells of a failure or a stop, in the words of `parts.rs` and `told.rs`: it is never joined, being what the reader looks for.
// A bare `did not compile` would hold the edits that mend it too.
// PROCESS: GUESS (the GM did not say so of his 18 bullets, none of which had failed)
const FAILED: [&str; 12] = [
    "(it found faults)",
    " did not compile)",
    "(some failed)",
    "(it conflicts with ",
    "; stopped",
    "; its command ended in an error",
    "no test ran, as the code or its tests did not compile",
    "no test ran, a check before the tests found a fault",
    " was stopped",
    " came back red ",
    " never ran, ",
    " was cut off ",
];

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

// What a line of the text form is: a task's heading, its step of a number, a bullet by its depth, a whole command under one, or other words.
#[derive(Clone, Copy, PartialEq, Eq)]
enum What {
    Head,
    Step(usize),
    Item(usize),
    Command,
    Said,
}

struct Line {
    what: What,
    said: String,
    // whether the first level holds it, and whether the short form leaves it out
    first: bool,
    seldom: bool,
    // what it took, of a step or a part of one, and the counts of a step
    secs: Option<f64>,
    counts: String,
}

impl Line {
    fn new(what: What, said: String) -> Self {
        Self {
            what,
            said,
            first: true,
            seldom: false,
            secs: None,
            counts: String::new(),
        }
    }

    // How deep it stands in a task's list; none outside one.
    fn deep(&self) -> Option<usize> {
        match self.what {
            What::Step(_) => Some(0),
            What::Item(deep) => Some(deep),
            _ => None,
        }
    }
}

// The step whose line is `item`, by the number `n`: what it says, and its counts.
fn step(item: &str, n: usize) -> Option<(String, String)> {
    let (title, began) = item.strip_prefix("**")?.rsplit_once("** (")?;
    let (clock, title) = title.split_once(": ")?;
    let began = counts(began.trim_end_matches(')'));
    let said = format!("{n}. {} {began}: {}", timed(clock), title.replace('`', ""));
    Some((said, began))
}

// The report `text` line by line, as the full form has it or the short one. A task's steps are numbered on through its builders.
fn lines(text: &str, full: bool) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    // whether the lines are of a task's steps, and the last one's number
    let (mut steps, mut n) = (false, 0);
    // whether they are of what could have gone together, and whether the short form leaves them out
    let (mut together, mut seldom) = (false, false);
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with("|---"))
    {
        let (line, secs) = whole::taken(line);
        let (mut said, mut commands) = (String::new(), Vec::new());
        for piece in pieces(line) {
            match piece {
                Piece::Said(text) => said += text,
                // a line cut short is told in full where it stands, and a command under its row
                Piece::Cut(shown, all) if full && shown.ends_with("...") => said += &all,
                Piece::Cut(shown, all) => {
                    said += shown;
                    commands.push(all);
                }
            }
        }
        let bare = said.trim_start();
        let deep = (said.len() - bare.len()) / 2;
        let item = bare.strip_prefix("* ");
        let mut now = if let Some(title) = said.strip_prefix("## ") {
            (steps, n, together, seldom) = (false, 0, false, false);
            Line::new(What::Head, format!("## {}", timed(title)))
        } else if let Some(row) = said.strip_prefix("| ").and_then(|l| l.strip_suffix(" |")) {
            seldom |= row.starts_with(RANKS);
            Line::new(What::Said, row.to_owned())
        } else if let Some((said, counts)) = item.and_then(|i| step(i, n + 1)) {
            n += 1;
            Line {
                counts,
                ..Line::new(What::Step(n), said)
            }
        } else if let Some(item) = item {
            together &= !item.starts_with(WAITED);
            let item = timed(item).replace('`', "").replace("**", "");
            Line {
                first: !steps || together,
                ..Line::new(What::Item(deep), format!("{}- {item}", " ".repeat(deep)))
            }
        } else {
            steps |= said == short::HAPPENED;
            together = said == ALONE || said.starts_with(TURNS);
            seldom = together || said == BUSY;
            if !full {
                said = said.replace(RANKED, "").trim_start().to_owned();
            }
            Line {
                seldom: said.is_empty(),
                ..Line::new(What::Said, said.replace('`', ""))
            }
        };
        now.seldom |= seldom;
        now.secs = secs;
        out.push(now);
        let commands = commands.iter().filter(|_| full).flat_map(|c| c.lines());
        for line in commands {
            out.push(Line {
                first: false,
                ..Line::new(What::Command, format!("{}| {line}", " ".repeat(deep + 1)))
            });
        }
    }
    out
}

// Of `lines`, those of the task or the one step that `asked` names: `S2457`, `S2457.12`.
fn part(lines: Vec<Line>, asked: &str) -> Vec<Line> {
    let of = |task: &str| {
        let is = |l: &Line| {
            let name = l.said.split(' ').nth(2).unwrap_or_default();
            let name = name.trim_end_matches(',');
            l.what == What::Head && (name == task || ids_of(name).iter().any(|id| id == task))
        };
        lines.iter().position(is)
    };
    let whole = of(asked);
    let numbered = asked.rsplit_once('.');
    let numbered = numbered.and_then(|(task, n)| Some((of(task)?, n.parse().ok()?)));
    let (from, step) = match (whole, numbered) {
        (Some(from), _) => (from, None),
        (None, Some((from, n))) => (from, Some(n)),
        (None, None) => return Vec::new(),
    };
    let task = lines.into_iter().skip(from);
    let mut own = 0;
    let task = task.take_while(|l| {
        own += usize::from(l.what == What::Head);
        own < 2
    });
    let Some(n) = step else {
        return task.collect();
    };
    let mut task = task.skip_while(|l| l.what != What::Step(n));
    let first = task.next();
    // up to the next step, or what is told after the last
    let under = task.take_while(|l| matches!(l.what, What::Item(_) | What::Command));
    first.into_iter().chain(under).collect()
}

// Where the short step at `at`, `deep` in the list, ends with all that stands under it; none where it is no such step or tells of a failure.
fn short_step(lines: &[Line], at: usize, deep: usize) -> Option<usize> {
    let line = lines.get(at)?;
    if line.deep() != Some(deep) || line.secs? >= SHORT_S {
        return None;
    }
    let under = lines[at + 1..].iter();
    let under = under.take_while(|l| l.deep().is_some_and(|d| d > deep));
    let end = at + 1 + under.count();
    let failed = |l: &Line| l.counts.contains('f') || FAILED.iter().any(|f| l.said.contains(f));
    (!lines[at..end].iter().any(failed)).then_some(end)
}

// The counts of several steps as those of one.
fn summed(each: &[Line]) -> String {
    let of = |letter: char| {
        let all = each.iter().flat_map(|l| l.counts.split(' '));
        let own = all.filter_map(|c| c.strip_suffix(letter)?.parse::<usize>().ok());
        let sum: usize = own.sum();
        (sum > 0).then(|| format!(" {sum}{letter}"))
    };
    ['t', 'c', 'r'].into_iter().filter_map(of).collect()
}

// `lines` with each row of short steps as one line, their times added before they are rounded.
fn joined(lines: Vec<Line>) -> Vec<Line> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let deep = lines[at].deep().unwrap_or_default();
        let (mut row, mut end) = (Vec::new(), at);
        while let Some(next) = short_step(&lines, end, deep) {
            row.push(end);
            end = next;
        }
        if let [first, .., last] = row[..] {
            let secs = row.iter().filter_map(|r| lines[*r].secs).sum();
            let took = timed(&short_clock(secs));
            let said = match (lines[first].what, lines[last].what) {
                (What::Step(from), What::Step(to)) => {
                    let counts = summed(&lines[first..end]);
                    format!("{from}-{to}. {took}{counts}: {} misc actions", row.len())
                }
                _ => {
                    // of what overlapped, the sum is more than the clock that the group shows
                    let over = lines[..first].iter().rev().find(|l| l.deep() < Some(deep));
                    let beside = over.is_some_and(|l| l.said.ends_with(", side by side:"));
                    let sum = if beside { ", their times added up" } else { "" };
                    format!(
                        "{}- {took} {} misc actions{sum}",
                        " ".repeat(deep),
                        row.len()
                    )
                }
            };
            out.push(Line {
                first: lines[first].first,
                ..Line::new(lines[first].what, said)
            });
            at = end;
        } else {
            let line = &lines[at];
            out.push(Line {
                first: line.first,
                ..Line::new(line.what, line.said.clone())
            });
            at += 1;
        }
    }
    out
}

// The text form of the report `text`, whose page is `name`: the first level, or the task or the step `asked` names whole. None where it names none.
pub fn form(text: &str, name: &str, (asked, full): (&str, bool)) -> Option<String> {
    let mut lines = lines(text, full);
    if !asked.is_empty() {
        lines = part(lines, asked);
        if lines.is_empty() {
            return None;
        }
    }
    if !full {
        lines.retain(|l| !l.seldom);
        lines = joined(lines);
    }
    let mut out = String::new();
    if asked.is_empty() {
        lines.retain(|l| l.first);
        let whole = if full { " and the whole commands" } else { "" };
        let end = if full { " FULL=1" } else { "" };
        out = format!(
            "{FORMS}\nThe small steps of each, what ran beside them{whole}: make ttt TEXT={name} STEP=<task>.<n>{end}, or STEP=<task>{end}\n"
        );
    }
    for line in lines {
        let gap = line.what == What::Head && !out.is_empty();
        let _ = writeln!(out, "{}{}", if gap { "\n" } else { "" }, line.said);
    }
    if !full {
        let step = if asked.is_empty() {
            String::new()
        } else {
            format!(" STEP={asked}")
        };
        let _ = writeln!(
            out,
            "Left out: the short steps by name, the commands' text, what could have gone together, the machine's figures over all the tasks, the table of ranks. \
             All of it: make ttt TEXT={name}{step} FULL=1"
        );
    }
    Some(out)
}

// What `make ttt TEXT=<name> [STEP=<asked>] [FULL=1]` prints of the page of that name in the first of `dirs` that has it.
pub fn read(dirs: &[PathBuf], name: &str, (asked, full): (&str, bool)) -> Result<String, String> {
    let name = name.rsplit('/').next().unwrap_or_default();
    let name = name.trim_end_matches(".html").trim_end_matches(".txt");
    let found = dirs
        .iter()
        .find_map(|dir| std::fs::read_to_string(dir.join(format!("{name}{SOURCE}"))).ok());
    let text = found.ok_or_else(|| {
        // `2026-12-30T072000Z` is the time 2026-12-30T07:20:00Z, and `-2` after it a second page of the same times
        let utc = |t: &str| match (t.get(..13), t.get(13..15), t.get(15..18)) {
            (Some(hour), Some(min), Some(sec)) => format!("{hour}:{min}:{sec}"),
            _ => "<UTC>".to_owned(),
        };
        let (from, to) = name.split_once("-to-").unwrap_or_default();
        format!(
            "no text form of the page {name}: make ttt SINCE={} UNTIL={} writes one",
            utc(from),
            utc(to)
        )
    })?;
    form(&text, name, (asked, full)).ok_or_else(|| {
        format!("STEP={asked} names no task or step told there: make ttt TEXT={name} lists them, as STEP=<task> or STEP=<task>.<n>")
    })
}

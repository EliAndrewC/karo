// THE REPORT AS THE SCREEN GETS IT (S3043, S3083), in the form that the GM asked for on 2026-12-30: "that bulleted list format where things are
// broken down chronologically". A told task is its heading, then a bullet a step in the order that they happened: a time, the model's
// turns it took (S3101: what a run of short steps cost) and one plain purpose of some dozen words ([`super::parts`]). What a step was made of
// stands under it, one thing a line, where it is worth knowing; what ran beside it stands with it in a group, a level deeper (S3105). What the
// task took stands in a list of its own before them, a figure a bullet, and what could have gone together in one after them (S3123).
//
// NO STEP IS LEFT OUT OR LAID INTO ITS NEIGHBOR, however short, and there is no bound on their number: the GM, 2026-12-30: "I actually do want to
// see steps under 10 seconds!" and of the joined ones "It puts too much on each individual bullet point". Two in a row are one bullet only
// where the second goes on with the first ([`super::parts::Part::add`]).
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::super::super::super::events::fixed;
use super::super::super::read::Call;
use super::calls::{self, short, targets, Kind, Scripts};
use super::names::{Helps, BY_HAND};
use super::parts::{Part, Teller};
use super::script::brief as titled;
use super::story::{turns, Answers, Rows};
use super::told::alone;
use super::why::{both, cut, glance, why};
use super::{began, by_turn, headed, Builder, Whole};

// The least that a line under a bullet takes, in seconds and as a share of the bullet, and the most lines under one.
// PROCESS: GUESS (the form the GM read on 2026-12-30: 6 s of a check of 1m 55s has a line)
const PART_S: f64 = 5.0;
// PROCESS: GUESS (the same form)
const PART: f64 = 0.05;
// PROCESS: GUESS (the same form)
const PARTS: usize = 3;
// The letters of one name, and how many tasks a note names before it counts the others.
// PROCESS: GUESS (one line each)
pub const NAME: usize = 60;
// PROCESS: GUESS (the same)
const TITLE: usize = 90;
// PROCESS: GUESS (one line, as above)
const NAMED: usize = 3;

// What opens a task's three lists.
pub const TOOK: &str = "What it took:";
pub const HAPPENED: &str = "What happened, in order:";
const TOGETHER: &str = "What could have gone together:";

// Seconds as the short report says them.
pub fn brief(secs: f64) -> String {
    let whole = fixed(secs, 0).parse::<u64>().unwrap_or(0);
    match (whole / 3600, whole % 3600 / 60, whole % 60) {
        (0, 0, s) => format!("{s}s"),
        (0, m, 0) => format!("{m}m"),
        (0, m, s) => format!("{m}m {s}s"),
        (h, m, _) => format!("{h}h {m}m"),
    }
}

// The same, a time too short for a figure said to be so.
fn least(secs: f64) -> String {
    if secs < 1.0 {
        "under 1s".to_owned()
    } else {
        brief(secs)
    }
}

const REPORT: &str = "running a report of the builders' time and cost";

// What a make target is asked for.
const ASKED: [(&[&str], &str); 26] = [
    (
        &["how-sure"],
        "asking how sure the comparison of two measurements is",
    ),
    (&["callgrind"], "profiling to find what is slow"),
    (&["figures"], "running the recorded measurements again"),
    (
        &["question-misses"],
        "looking up what the GM had to correct",
    ),
    (
        &["test-starts"],
        "counting the programs that the tests start",
    ),
    (
        &["split-count", "split-names"],
        "counting which files a split of the project would move",
    ),
    (
        &[
            "task-time",
            "where-time",
            "ttt",
            "tasks-landed",
            "pace",
            "pace-report",
            "tiers",
            "tier-counts",
            "token-spend",
            "week-usage",
            "task-time-turns-and-tokens",
            "builder-turns",
            "builder-steps-cost",
            "throttle-spend",
            "high-effort",
            "busy-spend",
            "test-times",
            "trials",
            "sampler-report",
            "process-looks",
            "screen-turns",
        ],
        REPORT,
    ),
    (&["plan-section"], "reading the plan"),
    (&["task-add"], "filing a task"),
    (
        &["decide", "plan-delta", "plan-verdict"],
        "getting the plan ready for its review",
    ),
    (&["wait-reply"], "waiting for the plan review"),
    (&["help", "targets", "make-help"], LOOKED_UP),
    (
        &[
            "rule-history",
            "settled",
            "process-refs",
            "process-changes",
            "past-cases",
        ],
        "looking up what was decided before",
    ),
    (
        &["guard-log", "bash-calls", "complaints", "passed-over"],
        "looking up what was run and refused before",
    ),
    (
        &["owed", "claims-owed"],
        "looking up which reviews and checks are still to be done",
    ),
    (
        &["owe", "owed-done"],
        "noting which reviews and checks are still to be done",
    ),
    (
        &[
            "task-files",
            "queue",
            "pool",
            "pool-status",
            "builder-trees",
            "builder-steps",
            "lane",
        ],
        "looking over the tasks and who works them",
    ),
    (&["crate-users"], "looking up what uses the changed code"),
    (&["docs", "switches"], "looking up the project's pages"),
    (&["running-build", "tool-builds"], "looking up the builds"),
    (
        &["split-rename", "format", "guard-edit"],
        "renaming or reformatting with the project's own commands",
    ),
    (&["rust-test", "hooks-test", "quick"], "running tests"),
    (
        &[
            "builder-checks",
            "crate-checks",
            "static",
            "doc-checks",
            "coverage",
        ],
        "running the checks",
    ),
    (&["builder-done"], "handing in"),
    (
        &["guard-messages"],
        "looking which of the guards' messages need a review",
    ),
    (
        &["builder-brief", "builder-next"],
        "asking for the next task",
    ),
];

pub const LOOKED_UP: &str = "looking up what a project command does";
const THINKING: &str = "the model thinking, and writing the commands";
// The model's own time before a look, in the words of a line here.
const LOOKS: &str = "the model working out what to read";
const EDITS: &str = "writing and saving the edits";

// What the make target `target` is asked for, where a row here names it.
pub fn known(target: &str) -> Option<&'static str> {
    ASKED.iter().find(|a| a.0.contains(&target)).map(|a| a.1)
}

// What the make target `target` is asked for; one that no row here names, by its own help line.
pub fn asked(target: &str, helps: &Helps) -> String {
    // which report it was tells a reader more than that it was one
    if let Some(what) = known(target).filter(|k| *k == REPORT) {
        return format!("{what} ('make {target}')");
    }
    known(target).map_or_else(
        || {
            let help = helps.get(target).map(|h| format!(" ({})", short(h, NAME)));
            format!("`make {target}`{}", help.unwrap_or_default()).replace('`', "'")
        },
        str::to_owned,
    )
}

// What `call` was for.
pub fn called(call: &Call, (scripts, helps): (&Scripts, &Helps)) -> String {
    let made = targets(&call.command);
    let mut each: Vec<String> = made.iter().map(|t| asked(t, helps)).collect();
    each.sort();
    each.dedup();
    if each.len() > 1 {
        each.retain(|e| e != LOOKED_UP);
    }
    if let Some(said) = both(each) {
        return said;
    }
    let row = calls::told(call);
    if row.starts_with("running ") {
        return why(call, (scripts, helps));
    }
    plain(&row)
}

// A row of the full telling in words that hold no command, where a stretch has none of its own for it ([`Stretch::plain`]).
pub fn plain(row: &str) -> String {
    if row.starts_with(BY_HAND) {
        return "running the project's tool by hand".to_owned();
    }
    let said = match row {
        super::story::LOOKING
        | "the model writing a command that waits for an earlier one to end"
        | "the model writing the command that starts the tests or checks"
        | "the model writing its own commands and scripts"
        | "the model writing the commit message and the command that hands in" => THINKING,
        "the model writing the edits" | "saving the edits" => EDITS,
        _ => row,
    };
    said.to_owned()
}

// What a line under a step calls the row `row`; none where it tells a reader no more than the step's own words do.
fn under(row: &str) -> Option<String> {
    if let Some((agent, _)) = row
        .strip_prefix("the agent `")
        .and_then(|r| r.split_once('`'))
    {
        return Some(match agent {
            "plan-review" => "the plan review".to_owned(),
            _ => format!("another agent, {agent}"),
        });
    }
    match row {
        "reading and searching files" => return Some("reading".to_owned()),
        super::story::LOOKING => return Some(LOOKS.to_owned()),
        // a step of its own, whose title says it whole
        _ if row.contains(" script `") || row.starts_with("running a script") => return None,
        _ => {}
    }
    // what stands in brackets says more than a line here has room for
    let said = plain(row.split(" (").next().unwrap_or(row));
    let none = [THINKING, EDITS].contains(&said.as_str());
    (!none).then(|| glance(&said).unwrap_or_else(|| cut(&said, NAME)))
}

// The lines under the step `p`, told as `took`: what it was made of, the longest first, then it and what ran beside it as a group.
pub fn parts(p: &Part, took: &str) -> Vec<String> {
    let title = p.words();
    let least = f64::max(PART_S, PART * p.secs);
    // that its tests ran a check's own title says, and how long it compiled no title does
    let told = |said: &str| match p.kind {
        Kind::Check => said == "running the tests",
        _ => title.contains(said.trim_start_matches("the ")),
    };
    let of = |rows: &Rows| {
        let mut each: BTreeMap<String, f64> = BTreeMap::new();
        for (row, secs) in rows {
            if let Some(said) = under(row).filter(|s| !told(s)) {
                *each.entry(said).or_default() += secs;
            }
        }
        let mut each: Vec<(String, f64)> = each.into_iter().filter(|e| e.1 >= least).collect();
        each.sort_by(|a, b| b.1.total_cmp(&a.1));
        each.truncate(PARTS);
        each
    };
    let mut own = of(&p.rows);
    // of writing, only the reading for it: the rest is its title
    if ![Kind::Check, Kind::HandIn, Kind::Own].contains(&p.kind) {
        own.retain(|e| ["reading", LOOKS].contains(&e.0.as_str()));
    }
    let own = own
        .into_iter()
        .map(|(said, secs)| format!("- {}: {said}", brief(secs)));
    let mut out: Vec<String> = own.collect();
    let beside = of(&p.beside);
    if !beside.is_empty() {
        out.push(format!("- {took}, side by side:"));
        out.push(format!("  - {took}: {title}"));
        let beside = beside.into_iter();
        out.extend(beside.map(|(said, secs)| format!("  - {}: {said}", brief(secs))));
    }
    out
}

// The steps of each builder of the task `w`, in the order that they happened.
fn steps(w: &Whole, answers: &Answers) -> Vec<Vec<Part>> {
    let mut teller = Teller::of(w, answers);
    let each = w.builders.iter().enumerate().map(|(n, b)| {
        teller.next(n + 1 < w.builders.len());
        let mut out = Vec::new();
        for step in b.told.iter().flat_map(|s| teller.steps(s)) {
            Part::add(&mut out, step);
        }
        out
    });
    each.collect()
}

const ORDER: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];

// The line between two builders, the later one the `n`th from 0, `gap` seconds after the one before, which had `filled` its context.
pub fn handover(n: usize, gap: f64, filled: bool) -> String {
    let who = |n: usize| {
        ORDER
            .get(n)
            .map_or_else(|| format!("{}th", n + 1), |o| (*o).to_owned())
    };
    let why = if filled {
        format!(": the {} had filled its context", who(n - 1))
    } else {
        String::new()
    };
    let line = format!("{} builder takes over, {} later{why}.", who(n), brief(gap));
    let (first, rest) = line.split_at(1);
    format!("\n{}{rest}\n\n", first.to_uppercase())
}

// Whether `builder` ended with its context full.
pub fn filled(builder: &Builder, answers: &Answers) -> bool {
    let mut calls = builder.agent.calls.iter();
    calls.any(|c| {
        let answer = answers.get(&c.id);
        answer.is_some_and(|a| a.0.contains("this builder's context is"))
    })
}

// The steps as lines.
fn lines(w: &Whole, answers: &Answers) -> String {
    let (mut out, mut at) = (String::new(), 0.0);
    for (n, all) in steps(w, answers).iter().enumerate() {
        if let Some(last) = n.checked_sub(1).map(|l| &w.builders[l]) {
            let filled = filled(last, answers);
            let gap = f64::max(w.builders[n].span.0 - last.span.1, 0.0);
            out.push_str(&handover(n, gap, filled));
        }
        for step in by_turn(all.iter().collect(), |p| p.turns) {
            // each ends at a whole second of the task's clock, so that what is shown adds up
            let mut clocked = |secs: f64| {
                let from = f64::round(at);
                at += secs;
                let took = f64::round(at) - from;
                (took, least(took))
            };
            let each: Vec<(f64, String)> = step.iter().map(|p| clocked(p.secs)).collect();
            let turns = began(step.iter().map(|p| (p.turns, p.made)));
            if let ([p], [(_, took)]) = (&step[..], &each[..]) {
                let _ = writeln!(out, "- **{took}, {turns}: {}**", p.words());
                for line in parts(p, took) {
                    let _ = writeln!(out, "  {line}");
                }
                continue;
            }
            let took = brief(each.iter().map(|e| e.0).sum());
            let mut words: Vec<String> = step.iter().map(|p| p.words()).collect();
            words = words.iter().map(|w| titled(w)).collect();
            words.dedup();
            let _ = writeln!(out, "- **{took}, {turns}: {}**", words.join(", then "));
            for (p, (_, took)) in step.iter().zip(&each) {
                let _ = writeln!(out, "  - {took}: {}", p.words());
                for line in parts(p, took) {
                    let _ = writeln!(out, "    {line}");
                }
            }
        }
    }
    out
}

// The task `w` by its number, with the first words of its title.
pub fn numbered(w: &Whole) -> String {
    let title = w.titles.first().map_or("", String::as_str);
    let words = [": ", ". ", "; ", ", ", " (", " - "];
    let end = words.iter().filter_map(|e| title.find(e)).min();
    let what = cut(&title[..end.unwrap_or(title.len())], TITLE);
    let what = Some(what).filter(|t| !t.is_empty());
    let what = what.map_or_else(String::new, |t| format!(" ({t})"));
    format!("{}{what}", short(&w.name, NAME))
}

// The task `w`, the `rank` one, no rank where every task is told: its heading, what it took, `totals`, and its bullets.
pub fn task((rank, w): (&str, &Whole), totals: &[String], answers: &Answers) -> String {
    let mut out = headed(rank, w, &brief(w.secs()));
    for total in totals {
        let _ = writeln!(out, "- {total}");
    }
    if w.builders.is_empty() {
        return out + "\nNo transcript of its builder is found, so its steps cannot be told.\n";
    }
    out + &format!("\n{HAPPENED}\n\n") + &lines(w, answers) + &together(w, answers)
}

// The answers to question 13 of `speed-ups.md` for the task `w`, all its builders' in one: each turn and each small step that could have gone
// with another, by name. These lists are what gets pasted to the GM, so an answer that stood on the page alone was not in the report he
// read (S3123). What the others waited for is long, and is the page's.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered
fn together(w: &Whole, answers: &Answers) -> String {
    let each = w.builders.iter();
    let turns: Vec<_> = each
        .flat_map(|b| turns(&b.agent, answers, &b.scripts))
        .collect();
    let mut free: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, what, _) in turns.iter().filter(|t| t.2.is_none()) {
        *free.entry(what).or_default() += 1;
    }
    let (steps, bound) = alone(&w.builders);
    let mut out = format!(
        "\n{TOGETHER}\n\n- turns that could have been one command with the turn before: {} of {}\n",
        free.values().sum::<usize>(),
        turns.len()
    );
    for (what, n) in free {
        let _ = match n {
            1 => writeln!(out, "  - {what}"),
            n => writeln!(out, "  - {n} turns: {what}"),
        };
    }
    let _ = writeln!(
        out,
        "- small steps inside a command that could have run beside others: {} of {}",
        steps.len(),
        steps.len() + bound.len()
    );
    for (step, (took, _)) in steps {
        let _ = writeln!(out, "  - {}: {step}", least(took));
    }
    out + "- what each of the others had to wait for is on the page\n"
}

// `each`, the first few by name and the others by their number.
pub fn named(each: &[String]) -> String {
    let first: Vec<String> = each.iter().take(NAMED).map(|e| short(e, NAME)).collect();
    let more = match each.len().saturating_sub(NAMED) {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    first.join("; ") + &more
}

// What stood out: the slowest of all took `times` the middle one's time, unsaid of a few; and the longest step of the tasks `told`.
pub fn stood_out(told: &[&Whole], answers: &Answers, times: Option<f64>) -> String {
    let each = told.iter().flat_map(|w| {
        let steps = steps(w, answers).into_iter().flatten();
        steps.map(|p| (p.secs, p.words(), &w.name))
    });
    let longest = each.max_by(|a, b| a.0.total_cmp(&b.0));
    let longest = longest.map(|(secs, title, task)| {
        let secs = brief(secs);
        format!("the longest step told is {secs} of {task}: {title}")
    });
    let times = times.map(|t| {
        let times = fixed(t, 1);
        format!("the slowest task took {times} times the median")
    });
    let both: Vec<String> = times.into_iter().chain(longest).collect();
    if both.is_empty() {
        return String::new();
    }
    format!("What stood out: {}.\n\n", both.join("; "))
}

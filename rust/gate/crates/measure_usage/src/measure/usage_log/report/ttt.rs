// `make ttt SINCE=<utc> [UNTIL=<utc>]`: THE report of what the tasks finished in a stretch took in time, turns and tokens, laid out the same
// way each time (S2888), as the GM approved it on 2026-12-29.
//
// THE TABLE: the 10th percentile, the middle, the 90th and the greatest, each row ranked by itself. Turns and tokens are the usage
// log's, by the same [`super::read`] that `make task-time-turns-and-tokens` prints; so is the time of a task whose transcripts are gone. The
// time of every other, and the rest, come from the builders' transcripts, their logged steps ([`steps`]) and the tasks' commits.
//
// FOUR TASKS TOLD: those of the 10th percentile, the middle and the 90th by time, and the slowest, each from start to end ([`story`]).
//
// THE REPORT IS A PAGE ([`page`]). THE SCREEN GETS ITS LINK and a line a task (the GM, 2026-12-30, S3108: "you won't need to dump the contents
// into the terminal"), and the short lists ([`short`]) where they are asked for. The page holds every stretch's rows, what ran beside it, the machine and what its commands answered. No row
// is an "other": what is left past the last row, under [`REST`] of its stretch, is named in one line. Under each, the answers to question 13
// of `docs/process/question-lists/speed-ups.md`.
//
// NEEDLESS COMPILES have rows of their own only where there is one, and so have those of a crate again since a library under it had changed,
// which are none (S3106).
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::super::events::{fixed, ts};
use super::super::super::reply;
use super::super::super::shared::{iso_of, since_of, ticked};
use super::super::phases::{each, Logged, TAIL};
use super::super::read::{agents, Agent, Call, Head, Index};
use super::super::{log, secs};
use super::token_spend::of_a_point;
use super::{
    common_of, float, head, line, millions, percentiles, read, weigh, Known, Task, BACK_S,
};
use crate::Reply;
use calls::Kind;
use karo_gate_core::record::args::{parse_with, Spec};
use names::Waits;
pub use steps::Again;
use steps::{Built, Made, Steps};
use story::{Answers, Rows, Side, Stretch};

mod calls;
mod look;
mod machine;
mod names;
mod page;
mod parts;
mod short;
mod steps;
mod story;
mod text;
mod whole;
mod why;

// The share of a stretch that its last rows, named in one line, stay under; and that a told task's own clock may differ from the log's by.
// PROCESS: GUESS (the GM, 2026-12-29: no row for the rest above 5%)
const REST: f64 = 0.05;

// From how many tasks on they are told by rank. Of fewer each is told, by its number (the GM, 2026-12-30, S3105: "in cases where we have fewer than
// 4 things, the TTT report ... shouldn't show the same data in multiple columns").
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const FEW: usize = 4;

// Each task's crates touched and lines of code, of tests and of all else, none where its commits are not found (`karo_gate_pace`'s `sizes`).
pub type Sizes<'a> =
    &'a dyn Fn(&Path, &str, &[(String, Vec<String>)]) -> Result<Vec<Option<[usize; 4]>>, String>;

// What each build since the first time and until the second compiled again (`karo_gate_pace`'s `recompiled`).
pub type Recompiled<'a> = &'a dyn Fn(&Path, (f64, f64)) -> Result<Again, String>;

// What this report asks of `karo_gate_pace`, which it is not built on: a change there would compile seventeen crates more.
#[derive(Clone, Copy)]
pub struct Asked<'a> {
    pub sizes: Sizes<'a>,
    pub again: Recompiled<'a>,
}

// One of a task's builders, told.
struct Builder {
    span: (f64, f64),
    agent: Agent,
    told: Vec<Stretch>,
}

struct Whole<'a> {
    task: &'a Task,
    // What the report calls it ([`called`]), and its title.
    name: String,
    // The title of each of its tasks, whole, as its file has it.
    titles: Vec<String>,
    // The turns of the agents under its builders: its reviewers', mostly.
    others: usize,
    points: Option<f64>,
    size: Option<[usize; 4]>,
    builders: Vec<Builder>,
    built: Built,
    // Its transcripts.
    files: Vec<PathBuf>,
}

fn whole_number(n: usize) -> f64 {
    i64::try_from(n).map_or(0.0, float)
}

fn count(n: u64) -> f64 {
    i64::try_from(n).map_or(0.0, float)
}

// Seconds as a reader says them; under a minute to the tenth.
fn clock(s: f64) -> String {
    if s < 59.95 {
        return format!("{} s", fixed(s, 1));
    }
    let whole = fixed(s, 0).parse::<u64>().unwrap_or(0);
    let (h, m, s) = (whole / 3600, whole % 3600 / 60, whole % 60);
    if h > 0 {
        format!("{h} h {m} min")
    } else {
        format!("{m} min {s} s")
    }
}

impl Whole<'_> {
    fn in_kind(&self, kinds: &[Kind]) -> f64 {
        let told = self.builders.iter().flat_map(|b| &b.told);
        told.filter(|s| kinds.contains(&s.kind))
            .map(Stretch::secs)
            // a sum of none is -0
            .fold(0.0, |sum, s| sum + s)
    }

    fn minutes(&self, category: &str) -> f64 {
        self.task.sum.by.get(category).copied().unwrap_or(0.0) * 60.0
    }

    // Its builders' own clocks, added up.
    fn clocks(&self) -> f64 {
        self.builders.iter().map(|b| b.span.1 - b.span.0).sum()
    }

    // THE time the report tells, ranks and lists it by: its builders' clocks, which its bullets come to, the usage log's where no transcript
    // of theirs is found. One task told with two times was the fault of S3059.
    fn secs(&self) -> f64 {
        if self.builders.is_empty() {
            self.task.sum.at_work() * 60.0
        } else {
            self.clocks()
        }
    }

    // The seconds its builders worked that the usage log lacks: none where they fit in what it holds, the time between two builders aside.
    fn lost(&self) -> Option<f64> {
        let logged = self.task.sum.minutes * 60.0 - self.minutes(super::super::parts::BETWEEN);
        let lost = self.clocks() - logged;
        Some(lost).filter(|l| *l > REST * self.clocks())
    }

    // Its turns and those of the agents under its builders, the ones that its steps come to first; the usage log's where no transcript is found.
    fn turns(&self) -> usize {
        if self.builders.is_empty() {
            return usize::try_from(self.task.sum.turns).unwrap_or(0);
        }
        self.own_turns() + self.others
    }

    fn own_turns(&self) -> usize {
        let told = self.builders.iter().flat_map(|b| &b.told);
        told.map(|s| s.turns).sum()
    }

    fn sized(&self) -> String {
        self.size.map_or_else(
            || "its commits not found".to_owned(),
            |[crates, code, tests, other]| {
                format!("{crates} crates changed; {code} lines of code, {tests} of tests, {other} other")
            },
        )
    }
}

// A row of the table: its name, how its values are written, and each task's.
type Column<'a> = (
    &'a str,
    fn(f64) -> String,
    &'a dyn Fn(&Whole) -> Option<f64>,
);

fn plain(x: f64) -> String {
    fixed(x, 0)
}

// The table, of a few tasks a column for each in the order of `all`, its times written by `clock`. A row where nothing happened for any of
// them is none.
fn table(out: &mut String, all: &[Whole], clock: fn(f64) -> String) {
    let told = |w: &Whole, x: f64| (!w.builders.is_empty()).then_some(x);
    let size = |w: &Whole, n: usize| w.size.map(|s| whole_number(s[n]));
    let hundredth = |x: f64| fixed(x, 2);
    let built = |f: fn(&Built) -> u64| move |w: &Whole| told(w, count(f(&w.built)));
    let (compiles, crates) = (built(|b| b.made.compiles), built(|b| b.crates));
    let (fetched, tests) = (built(|b| b.fetched), built(|b| b.made.tests));
    let (again, missed) = (built(|b| b.again.0), built(|b| b.missed.0));
    let under = built(|b| b.under.0);
    let took = |f: fn(&Built) -> f64| move |w: &Whole| told(w, f(&w.built));
    let (again_s, missed_s) = (took(|b| b.again.1), took(|b| b.missed.1));
    let under_s = took(|b| b.under.1);
    let columns: [Column; 22] = [
        ("time", clock, &|w| Some(w.secs())),
        ("turns", plain, &|w| Some(whole_number(w.turns()))),
        ("tokens, millions", hundredth, &|w| Some(float(w.task.sum.tokens) / 1e6)),
        ("points of the week", hundredth, &|w| w.points),
        ("compiles", plain, &compiles),
        ("compiling", clock, &|w| Some(w.minutes(super::COMPILE))),
        ("waiting for a turn to compile", clock, &|w| Some(w.minutes("waiting on a build slot"))),
        ("crates compiled, a crate twice counted twice", plain, &crates),
        ("crates taken ready-made from the shared cache", plain, &fetched),
        ("crates changed", plain, &|w| size(w, 0)),
        ("test runs", plain, &tests),
        ("handing in", clock, &|w| told(w, w.in_kind(&[Kind::HandIn]))),
        ("reading and writing code", clock, &|w| told(w, w.in_kind(&[Kind::Read, Kind::Write]))),
        ("lines of code", plain, &|w| size(w, 1)),
        ("lines of tests", plain, &|w| size(w, 2)),
        ("lines not code", plain, &|w| size(w, 3)),
        ("CHANGED UNDER: crates compiled again, a library under them having changed", plain, &under),
        ("CHANGED UNDER: time compiling them, each crate's own added up", clock, &under_s),
        ("NEEDLESS: crates compiled again in the same tree, they and every library under them unchanged", plain, &again),
        ("NEEDLESS: time compiling them again, each crate's own added up", clock, &again_s),
        ("NEEDLESS: libraries that another builder had compiled already, unchanged, not found in the shared cache (at least)", plain, &missed),
        ("NEEDLESS: time compiling what another builder had compiled, each crate's own added up", clock, &missed_s),
    ];
    let named: Vec<String> = all.iter().map(|w| whole::first(&w.name, 60)).collect();
    let mut heads = vec!["each task"];
    if all.len() < FEW {
        heads.extend(named.iter().map(String::as_str));
    } else {
        heads.extend(["10th percentile", "middle", "90th percentile", "greatest"]);
    }
    head(out, &heads);
    for (name, said, of) in columns {
        let mut each: Vec<f64> = all.iter().filter_map(of).collect();
        each.sort_by(f64::total_cmp);
        let none = each.last().is_none_or(|most| *most <= 0.0);
        if none {
            continue;
        }
        if all.len() < FEW {
            let own = |w: &Whole| of(w).map_or_else(|| "-".to_owned(), said);
            let cells = std::iter::once(name.to_owned()).chain(all.iter().map(own));
            line(out, &cells.collect::<Vec<_>>());
            continue;
        }
        let at = |tenths: usize| {
            let rank = (each.len() * tenths).div_ceil(10).checked_sub(1);
            rank.map_or_else(|| "-".to_owned(), |r| said(each[r]))
        };
        line(out, &[name.to_owned(), at(1), at(5), at(9), at(10)]);
    }
}

// Seconds of a row, one too short for a figure said to be so.
fn short_clock(s: f64) -> String {
    if s < REST {
        "under 0.1 s".to_owned()
    } else {
        clock(s)
    }
}

// What a piece of work of `all` seconds was made of, `deep` in the list and longest first: a bullet for each of its `rows`, however short, and
// for each group of what ran side by side, whose own part of the rows stands in it alone. Its shortest gaps are told by how many they are.
fn rows(out: &mut String, deep: usize, (own, sides): (&Rows, &[Side]), (all, s): (f64, &Stretch)) {
    let mut alone = own.clone();
    for (row, secs) in sides.iter().flat_map(|s| &s.rows) {
        *alone.entry(row.clone()).or_default() -= secs;
    }
    let of_row = alone.iter().map(|(row, secs)| (*secs, Ok(row)));
    let of_side = sides.iter().map(|s| (s.secs, Err(s)));
    let mut each: Vec<(f64, Result<&String, &Side>)> = of_row.chain(of_side).collect();
    // what a subtraction of the same seconds leaves is none
    each.retain(|e| e.0 > 1e-6);
    each.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut left = all;
    let (mut gaps, mut in_gaps) = (0_usize, 0.0);
    for (secs, one) in each {
        match one {
            Ok(row) if left <= REST * all && story::is_gap(row) => {
                gaps += 1;
                in_gaps += secs;
            }
            Ok(row) => {
                let line = format!("{}: {}", short_clock(secs), s.shown(row));
                bullet(out, deep, &line);
            }
            Err(side) => group(out, deep, side, s),
        }
        left -= secs;
    }
    if gaps > 0 {
        let gaps = several(gaps, "short gap");
        let line = format!("{}: {gaps} between them", short_clock(in_gaps));
        bullet(out, deep, &line);
    }
}

fn bullet(out: &mut String, deep: usize, text: &str) {
    let _ = writeln!(out, "{}* {text}", "  ".repeat(deep));
}

// What ran side by side: how long by the clock, and each a level deeper, all at one level. A piece of several rows is one of them, whole.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together
fn group(out: &mut String, deep: usize, side: &Side, s: &Stretch) {
    let took = short_clock(side.secs);
    bullet(out, deep, &format!("{took}, side by side:"));
    let mut each = side.each.clone();
    if side.outside && side.rows.len() > 1 {
        bullet(
            out,
            deep + 1,
            &format!("{took}: the builder's own work, one thing after another:"),
        );
        rows(out, deep + 2, (&side.rows, &side.sides), (side.secs, s));
    } else if side.outside {
        // the one row, or what it was a group of
        let own = side.sides.first().map_or(&side.rows, |s| &s.each);
        for (row, secs) in own {
            *each.entry(row.clone()).or_default() += secs;
        }
    }
    let mut each: Vec<(String, f64)> = each.into_iter().collect();
    each.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (row, secs) in each {
        let line = format!("{}: {}", short_clock(secs), s.shown(&row));
        bullet(out, deep + 1, &line);
    }
}

// How many tests the runs of a check said they ran: `40 ran, 50 filtered out`, `12 passed`.
fn ran(text: &str) -> usize {
    let words: Vec<&str> = text.split_whitespace().collect();
    let pairs = words
        .windows(2)
        .filter(|w| ["ran", "ran,", "passed", "passed;"].contains(&w[1]));
    pairs.filter_map(|w| w[0].parse::<usize>().ok()).sum()
}

// What a check's answer says where it ran no test.
const NONE_RAN: [&str; 5] = [
    "no test",
    "nothing was compiled",
    "nothing to test",
    "kept output",
    "already green",
];
const KEPT: &str = "no test ran, this code was tested before";
const NONE_REACH: &str = "no test ran, none reaches the change";
const NOT_SAID: &str = "tests ran, how many is not said";
const NO_REASON: &str = "no test ran, why is not said";

// What the answer to one check says of tests: how many ran, why none did, and whether it came back red.
struct Tested {
    ran: usize,
    why: Option<&'static str>,
    red: bool,
}

// None where `call` is no check, its answer is not kept, or it was cut off and a later call tells its end.
fn tested(call: &Call, s: &Stretch, answers: &Answers) -> Option<Tested> {
    let (text, red) = answers.get(&call.id)?;
    if calls::kind(call) != Kind::Check || cut_off(text) {
        return None;
    }
    let says = |words: &[&str]| words.iter().any(|w| text.contains(w));
    let ran = ran(text);
    let why = match () {
        () if ran > 0 || *red => None,
        () if says(&["kept output", "already green"]) => Some(KEPT),
        () if says(&NONE_RAN) => Some(NONE_REACH),
        () if s.rows.contains_key("running the tests") => Some(NOT_SAID),
        () => Some(NO_REASON),
    };
    Some(Tested {
        ran,
        why,
        red: *red,
    })
}

// Whether the answer `text` is of a call that ended before its run did.
fn cut_off(text: &str) -> bool {
    let words = [
        "was stopped, its check goes on",
        "and was moved to the background",
    ];
    words.iter().any(|w| text.contains(w))
}

// `n` of a thing, one or several.
fn several<N: PartialEq<N> + From<u8> + std::fmt::Display>(n: N, what: &str) -> String {
    if n == N::from(1) {
        return format!("{n} {what}");
    }
    // `turn of the model`: turns of the model
    match what.split_once(" of ") {
        Some((one, of)) => format!("{n} {one}s of {of}"),
        None => format!("{n} {what}s"),
    }
}

// What the answers of a stretch's calls say: a refusal's first words, a run cut off at its time limit, the tests run or why none was.
fn notes(out: &mut String, deep: usize, s: &Stretch, answers: &Answers) {
    for call in &s.calls {
        let Some((text, red)) = answers.get(&call.id) else {
            continue;
        };
        let asked = calls::targets(&call.command);
        let Some(first) = asked.first() else {
            continue;
        };
        let says = |words: &[&str]| {
            let mut lines = text.lines();
            lines.find(|l| words.iter().any(|w| l.contains(w)))
        };
        let took = clock(call.t1.unwrap_or(call.t0) - call.t0);
        if cut_off(text) {
            bullet(
                out,
                deep,
                &format!(
                    "`make {first}` was cut off at its time limit after {took}; its check went on"
                ),
            );
            continue;
        }
        if *red {
            let why = says(&["refused", "BLOCKED", "FAILED", "error", "stopped before"]);
            // the harness's own first line says only the code
            let why = why
                .or_else(|| text.lines().find(|l| !l.starts_with("Exit code")))
                .unwrap_or_default();
            bullet(
                out,
                deep,
                &format!(
                    "`make {first}` came back red after {took}: {}",
                    whole::first(why, 160)
                ),
            );
            continue;
        }
        if let Some(tested) = tested(call, s, answers) {
            let said = match (tested.ran, tested.why) {
                (0, Some(NOT_SAID)) => {
                    "tests ran; what the command showed its builder does not say how many"
                        .to_owned()
                }
                (0, Some(NO_REASON)) => {
                    "no test ran, and what the command showed its builder does not say why"
                        .to_owned()
                }
                (0, _) => format!(
                    "no test ran: {}",
                    whole::first(says(&NONE_RAN).unwrap_or_default(), 160)
                ),
                (n, _) => format!("{} ran", several(n, "test")),
            };
            bullet(out, deep, &format!("`make {first}`: {said}"));
        }
    }
}

// Question 13's two lists for `builder`: the turns, and the steps, each a bullet that says what it was, and what it waited for where it did.
fn together(out: &mut String, builder: &Builder, answers: &Answers) {
    let turns = story::turns(&builder.agent, answers);
    let free = turns.iter().filter(|t| t.2.is_none()).count();
    let _ = writeln!(
        out,
        "\nTurns that could have been one with the turn before, in one command: {free} of {} (by rule: they use nothing that its answer first showed)\n",
        turns.len()
    );
    for (n, what, _) in turns.iter().filter(|t| t.2.is_none()) {
        bullet(out, 0, &format!("turn {n}: {what}"));
    }
    if free < turns.len() {
        bullet(out, 0, "the others had to wait for the turn before:");
    }
    for (n, what, why) in &turns {
        if let Some(why) = why {
            bullet(out, 1, &format!("turn {n}: {what}; it waited for {why}"));
        }
    }
    let mut alone: BTreeMap<&str, (f64, Waits)> = BTreeMap::new();
    for (step, (took, waits)) in builder.told.iter().flat_map(|s| &s.alone) {
        alone.entry(step).or_insert((0.0, *waits)).0 += took;
    }
    alone.retain(|_, a| a.0 >= REST);
    let (free, bound): (Vec<_>, Vec<_>) = alone.into_iter().partition(|a| a.1 .1 == Waits::Nothing);
    if free.is_empty() && bound.is_empty() {
        return;
    }
    let _ = write!(out, "\n{}\n\n", text::ALONE);
    for (step, (took, _)) in &free {
        bullet(out, 0, &format!("{}: {step}", clock(*took)));
    }
    if free.is_empty() {
        bullet(out, 0, "none");
    }
    if !bound.is_empty() {
        bullet(out, 0, "the others had to wait for something:");
    }
    for (step, (took, waits)) in &bound {
        let what = match waits {
            Waits::For(what) => format!("it waits for {what}"),
            _ => "what it waits for is not known".to_owned(),
        };
        bullet(out, 1, &format!("{}: {step}; {what}", clock(*took)));
    }
}

// The answers in the transcripts `files`, for the told tasks alone: they are most of a transcript.
fn answers<'a>(files: impl Iterator<Item = &'a PathBuf>) -> Answers {
    let mut out = HashMap::new();
    for text in files.filter_map(|f| std::fs::read_to_string(f).ok()) {
        let rows = text.lines().filter(|l| l.contains("\"tool_result\""));
        for row in rows.filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
            let blocks = row["message"]["content"].as_array().into_iter().flatten();
            for b in blocks.filter(|b| b["type"] == "tool_result") {
                let id = b["tool_use_id"].as_str().unwrap_or_default().to_owned();
                let said = super::super::read::result_text(b);
                out.insert(id, (said, b["is_error"] == true));
            }
        }
    }
    out
}

// What the task `w` took, a figure a line: the usage log's, its builds', and the machine's while its builders worked.
fn totals(w: &Whole, machine: &machine::Machine) -> Vec<String> {
    let (sum, b) = (&w.task.sum, &w.built);
    let mut out = vec![
        match (w.own_turns(), w.others) {
            (_, 0) => several(w.turns(), "turn of the model"),
            (own, others) => format!(
                "{} turns of the model: {own} of the task's builders, told below, and {others} of the reviewers they started",
                w.turns()
            ),
        },
        format!("{} million tokens", millions(float(sum.tokens))),
    ];
    out.extend(
        w.points
            .map(|p| format!("{} points of the week", fixed(p, 2))),
    );
    // none is known of a task whose builder is not found
    let (Some(first), Some(last)) = (w.builders.first(), w.builders.last()) else {
        return out;
    };
    out.push(several(b.made.compiles, "compile"));
    out.push(format!("{} compiled", several(b.crates, "crate")));
    let fetched = several(b.fetched, "crate");
    out.push(format!("{fetched} taken ready-made from the shared cache"));
    out.push(several(b.made.tests, "test run"));
    let spans: Vec<(f64, f64)> = w.builders.iter().map(|b| b.span).collect();
    out.extend(machine.told((first.span.0, last.span.1), &spans));
    out
}

// The heading of the stretch `s`, whose steps are `parts`: what each was for, in the words that the screen has for it; a wait that is told by
// its run says that it waited.
fn heading(s: &Stretch, parts: &[parts::Part]) -> String {
    let mut out: Vec<String> = Vec::new();
    for part in parts {
        let mut words = part.words();
        if s.kind == Kind::Wait && !words.starts_with("waiting") {
            words = format!("waiting for a run started earlier to end: {words}");
        }
        if !out.contains(&words) {
            out.push(words);
        }
    }
    out.join(", then ")
}

// The things of `all` that one turn of the model did, together: one that began in no turn of its own goes with the one before it, whose turn made
// it too, or what went on past it. A step of 0 turns read as a fault (the GM, 2026-12-30, S3108: "how would it be 0 turns?").
// PROCESS: TASK_USAGE_LOGGED.ttt_nothing_reads_wrong
fn by_turn<T>(all: Vec<T>, turns: impl Fn(&T) -> usize) -> Vec<Vec<T>> {
    let mut out: Vec<Vec<T>> = Vec::new();
    for one in all {
        match out.last_mut() {
            Some(last) if turns(&one) == 0 || last.iter().all(|t| turns(t) == 0) => last.push(one),
            _ => out.push(vec![one]),
        }
    }
    out
}

// What began in a step: its turns, and its compiles and test runs where it has any, as `1 turn, 2 compiles, 1 test run`. They come to the task's.
fn began(each: impl Iterator<Item = (usize, Made)>) -> String {
    let (mut turns, mut made) = (0, Made::default());
    for (n, more) in each {
        turns += n;
        made += more;
    }
    let mut out = several(turns, "turn");
    for (n, what) in [(made.compiles, "compile"), (made.tests, "test run")] {
        if n > 0 {
            let _ = write!(out, ", {}", several(n, what));
        }
    }
    out
}

// The heading of the task `w`, the `rank` one, no rank where every task is told: its time, its number and its size; under it its titles, whole.
fn headed(rank: &str, w: &Whole, took: &str) -> String {
    let rank = if rank.is_empty() {
        String::new()
    } else {
        format!(", {rank}")
    };
    let mut out = format!("\n## {took}: {}{rank} ({})\n", w.name, w.sized());
    for title in &w.titles {
        let _ = write!(out, "\n> {title}\n");
    }
    out + &format!("\n{}\n\n", short::TOOK)
}

fn tell(out: &mut String, (name, w): (&str, &Whole), totals: &[String], answers: &Answers) {
    out.push_str(&headed(name, w, &clock(w.secs())));
    for total in totals {
        bullet(out, 0, total);
    }
    if w.builders.is_empty() {
        out.push_str("\nNo transcript of its builder is found, so it cannot be told.\n");
        return;
    }
    if let Some(lost) = w.lost() {
        let _ = writeln!(
            out,
            "\nNOT ALL OF IT IS IN THE USAGE LOG: its builders' own clocks, told below, come to {}, {} more than the log has builders at \
             work, so the tokens and points above are too low.",
            clock(w.clocks()),
            clock(lost)
        );
    }
    let _ = writeln!(out, "\n{}", short::HAPPENED);
    let mut end = None;
    let mut teller = parts::Teller::of(w, answers);
    for (n, b) in w.builders.iter().enumerate() {
        teller.next(n + 1 < w.builders.len());
        if w.builders.len() > 1 {
            let gap = end.map_or(0.0, |e| b.span.0 - e);
            let after = if gap > 0.0 {
                format!(", {} after the one before ended", clock(gap))
            } else {
                String::new()
            };
            let _ = writeln!(
                out,
                "\nBuilder {}, {}{after}:",
                n + 1,
                clock(b.span.1 - b.span.0)
            );
        }
        out.push('\n');
        end = Some(b.span.1);
        let told = b.told.iter();
        let told: Vec<_> = told.map(|s| (s, heading(s, &teller.steps(s)))).collect();
        for step in by_turn(told, |t| t.0.turns) {
            let mut titles: Vec<&str> = step.iter().map(|t| t.1.as_str()).collect();
            titles.dedup();
            let _ = writeln!(
                out,
                "* **{}: {}** ({})",
                clock(step.iter().map(|t| t.0.secs()).sum()),
                titles.join(", then "),
                began(step.iter().map(|t| (t.0.turns, t.0.made))),
            );
            let deep = if step.len() > 1 { 2 } else { 1 };
            for (s, title) in &step {
                if step.len() > 1 {
                    bullet(out, 1, &format!("{}: {title}", short_clock(s.secs())));
                }
                rows(out, deep, (&s.rows, &s.sides), (s.secs(), s));
                notes(out, deep, s, answers);
            }
        }
        together(out, b, answers);
    }
}

// What a log's `line` holds under `key`, written `"key":`, found without parsing it: the search ends there, near the line's start, where one
// for a word it does not hold would read all of it.
fn held<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let (_, rest) = line.split_once(key)?;
    rest.trim_start().strip_prefix('"')?.split('"').next()
}

// The steps the event logs under `common` hold since `since` of the sessions `sids`, and when each call of
// theirs began. The other lines, nine in ten, are never parsed.
fn logged(common: &Path, since: f64, sids: &BTreeSet<String>) -> (Steps, Logged) {
    let (mut by, mut calls) = (Steps::new(), Logged::default());
    each(common, since, TAIL, &mut |text| {
        let mut own = String::new();
        for l in text.lines() {
            let ours = held(l, "\"sid\":").is_some_and(|s| sids.contains(s));
            if ours {
                own.push_str(l);
                own.push('\n');
            }
            let phase = ours && held(l, "\"ev\":") == Some("Phase");
            if let Some((sid, step)) = phase.then(|| steps::step(l)).flatten() {
                if step.span.1 >= since {
                    by.entry(sid).or_default().push(step);
                }
            }
        }
        calls.take(&own, since);
    });
    (by, calls)
}

// The task that the log names `name` as the report calls it: `S1163` for `standalone S1163`, `F532.T48` for `532 T48`.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
fn called(name: &str) -> String {
    match name.split_once(' ') {
        Some(("standalone", ids)) => ids.to_owned(),
        Some((feature, ids)) if feature.bytes().all(|b| b.is_ascii_digit()) => {
            format!("F{feature}.{ids}")
        }
        _ => name.to_owned(),
    }
}

// The tasks that [`called`] names together, each as its file is named: `F532.T48,T49` is F532.T48 and F532.T49.
fn ids_of(name: &str) -> Vec<String> {
    let (feature, ids) = match name.split_once('.') {
        Some((f, ids)) if f.starts_with('F') => {
            (format!("F{}.", f[1..].trim_start_matches('0')), ids)
        }
        _ => (String::new(), name),
    };
    let ids = ids.split([',', ' ']).filter(|id| !id.is_empty());
    ids.map(|id| format!("{feature}{id}")).collect()
}

// The title of each of the tasks `ids` that has a file on `develop`, all by one search.
fn titles(root: &Path, ids: &[String]) -> HashMap<String, String> {
    let files = ids.iter().map(|id| format!(":(glob)specs/**/{id}.md"));
    let files: Vec<String> = files.collect();
    let mut words = vec!["grep", "-E", "^title: ", "develop", "--"];
    words.extend(files.iter().map(String::as_str));
    let found = karo_gate_core::record::repo::git(root, &words);
    let each = found.lines().filter_map(|l| {
        let (path, title) = l.split_once(":title: ")?;
        let id = path.rsplit('/').next()?.strip_suffix(".md")?;
        Some((id.to_owned(), title.to_owned()))
    });
    let mut out = HashMap::new();
    for (id, title) in each {
        out.entry(id).or_insert(title);
    }
    out
}

// A task's feature and its ids, as its line names them.
fn key(task: &Task) -> (String, Vec<String>) {
    let (feature, ids) = task.key.split_once(' ').unwrap_or_default();
    (
        feature.to_owned(),
        ids.split(',').map(str::to_owned).collect(),
    )
}

// `task` whole: its builders found in `index`, told by the steps.
fn whole<'a>(
    task: &'a Task,
    index: &Index,
    (steps, calls): &(Steps, Logged),
    (again, helps): (&Again, &names::Helps),
) -> Whole<'a> {
    let (feature, ids) = key(task);
    let found = index.of(&feature, &ids);
    let all = agents(&found);
    let at = calls.started(&all);
    let is_builder = |a: &&Agent| matches!(a.head, Head::Builder(_)) && !a.turns.is_empty();
    let others: Vec<&Agent> = at
        .iter()
        .filter(|a| !is_builder(a) && !a.turns.is_empty())
        .collect();
    let (mut own, mut builders) = (Vec::new(), Vec::new());
    // a builder runs the scripts of the one before it too
    let calls: Vec<Call> = at.iter().flat_map(|a| a.calls.clone()).collect();
    let scripts = calls::scripts(&calls);
    for (sent, agent) in all.iter().zip(&at).filter(|(a, _)| is_builder(a)) {
        let mine = steps::of(steps, agent);
        builders.push(Builder {
            span: story::clock(agent),
            told: story::stretches(agent, &mine, &others, (&scripts, helps)),
            agent: sent.clone(),
        });
        own.extend(mine.into_iter().map(|s| (agent.sid.as_str(), s)));
    }
    let mut built = steps::built(&own, again);
    for s in builders.iter().flat_map(|b| &b.told) {
        built.made += s.made;
    }
    Whole {
        task,
        name: called(&task.name),
        titles: Vec::new(),
        others: others.iter().map(|a| a.turns.len()).sum(),
        points: None,
        size: None,
        built,
        builders,
        files: found.iter().map(|f| f.0.clone()).collect(),
    }
}

// The report three times: a line a task, the lists for whoever asks for them on the screen, and the page, none where there is no task to tell.
struct Report {
    lines: String,
    short: String,
    full: Option<String>,
    look: look::Look,
    common: PathBuf,
    span: (String, String),
}

fn run(
    root: &Path,
    (since, until): (&str, &str),
    homes: (&Path, &Path),
    asked: Asked,
    now: u64,
) -> Result<Report, String> {
    let common = common_of(root)?;
    let lines = log(&common);
    let hi = if until.is_empty() {
        secs(now)
    } else {
        ts(until)?
    };
    let lo = ts(&since_of(since, secs(now))?)?;
    if lo >= hi {
        return Err(format!(
            "SINCE={} is not before its end, {}",
            iso_of(lo),
            iso_of(hi)
        ));
    }
    let done = ticked::on_develop(root, (lo, hi))?;
    let done: Vec<(String, String)> = done.into_iter().map(|(_, k)| k).collect();
    let got = read(&lines, &done, lo - BACK_S, &mut |_, _| None);
    let known: Vec<&Task> = got
        .tasks
        .iter()
        .filter(|t| t.known == Known::Whole)
        .collect();
    let mut top = format!(
        "# TTT: the time, turns and tokens of the {} finished {} to {}\n",
        several(got.done, "task"),
        iso_of(lo),
        iso_of(hi)
    );
    let mut lacking: Vec<String> = got.missing.iter().map(|n| called(n)).collect();
    lacking.extend(
        got.tasks
            .iter()
            .filter(|t| t.known != Known::Whole)
            .map(|t| called(&t.name)),
    );
    let mut out = top.clone();
    let mut notes = Vec::new();
    if !lacking.is_empty() {
        notes.push(format!(
            "Not in the usage log yet, so in no figure (`make usage-fill`): {}.",
            short::named(&lacking)
        ));
        let _ = writeln!(
            out,
            "\nNo whole line in the usage log yet, so in no figure below (`make usage-fill`): {}.",
            lacking.join("; ")
        );
    }
    if known.is_empty() {
        for note in notes {
            let _ = writeln!(top, "\n{note}");
        }
        top.push_str("\nNo task to tell.\n");
        return Ok(Report {
            lines: top.clone(),
            short: top,
            full: None,
            look: look::Look::default(),
            common,
            span: (iso_of(lo), iso_of(hi)),
        });
    }
    let (projects, home) = homes;
    let index = Index::new(projects, lo - BACK_S);
    let keys: Vec<(String, Vec<String>)> = known.iter().map(|t| key(t)).collect();
    let found = keys.iter().flat_map(|(f, ids)| index.of(f, ids));
    let sids: BTreeSet<String> = found.map(|(p, _)| super::super::read::session(p)).collect();
    let logs = logged(&common, lo - BACK_S, &sids);
    let again = (asked.again)(&common, (lo - BACK_S, hi))?;
    let of_size = (asked.sizes)(&common, &iso_of(lo - BACK_S), &keys)?;
    let point = of_a_point(&common, home, &lines, hi);
    let helps = names::helps(root);
    let mut all: Vec<Whole> = known
        .iter()
        .map(|t| whole(t, &index, &logs, (&again, &helps)))
        .collect();
    for (w, size) in all.iter_mut().zip(of_size) {
        w.size = size;
        let weights = w
            .task
            .sum
            .agents
            .iter()
            .map(|((_, model), (_, n))| weigh(model, &[n[0], n[1], n[2], 0, n[3], n[4]]));
        w.points = point.map(|p| weights.sum::<f64>() / p);
    }
    // the shortest first, by the time told
    all.sort_by(|a, b| a.secs().total_cmp(&b.secs()));
    let few = all.len() < FEW;
    let mut said = Vec::new();
    if !few {
        let ranked = "Each row is ranked by itself, so a column is not one task.";
        notes.push(ranked.to_owned());
        said.push(ranked.to_owned());
    }
    let found = all.iter().filter(|w| !w.builders.is_empty()).count();
    if found < all.len() {
        notes.push(format!(
            "What a transcript tells is of {found} of {} tasks, the others' not found.",
            all.len()
        ));
        said.push(format!(
            "The compiles, crates compiled and fetched, test runs, handing in, and reading and writing are of the tasks whose \
             builder's transcript is found, {found} of {}.",
            all.len()
        ));
    }
    if !said.is_empty() {
        let _ = writeln!(out, "\n{}", said.join(" "));
    }
    let lost: Vec<String> = all
        .iter()
        .filter_map(|w| Some(format!("{} ({})", w.name, clock(w.lost()?))))
        .collect();
    if !lost.is_empty() {
        notes.push(format!(
            "The usage log lacks work of these, so their tokens count too low: {}.",
            short::named(&lost)
        ));
        let _ = write!(
            out,
            "\nThe usage log lacks work of these, so their tokens and points are too low by it: {}.\n",
            lost.join("; ")
        );
    }
    out.push('\n');
    if !notes.is_empty() {
        let _ = writeln!(top, "\n{}", notes.join(" "));
    }
    let mut each = top.clone() + "\n";
    top.push('\n');
    table(&mut out, &all, clock);
    table(&mut top, &all, short::brief);
    let began = all.iter().filter_map(|w| Some(w.builders.first()?.span.0));
    let machine = machine::Machine::read(&common, began.fold(lo, f64::min));
    out.push_str("\nHow busy the machine was from the first of it to the last:\n\n");
    for figure in machine.told((lo, hi), &[]) {
        bullet(&mut out, 0, &figure);
    }
    let ids: Vec<String> = all.iter().flat_map(|w| ids_of(&w.name)).collect();
    let titles = titles(root, &ids);
    for w in &mut all {
        let own = ids_of(&w.name);
        w.titles = own
            .iter()
            .filter_map(|id| titles.get(id).cloned())
            .collect();
    }
    for w in &all {
        bullet(
            &mut each,
            0,
            &format!("{}: {}", short::numbered(w), clock(w.secs())),
        );
    }
    let told: Vec<(String, &Whole)> = if few {
        all.iter().map(|w| (String::new(), w)).collect()
    } else {
        // the slowest is told, and one of each of three ranks
        let ranked: Vec<&Task> = all.iter().rev().map(|w| w.task).collect();
        let mut told = percentiles(&ranked);
        match told.last_mut().filter(|t| t.1.key == ranked[0].key) {
            Some(last) => last.0.push_str(", and the slowest"),
            None => told.push(("the slowest".to_owned(), ranked[0])),
        }
        let whole = |key: &str| all.iter().find(|w| w.task.key == key);
        let told = told.into_iter();
        told.filter_map(|(name, task)| Some((name, whole(&task.key)?)))
            .collect()
    };
    let answers = answers(told.iter().flat_map(|t| &t.1.files));
    let (mut unnamed, mut told_s) = (0.0, 0.0);
    let mut tasks = String::new();
    for (name, w) in &told {
        let totals = totals(w, &machine);
        tell(&mut out, (name, w), &totals, &answers);
        tasks.push_str(&short::task((name, w), &totals, &answers));
        for s in w.builders.iter().flat_map(|b| &b.told) {
            unnamed += s.unnamed;
            told_s += s.secs();
        }
    }
    let share = fixed(100.0 * unnamed / f64::max(told_s, 1.0), 1);
    let unnamed = format!(
        "Known only by what came before and after it: {share}% of the told tasks' time, {}",
        clock(unnamed)
    );
    let _ = writeln!(out, "\n{unnamed}.");
    let whole: Vec<&Whole> = told.iter().map(|t| t.1).collect();
    // the middle one of an even number is the shorter of the two
    let middle = &all[(all.len() - 1) / 2];
    let times = (!few).then(|| all[all.len() - 1].secs() / middle.secs());
    let stood_out = short::stood_out(&whole, &answers, times);
    let short = whole::shown(&format!("{top}{tasks}\n{stood_out}{unnamed}.\n"));
    // a target's help that a line cut short stands whole behind it
    for (target, help) in &helps {
        let said = |help: &str| format!("'make {target}' ({help})");
        let cut = calls::short(help, short::NAME);
        if cut.ends_with("...") {
            out = whole::turned(&out, &said(&cut), &said(&whole::kept(&cut, help)));
        }
    }
    Ok(Report {
        lines: each,
        short,
        full: Some(out),
        look: look::Look::of(root, helps),
        common,
        span: (iso_of(lo), iso_of(hi)),
    })
}

// `karo-gate measure ttt [--root <tree>] --since <utc> [--until <utc>]`, or `--text <page> [--step <task>[.<n>]]` for what is kept of one as text; `asked` finding what the tasks changed and compiled again.
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, asked: Asked) -> Reply {
    let [since, until, root] = ["--since", "--until", "--root"].map(Spec::value);
    let [text, step] = ["--text", "--step"].map(Spec::value);
    let specs = [since, until, root, text, step, Spec::flag("--lists")];
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => {
            let usage = format!("usage: karo-gate measure ttt [--root <tree>] --since 24h|ISO [--until ISO] [--lists] | --text <page> [--step <task>[.<n>]]\n{why}\n");
            return reply(String::new(), usage, 2);
        }
    };
    let page = p.text("--text", "");
    if !page.is_empty() || !p.text("--step", "").is_empty() {
        let common = common_of(Path::new(p.text("--root", ".")));
        let read = common.and_then(|c| text::read(&c, page, p.text("--step", "")));
        return match read {
            Ok(said) => reply(said, String::new(), 0),
            Err(why) => reply(String::new(), format!("ttt: {why}\n"), 1),
        };
    }
    let window = (p.text("--since", "24h"), p.text("--until", ""));
    let homes = (home.join(".claude/projects"), home.to_owned());
    match run(
        Path::new(p.text("--root", ".")),
        window,
        (&homes.0, &homes.1),
        asked,
        now,
    ) {
        Ok(got) => {
            let mut said = if p.on("--lists") {
                got.short
            } else {
                got.lines
            };
            if let Some(full) = got.full {
                let span = (got.span.0.as_str(), got.span.1.as_str());
                let name = page::name(span);
                let at = match page::write(&got.common, &name, &full, &got.look) {
                    Ok(at) => {
                        let _ =
                            writeln!(said, "\nFor a model, never the page: make ttt TEXT={name}");
                        page::link(&at)
                    }
                    Err(why) => format!("not written, {why}"),
                };
                let _ = writeln!(said, "\nThe report, every step told: {at}");
            }
            reply(said, String::new(), 0)
        }
        Err(why) => reply(String::new(), format!("ttt: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;

// `make ttt SINCE=<utc> [UNTIL=<utc>]`: THE report of what the tasks finished in a stretch took in time, turns and tokens, laid out the same
// way each time (S2888), as the GM approved it on 2026-12-29.
//
// THE TABLE: the 10th percentile, the middle, the 90th and the greatest, each row ranked by itself. Turns and tokens are the usage
// log's, by the same [`super::read`] that `make task-time-turns-and-tokens` prints; so is the time of a task whose transcripts are gone. The
// time of every other, and the rest, come from the builders' transcripts, their logged steps ([`steps`]) and the tasks' commits.
//
// FOUR TASKS TOLD: those of the 10th percentile, the middle and the 90th by time, and the slowest, each from start to end ([`story`]).
//
// THE SCREEN GETS THE SHORT REPORT ([`short`]), whole and to be shown as printed. THE FULL ONE goes to a page ([`page`]) whose path the short
// one ends with, never to the screen: every stretch's rows, what ran beside it, the machine and what its commands answered. No row
// is an "other": what is left past the last row, under [`REST`] of its stretch, is named in one line. Under each, the answers to question 13
// of `docs/process/question-lists/speed-ups.md`.
//
// NEEDLESS COMPILES have rows of their own only where there is one.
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
use steps::{Built, Steps};
use story::{Answers, Stretch};

mod calls;
mod machine;
mod names;
mod page;
mod parts;
mod short;
mod steps;
mod story;
mod why;

// The share of a stretch that its last rows, named in one line, stay under; and that a told task's own clock may differ from the log's by.
// PROCESS: GUESS (the GM, 2026-12-29: no row for the rest above 5%)
const REST: f64 = 0.05;

// The most letters and lines the short report has, its last line, the page's path, counted as [`PATH`]: its bullets are made fewer till it fits.
// PROCESS: GUESS (the GM, 2026-12-29: "the full version is way too big to be useful"; one screen or two)
const LETTERS: usize = 6_000;
// PROCESS: GUESS (the form's own bound, as above)
const LINES: usize = 80;
// PROCESS: GUESS (the longest path of a page is some 100 letters, with the words before it and an empty line above)
const PATH: (usize, usize) = (200, 2);

// Each task's crates touched and lines of code, of tests and of all else, none where its commits are not found (`karo_gate_pace`'s `sizes`).
pub type Sizes<'a> =
    &'a dyn Fn(&Path, &str, &[(String, Vec<String>)]) -> Result<Vec<Option<[usize; 4]>>, String>;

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
    title: String,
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
            .sum()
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

// The table, its times written by `clock`, its rows named in `few` words or in full.
fn table(out: &mut String, all: &[Whole], (clock, few): (fn(f64) -> String, bool)) {
    let of = |few_words: &'static str, whole: &'static str| if few { few_words } else { whole };
    let told = |w: &Whole, x: f64| (!w.builders.is_empty()).then_some(x);
    let size = |w: &Whole, n: usize| w.size.map(|s| whole_number(s[n]));
    let hundredth = |x: f64| fixed(x, 2);
    let built = |f: fn(&Built) -> u64| move |w: &Whole| told(w, count(f(&w.built)));
    let (compiles, crates) = (built(|b| b.compiles), built(|b| b.crates));
    let (fetched, tests) = (built(|b| b.fetched), built(|b| b.tests));
    let (again, missed) = (built(|b| b.again), built(|b| b.missed));
    let columns: [Column; 18] = [
        ("time", clock, &|w| Some(w.secs())),
        ("turns", plain, &|w| Some(float(w.task.sum.turns))),
        ("tokens, millions", hundredth, &|w| Some(float(w.task.sum.tokens) / 1e6)),
        ("points of the week", hundredth, &|w| w.points),
        ("compiles", plain, &compiles),
        ("compiling", clock, &|w| Some(w.minutes(super::COMPILE))),
        ("waiting for a compile slot", clock, &|w| Some(w.minutes("waiting on a build slot"))),
        (of("crates compiled", "crates compiled, a crate twice counted twice"), plain, &crates),
        (of("crates fetched ready-made", "crates fetched ready-made from the shared cache"), plain, &fetched),
        ("crates changed", plain, &|w| size(w, 0)),
        ("test runs", plain, &tests),
        ("handing in", clock, &|w| told(w, w.in_kind(&[Kind::HandIn]))),
        ("reading and writing code", clock, &|w| told(w, w.in_kind(&[Kind::Read, Kind::Write]))),
        ("lines of code", plain, &|w| size(w, 1)),
        ("lines of tests", plain, &|w| size(w, 2)),
        ("lines not code", plain, &|w| size(w, 3)),
        (of("NEEDLESS: crates compiled again", "NEEDLESS: crates compiled again by the same task, unchanged"), plain, &again),
        (of("NEEDLESS: crates another builder had", "NEEDLESS: crates another builder had compiled already, the shared cache not serving them (at least)"), plain, &missed),
    ];
    head(
        out,
        &[
            "each task",
            "10th percentile",
            "middle",
            "90th percentile",
            "greatest",
        ],
    );
    for (name, said, of) in columns {
        let mut each: Vec<f64> = all.iter().filter_map(of).collect();
        each.sort_by(f64::total_cmp);
        let none = each.last().is_none_or(|most| *most <= 0.0);
        if name.starts_with("NEEDLESS") && none {
            continue;
        }
        let at = |tenths: usize| {
            let rank = (each.len() * tenths).div_ceil(10).checked_sub(1);
            rank.map_or_else(|| "-".to_owned(), |r| said(each[r]))
        };
        line(out, &[name.to_owned(), at(1), at(5), at(9), at(10)]);
    }
}

// The rows of a stretch, longest first, its last ones named in one line.
fn rows(out: &mut String, s: &Stretch) {
    let mut each: Vec<(&String, f64)> = s.rows.iter().map(|(k, v)| (k, *v)).collect();
    each.retain(|r| r.1 > 0.0);
    each.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (mut left, all) = (s.secs(), s.secs());
    let mut rest = Vec::new();
    for (row, took) in each {
        if left <= REST * all {
            rest.push(row.clone());
            continue;
        }
        left -= took;
        let _ = writeln!(out, "  * {}: {row}", clock(took));
    }
    // a gap is told by its place where it has a row; the shortest ones, by how many they are
    let (gaps, mut rest): (Vec<String>, Vec<String>) =
        rest.into_iter().partition(|r| r.starts_with(story::GAP));
    if !gaps.is_empty() {
        rest.push(format!(
            "{} between them that no step logs",
            several(gaps.len(), "short gap")
        ));
    }
    if !rest.is_empty() {
        let together = if rest.len() > 1 { ", together" } else { "" };
        let _ = writeln!(out, "  * {}{together}: {}", clock(left), rest.join("; "));
    }
    for (row, took) in s.beside.iter().filter(|r| *r.1 >= REST) {
        let _ = writeln!(out, "  * at the same time, {}: {row}", clock(*took));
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
    let end = if n == N::from(1) { "" } else { "s" };
    format!("{n} {what}{end}")
}

// What the answers of a stretch's calls say: a refusal's first words, a run cut off at its time limit, the tests run or why none was.
fn notes(out: &mut String, s: &Stretch, answers: &Answers) {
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
            let _ = writeln!(
                out,
                "  * `make {first}` was cut off at its time limit after {took}; its check went on"
            );
            continue;
        }
        if *red {
            let why = says(&["refused", "BLOCKED", "FAILED", "error", "stopped before"]);
            // the harness's own first line says only the code
            let why = why
                .or_else(|| text.lines().find(|l| !l.starts_with("Exit code")))
                .unwrap_or_default();
            let _ = writeln!(
                out,
                "  * `make {first}` came back red after {took}: {}",
                calls::short(why, 160)
            );
            continue;
        }
        if let Some(tested) = tested(call, s, answers) {
            let said = match (tested.ran, tested.why) {
                (0, Some(NOT_SAID)) => "tests ran; the output does not say how many".to_owned(),
                (0, Some(NO_REASON)) => "no test ran, and the output does not say why".to_owned(),
                (0, _) => format!(
                    "no test ran: {}",
                    calls::short(says(&NONE_RAN).unwrap_or_default(), 160)
                ),
                (n, _) => format!("{} ran", several(n, "test")),
            };
            let _ = writeln!(out, "  * `make {first}`: {said}");
        }
    }
}

// Question 13's two lines for `builder`.
fn together(out: &mut String, builder: &Builder, answers: &Answers) {
    let turns = story::turns(&builder.agent, answers);
    let free = turns.iter().filter(|t| t.2.is_none());
    let free: Vec<String> = free.map(|t| format!("turn {} (`{}`)", t.0, t.1)).collect();
    let mut waited: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (n, _, why) in &turns {
        if let Some(why) = why {
            waited.entry(why).or_default().push(n.to_string());
        }
    }
    let waited: Vec<String> = waited
        .iter()
        .map(|(why, n)| {
            format!(
                "{why} ({} {})",
                if n.len() == 1 { "turn" } else { "turns" },
                n.join(", ")
            )
        })
        .collect();
    let or_none = |each: &[String]| {
        if each.is_empty() {
            "none".to_owned()
        } else {
            each.join("; ")
        }
    };
    let _ = writeln!(
        out,
        "* **Turns that could have gone with the one before, in one command** (by rule: they use nothing its answer first showed): {} of {}: {}. \
         The others waited for: {}.",
        free.len(),
        turns.len(),
        or_none(&free),
        or_none(&waited)
    );
    let mut alone: BTreeMap<&str, (f64, Waits)> = BTreeMap::new();
    for (step, (took, waits)) in builder.told.iter().flat_map(|s| &s.alone) {
        alone.entry(step).or_insert((0.0, *waits)).0 += took;
    }
    let (mut free, mut unknown) = (Vec::new(), Vec::new());
    let mut waiting: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (step, (took, waits)) in alone.iter().filter(|a| a.1 .0 >= REST) {
        let took = clock(*took);
        match waits {
            Waits::Nothing => free.push(format!("{step}, {took}, waits for nothing")),
            Waits::For(what) => waiting.entry(what).or_default().push(step),
            Waits::Unknown => unknown.push(format!("{step}, {took}")),
        }
    }
    let waiting: Vec<String> = waiting
        .iter()
        .map(|(what, each)| format!("for {what}: {}", each.join(", ")))
        .collect();
    let _ = writeln!(
        out,
        "* **Steps that ran alone and could run beside others**: {}. The others must wait, {}. Not known what they wait for: {}.",
        or_none(&free),
        or_none(&waiting),
        or_none(&unknown)
    );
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

fn tell(
    out: &mut String,
    (name, w): (&str, &Whole),
    machine: &machine::Machine,
    answers: &Answers,
) {
    let sum = &w.task.sum;
    let points = w
        .points
        .map_or_else(String::new, |p| format!(", {} points", fixed(p, 2)));
    let b = &w.built;
    let of = [
        several(b.compiles, "compile"),
        several(b.crates, "crate"),
        several(b.tests, "test run"),
    ];
    let [compiles, crates, tests] = of;
    // none is known of a task whose builder is not found
    let built = if w.builders.is_empty() {
        String::new()
    } else {
        format!("; {compiles}, {crates} compiled and {} fetched ready-made from the shared cache, {tests}", b.fetched)
    };
    let _ = writeln!(
        out,
        "\n## {}: {name}, {} ({})\n\n{}, {} million tokens{points}{built}.",
        clock(w.secs()),
        w.name,
        w.sized(),
        several(sum.turns, "turn"),
        millions(float(sum.tokens))
    );
    let (Some(first), Some(last)) = (w.builders.first(), w.builders.last()) else {
        out.push_str("\nNo transcript of its builder is found, so it cannot be told.\n");
        return;
    };
    let own = w.clocks();
    if let Some(lost) = w.lost() {
        let _ = writeln!(
            out,
            "NOT ALL OF IT IS IN THE USAGE LOG: its builders' own clocks, told below, come to {}, {} more than the log has builders at \
             work, so the turns, tokens and points above are too low.",
            clock(own),
            clock(lost)
        );
    }
    let _ = writeln!(
        out,
        "The machine: {}.",
        machine.told((first.span.0, last.span.1))
    );
    let mut end = None;
    for (n, b) in w.builders.iter().enumerate() {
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
        for s in &b.told {
            let turns = b
                .agent
                .turns
                .iter()
                .filter(|t| t.at >= s.span.0 && t.at < s.span.1)
                .count();
            let title = s.kind.title();
            let _ = writeln!(
                out,
                "* **{}: {title}** ({}{})",
                clock(s.secs()),
                several(turns, "turn"),
                machine.beside(s.span)
            );
            rows(out, s);
            notes(out, s, answers);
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

// The steps the event logs under `common` hold since `since` of the sessions `sids`, and every build that says what it compiled, whoever's;
// and when each call of theirs began. The other lines, nine in ten, are never parsed.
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
            let phase = held(l, "\"ev\":") == Some("Phase") && (ours || l.contains("\"content\""));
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

// The first task of those that [`called`] names together, as its file is named.
fn id_of(name: &str) -> String {
    let first = name.split([',', ' ']).next().unwrap_or(name);
    match first.strip_prefix('F') {
        Some(rest) => format!("F{}", rest.trim_start_matches('0')),
        None => first.to_owned(),
    }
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
    (first, helps): (&steps::First, &names::Helps),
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
    for (sent, agent) in all.iter().zip(&at).filter(|(a, _)| is_builder(a)) {
        let mine = steps::of(steps, agent);
        builders.push(Builder {
            span: story::clock(agent),
            told: story::stretches(agent, &mine, &others, helps),
            agent: sent.clone(),
        });
        own.extend(mine.into_iter().map(|s| (agent.sid.as_str(), s)));
    }
    Whole {
        task,
        name: called(&task.name),
        title: String::new(),
        points: None,
        size: None,
        built: steps::built(&own, first),
        builders,
        files: found.iter().map(|f| f.0.clone()).collect(),
    }
}

// The report twice: as the screen gets it, and as a page, none where there is no task to tell.
struct Report {
    short: String,
    full: Option<String>,
    common: PathBuf,
    span: (String, String),
}

fn run(
    root: &Path,
    (since, until): (&str, &str),
    homes: (&Path, &Path),
    sizes: Sizes,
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
        "# TTT: the time, turns and tokens of the {} tasks finished {} to {}\n",
        got.done,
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
            short: top,
            full: None,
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
    let first = steps::first(&logs.0);
    let of_size = sizes(&common, &iso_of(lo - BACK_S), &keys)?;
    let point = of_a_point(&common, home, &lines, hi);
    let helps = names::helps(root);
    let mut all: Vec<Whole> = known
        .iter()
        .map(|t| whole(t, &index, &logs, (&first, &helps)))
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
    let ranked = "Each row is ranked by itself, so a column is not one task.";
    notes.push(ranked.to_owned());
    let _ = write!(out, "\n{ranked}");
    let found = all.iter().filter(|w| !w.builders.is_empty()).count();
    if found < all.len() {
        notes.push(format!(
            "What a transcript tells is of {found} of {} tasks, the others' not found.",
            all.len()
        ));
        let _ = write!(
            out,
            " The compiles, crates compiled and fetched, test runs, handing in, and reading and writing are of the tasks whose \
             builder's transcript is found, {found} of {}.",
            all.len()
        );
    }
    let lost: Vec<String> = all
        .iter()
        .filter_map(|w| Some(format!("{} ({})", w.name, clock(w.lost()?))))
        .collect();
    if !lost.is_empty() {
        notes.push(format!(
            "The usage log lacks work of these, so their turns and tokens count too low: {}.",
            short::named(&lost)
        ));
        let _ = write!(
            out,
            "\n\nThe usage log lacks work of these, so their turns, tokens and points are too low by it: {}.",
            lost.join("; ")
        );
    }
    out.push_str("\n\n");
    let _ = write!(top, "\n{}\n\n", notes.join(" "));
    table(&mut out, &all, (clock, false));
    table(&mut top, &all, (short::brief, true));
    let began = all.iter().filter_map(|w| Some(w.builders.first()?.span.0));
    let machine = machine::Machine::read(&common, began.fold(lo, f64::min));
    let _ = writeln!(
        out,
        "\nThe machine over it all: {}.",
        machine.told((lo, hi))
    );
    // longest first, by the time told
    all.sort_by(|a, b| b.secs().total_cmp(&a.secs()));
    // the slowest is told, and one of each of three ranks
    let ids: Vec<String> = all.iter().map(|w| id_of(&w.name)).collect();
    let titles = titles(root, &ids);
    for (w, id) in all.iter_mut().zip(&ids) {
        w.title = titles.get(id).cloned().unwrap_or_default();
    }
    let ranked: Vec<&Task> = all.iter().map(|w| w.task).collect();
    let mut told = percentiles(&ranked);
    match told.last_mut().filter(|t| t.1.key == ranked[0].key) {
        Some(last) => last.0.push_str(", and the slowest"),
        None => told.push(("the slowest".to_owned(), ranked[0])),
    }
    let told: Vec<(&str, &Whole)> = told
        .iter()
        .filter_map(|(name, task)| {
            let w = all.iter().find(|w| w.task.key == task.key)?;
            Some((name.as_str(), w))
        })
        .collect();
    let answers = answers(told.iter().flat_map(|t| &t.1.files));
    let (mut unnamed, mut told_s) = (0.0, 0.0);
    for one in &told {
        tell(&mut out, *one, &machine, &answers);
        for s in one.1.builders.iter().flat_map(|b| &b.told) {
            unnamed += s.unnamed;
            told_s += s.secs();
        }
    }
    let share = fixed(100.0 * unnamed / f64::max(told_s, 1.0), 1);
    let unnamed = format!(
        "In no logged step: {share}% of the told tasks' time, each told by the command it ran in"
    );
    let _ = writeln!(out, "\n{unnamed}.");
    let whole: Vec<&Whole> = told.iter().map(|t| t.1).collect();
    let times = all[0].secs() / all[all.len() / 2].secs();
    let of = |most: &[usize]| {
        let stood_out = short::stood_out(&whole, &answers, (times, most));
        let tasks = told.iter().zip(most);
        let tasks = tasks.map(|(t, most)| short::task(*t, &answers, *most));
        format!(
            "{top}{}\n{stood_out}\n\n{unnamed}.\n",
            tasks.collect::<String>()
        )
    };
    let fits =
        |s: &String| s.chars().count() + PATH.0 <= LETTERS && s.lines().count() + PATH.1 <= LINES;
    let mut each = (1..=short::MOST).rev();
    let least = each.find(|n| fits(&of(&vec![*n; told.len()])));
    // the room that is left goes to one task after another, a bullet at a time
    let mut most = vec![least.unwrap_or(1); told.len()];
    let mut short = of(&most);
    for n in (0..told.len()).cycle().take(told.len() * short::MOST) {
        most[n] += 1;
        let more = Some(of(&most)).filter(|s| most[n] <= short::MOST && fits(s));
        match more {
            Some(more) => short = more,
            None => most[n] -= 1,
        }
    }
    Ok(Report {
        short,
        full: Some(out),
        common,
        span: (iso_of(lo), iso_of(hi)),
    })
}

// `karo-gate measure ttt [--root <tree>] --since <utc> [--until <utc>]`, `sizes` finding what the tasks changed.
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, sizes: Sizes) -> Reply {
    let specs = ["--since", "--until", "--root"].map(Spec::value);
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => {
            let usage = format!("usage: karo-gate measure ttt [--root <tree>] --since 24h|ISO [--until ISO]\n{why}\n");
            return reply(String::new(), usage, 2);
        }
    };
    let window = (p.text("--since", "24h"), p.text("--until", ""));
    let homes = (home.join(".claude/projects"), home.to_owned());
    match run(
        Path::new(p.text("--root", ".")),
        window,
        (&homes.0, &homes.1),
        sizes,
        now,
    ) {
        Ok(got) => {
            let mut said = got.short;
            if let Some(full) = got.full {
                let span = (got.span.0.as_str(), got.span.1.as_str());
                let at = match page::write(&got.common, span, &full) {
                    Ok(at) => at.display().to_string(),
                    Err(why) => format!("not written, {why}"),
                };
                let _ = writeln!(said, "\nEvery step, as a page: {at}");
            }
            reply(said, String::new(), 0)
        }
        Err(why) => reply(String::new(), format!("ttt: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;

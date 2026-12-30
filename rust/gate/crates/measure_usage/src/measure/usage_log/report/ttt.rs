// `make ttt SINCE=<utc> [UNTIL=<utc>] [FULL=1]`: THE report of what the tasks finished in a stretch took in time, turns and tokens, laid out the same
// way each time (S2888), as the GM approved it on 2026-12-29.
//
// THE TABLE: the 10th percentile, the middle, the 90th and the greatest, each row ranked by itself. Time, turns and tokens are the usage
// log's, by the same [`super::read`] that `make task-time-turns-and-tokens` prints, so the two never differ. The rest comes from the
// builders' transcripts, their logged steps ([`steps`]) and the tasks' commits.
//
// FOUR TASKS TOLD: those of the 10th percentile, the middle and the 90th by time, and the slowest, each from start to end ([`story`]), in lines
// that one message can show ([`short`]).
//
// `FULL=1` TELLS EACH STEP: every stretch's rows, what ran beside it, the machine and what its commands answered. No row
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
use super::super::read::{agents, Agent, Head, Index};
use super::super::{log, secs};
use super::token_spend::of_a_point;
use super::{common_of, float, head, line, millions, percentiles, read, weigh, Known, Task};
use crate::Reply;
use calls::Kind;
use karo_gate_core::record::args::{parse_with, Spec};
use names::Waits;
use steps::{Built, Steps};
use story::{Answers, Stretch};

mod calls;
mod machine;
mod names;
mod short;
mod steps;
mod story;

// How long before the stretch a task's transcripts, steps and commits are looked for.
// PROCESS: GUESS (a task that began earlier is told from there on)
const BACK_S: f64 = 2.0 * 86_400.0;
// The share of a stretch that its last rows, named in one line, stay under; and that a told task's own clock may differ from the log's by.
// PROCESS: GUESS (the GM, 2026-12-29: no row for the rest above 5%)
const REST: f64 = 0.05;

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

fn table(out: &mut String, all: &[Whole]) {
    let told = |w: &Whole, x: f64| (!w.builders.is_empty()).then_some(x);
    let size = |w: &Whole, n: usize| w.size.map(|s| whole_number(s[n]));
    let hundredth = |x: f64| fixed(x, 2);
    let built = |f: fn(&Built) -> u64| move |w: &Whole| told(w, count(f(&w.built)));
    let (compiles, crates) = (built(|b| b.compiles), built(|b| b.crates));
    let (fetched, tests) = (built(|b| b.fetched), built(|b| b.tests));
    let (again, missed) = (built(|b| b.again), built(|b| b.missed));
    let columns: [Column; 18] = [
        ("time", clock, &|w| Some(w.task.sum.at_work() * 60.0)),
        ("turns", plain, &|w| Some(float(w.task.sum.turns))),
        ("tokens, millions", hundredth, &|w| Some(float(w.task.sum.tokens) / 1e6)),
        ("points of the week", hundredth, &|w| w.points),
        ("compiles", plain, &compiles),
        ("compiling", clock, &|w| Some(w.minutes(super::COMPILE))),
        ("waiting for a compile slot", clock, &|w| Some(w.minutes("waiting on a build slot"))),
        ("crates compiled, a crate twice counted twice", plain, &crates),
        ("crates fetched ready-made from the shared cache", plain, &fetched),
        ("crates changed", plain, &|w| size(w, 0)),
        ("test runs", plain, &tests),
        ("handing in", clock, &|w| told(w, w.in_kind(&[Kind::HandIn]))),
        ("reading and writing code", clock, &|w| told(w, w.in_kind(&[Kind::Read, Kind::Write]))),
        ("lines of code", plain, &|w| size(w, 1)),
        ("lines of tests", plain, &|w| size(w, 2)),
        ("other lines", plain, &|w| size(w, 3)),
        ("NEEDLESS: crates compiled again by the same task, unchanged", plain, &again),
        ("NEEDLESS: crates another builder had compiled already, the shared cache not serving them (at least)", plain, &missed),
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
        if says(&[
            "was stopped, its check goes on",
            "and was moved to the background",
        ])
        .is_some()
        {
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
        if calls::kind(call) == Kind::Check {
            let tests = ran(text);
            let none = says(&[
                "no test",
                "nothing was compiled",
                "nothing to test",
                "kept output",
                "already green",
            ]);
            let said = match none {
                _ if tests > 0 => format!("{} ran", several(tests, "test")),
                Some(why) => format!("no test ran: {}", calls::short(why, 160)),
                None if s.rows.contains_key("running the tests") => {
                    "tests ran; the output does not say how many".to_owned()
                }
                None => "no test ran, and the output does not say why".to_owned(),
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
fn answers(files: &[PathBuf]) -> Answers {
    let mut out = HashMap::new();
    for text in files.iter().filter_map(|f| std::fs::read_to_string(f).ok()) {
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

fn tell(out: &mut String, (name, w): (&str, &Whole), machine: &machine::Machine, full: bool) {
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
        clock(sum.at_work() * 60.0),
        w.task.name,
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
             work, so the time, turns, tokens and points above are too low.",
            clock(own),
            clock(lost)
        );
    } else if (own - sum.at_work() * 60.0).abs() > REST * own {
        let _ = writeln!(out, "Its builders' own clocks, told below, come to {}: the usage log leaves out the time it lay idle.", clock(own));
    }
    let _ = writeln!(
        out,
        "The machine: {}.",
        machine.told((first.span.0, last.span.1))
    );
    let answers = if full {
        answers(&w.files)
    } else {
        Answers::new()
    };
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
        if !full {
            out.push_str(&short::lines(&b.told));
            continue;
        }
        let mut checks = 0;
        for s in &b.told {
            let turns = b
                .agent
                .turns
                .iter()
                .filter(|t| t.at >= s.span.0 && t.at < s.span.1)
                .count();
            let title = if s.kind == Kind::Check {
                checks += 1;
                format!("{} {checks}", s.kind.title())
            } else {
                s.kind.title().to_owned()
            };
            let _ = writeln!(
                out,
                "* **{}: {title}** ({}{})",
                clock(s.secs()),
                several(turns, "turn"),
                machine.beside(s.span)
            );
            rows(out, s);
            notes(out, s, &answers);
        }
        together(out, b, &answers);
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
    first: &steps::First,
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
            told: story::stretches(agent, &mine, &others),
            agent: sent.clone(),
        });
        own.extend(mine.into_iter().map(|s| (agent.sid.as_str(), s)));
    }
    Whole {
        task,
        points: None,
        size: None,
        built: steps::built(&own, first),
        builders,
        files: found.iter().map(|f| f.0.clone()).collect(),
    }
}

fn run(
    root: &Path,
    (since, until): (&str, &str),
    homes: (&Path, &Path),
    sizes: Sizes,
    (now, full): (u64, bool),
) -> Result<String, String> {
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
    let got = read(&lines, &done, &mut |_, _| None);
    let known: Vec<&Task> = got
        .tasks
        .iter()
        .filter(|t| t.known == Known::Whole)
        .collect();
    let mut out = format!(
        "# TTT: the time, turns and tokens of the {} tasks finished {} to {}\n",
        got.done,
        iso_of(lo),
        iso_of(hi)
    );
    let mut lacking = got.missing.clone();
    lacking.extend(
        got.tasks
            .iter()
            .filter(|t| t.known != Known::Whole)
            .map(|t| t.name.clone()),
    );
    if !lacking.is_empty() {
        let _ = writeln!(
            out,
            "\nNo whole line in the usage log yet, so in no figure below (`make usage-fill`): {}.",
            lacking.join("; ")
        );
    }
    if known.is_empty() {
        out.push_str("\nNo task to tell.\n");
        return Ok(out);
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
    let mut all: Vec<Whole> = known
        .iter()
        .map(|t| whole(t, &index, &logs, &first))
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
    out.push_str("\nEach row is ranked by itself, so a column is not one task.");
    let found = all.iter().filter(|w| !w.builders.is_empty()).count();
    if found < all.len() {
        let _ = write!(
            out,
            " The compiles, crates compiled and fetched, test runs, handing in, and reading and writing are of the tasks whose \
             builder's transcript is found, {found} of {}.",
            all.len()
        );
    }
    let lost: Vec<String> = all
        .iter()
        .filter_map(|w| Some(format!("{} ({})", w.task.name, clock(w.lost()?))))
        .collect();
    if !lost.is_empty() {
        let _ = write!(
            out,
            "\n\nThe usage log lacks work of these, so their time, turns, tokens and points are too low by it: {}.",
            lost.join("; ")
        );
    }
    out.push_str("\n\n");
    table(&mut out, &all);
    let began = all.iter().filter_map(|w| Some(w.builders.first()?.span.0));
    let machine = machine::Machine::read(&common, began.fold(lo, f64::min));
    let _ = writeln!(
        out,
        "\nThe machine over it all: {}.",
        machine.told((lo, hi))
    );
    // longest first, as the usage report has them
    let mut told = percentiles(&known);
    match told.last_mut().filter(|t| t.1.key == known[0].key) {
        Some(last) => last.0.push_str(", and the slowest"),
        None => told.push(("the slowest".to_owned(), known[0])),
    }
    if !full {
        out.push_str("\nFour tasks from start to end. What took under 10 s is in the time of the step it stands beside; `make ttt FULL=1`, asked with the same SINCE and UNTIL, tells every step.\n");
    }
    let (mut unnamed, mut told_s) = (0.0, 0.0);
    for (name, task) in &told {
        for w in all.iter().filter(|w| w.task.key == task.key) {
            tell(&mut out, (name, w), &machine, full);
            for s in w.builders.iter().flat_map(|b| &b.told) {
                unnamed += s.unnamed;
                told_s += s.secs();
            }
        }
    }
    let place = if full {
        "each told above by where it lies"
    } else {
        "each told by where it lies with `FULL=1`"
    };
    let _ = writeln!(
        out,
        "\nIn no logged step: {}% of the told tasks' time, {place}.",
        fixed(100.0 * unnamed / f64::max(told_s, 1.0), 1)
    );
    Ok(out)
}

// `karo-gate measure ttt [--root <tree>] --since <utc> [--until <utc>] [--full]`, `sizes` finding what the tasks changed.
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, sizes: Sizes) -> Reply {
    let mut specs = ["--since", "--until", "--root"].map(Spec::value).to_vec();
    specs.push(Spec::flag("--full"));
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => {
            let usage = format!("usage: karo-gate measure ttt [--root <tree>] --since 24h|ISO [--until ISO] [--full]\n{why}\n");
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
        (now, p.on("--full")),
    ) {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(String::new(), format!("ttt: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;

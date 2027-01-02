// `make builder-turns`: where the turns of the fix builders started since a time went, a turn being one assistant message: its phases, and
// the turns our own tools cost it. A builder of under 15 turns is left out: it was stopped, or had nothing to build. A small task is one
// whose commits on `staging` hold 1 to 10 code lines, tests left out. The figures and their phases are S2211's
// (docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2211-builder-turns/results.md), so that a later count stands beside them; the
// last four rows are what S2538 set the read bar by. Behind each mean over all stands its standard error, `±`, by which a look at a landed
// change tells a miss from chance (S2620). THE LAST TWO ROWS ARE OF THE BUILDERS WHOSE LAST HAND-IN WENT THROUGH ALONE (S2767): where it was
// refused or a trial, the work done after it counts in `the last hand-in and after it` too, 17.6 turns a builder on 2026-12-29, which no
// form of the report can move.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::measure::taken_out::{TakenOut, ASK};
use karo_gate_core::scatter;
use serde_json::Value;

use super::events::re;
use super::model_trial::{records_of, text_of};
use super::reads::{every_transcript, git};
use crate::Reply;

// PROCESS: NONE - whom a report counts, S2211's own bound.
const LEAST: usize = 15;
// PROCESS: NONE - the context a late read comes at and the size past which a session counts as over the cap, as S2211 and S2538 measured
// them: fixed here, so that a knob moved later leaves the counts comparable.
const LATE: u64 = 100_000;
// PROCESS: NONE - as LATE.
const PAST: u64 = 300_000;
// PROCESS: NONE - the late reads S2538 lets through, over the bar of before and up to its own, in bytes.
const LET_IN: std::ops::RangeInclusive<usize> = 8_001..=16_000;
// PROCESS: NONE - how many figures a builder has, a row each.
const COUNTS: usize = 13;
const ROWS: [&str; COUNTS] = [
    "reading before the first edit or check",
    "work to the first make decide",
    "the first make decide to the last hand-in",
    "the last hand-in and after it",
    "all its turns",
    "calls the read bar refused",
    "openings cut at 30,000 characters",
    "calls refused for a guard file written from the shell",
    "calls any guard refused",
    "turns with a read refused",
    "late reads of 8,001 to 16,000 bytes",
    "bytes read late, thousands",
    "of 100 builders, those past 300,000 tokens of context",
];

// PROCESS: NONE - how many figures are of the hand-in that went through, a row each.
const THROUGH: usize = 2;
const THROUGH_ROWS: [&str; THROUGH] = [
    "a hand-in that went through and after it",
    "of 100 such hand-ins, those that placed the report",
];
// What a hand-in that went through says, one of them; a builder that cuts its output keeps the last.
const WENT: [&str; 3] = [
    " committed as ",
    ", and committed there",
    "builder-done: the report ",
];

static BRIEF: LazyLock<Regex> =
    LazyLock::new(|| re(r"BUILDER-BRIEF \S+ ([ST][0-9]+[a-z]?)\S* KIND=fix\b"));
static EDITS: LazyLock<Regex> =
    LazyLock::new(|| re(r"make (?:builder-checks|rust-test|crate-checks)|<<|sed -i"));
static CODE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?!docs/|specs/)(?!.*tests).*\.(?:rs|sh|mk|js|json)$"));
static SUBJECT: LazyLock<Regex> = LazyLock::new(|| re(r"\b[ST][0-9]+[a-z]?\b"));

fn hit(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// A builder's task, its figures a row, and those of its last hand-in where that went through.
type Counted = (String, [f64; COUNTS], Option<[f64; THROUGH]>);

// What one builder's transcript counts; None where it is no fix builder's, began before `since` or is too short.
fn one(records: &[Value], since: &str) -> Option<Counted> {
    let first = records.iter().find(|r| r["type"] == "user")?;
    let brief = BRIEF
        .captures(&text_of(&first["message"]["content"]))
        .ok()??[1]
        .to_owned();
    let began = first["timestamp"].as_str().unwrap_or_default();
    // a turn: whether it edited or checked, asked `make decide`, handed in
    let mut turns: Vec<(&Value, [bool; 3])> = Vec::new();
    let mut n = [0.0; COUNTS];
    // each call that may read a file by its id, its turn's context beside it; the turn whose read was last refused; the largest context
    let (mut readers, mut refused_at, mut peak) = (BTreeMap::new(), 0, 0);
    // each hand-in's call by its id, with its turn and whether it places the report; the last one that went through
    let (mut hand_ins, mut through) = (BTreeMap::new(), None);
    // a transcript also keeps copies of its messages, in the requests it sent (`api-request-blob`)
    for r in records
        .iter()
        .filter(|r| r["type"] == "user" || r["type"] == "assistant")
    {
        let parts = r["message"]["content"].as_array();
        if r["type"] == "assistant" && turns.last().is_none_or(|t| *t.0 != r["message"]["id"]) {
            turns.push((&r["message"]["id"], [false; 3]));
        }
        let used = &r["message"]["usage"];
        let context = [
            "input_tokens",
            "cache_read_input_tokens",
            "cache_creation_input_tokens",
        ]
        .iter()
        .filter_map(|k| used[k].as_u64())
        .sum::<u64>();
        peak = peak.max(context);
        for part in parts.into_iter().flatten() {
            let at = turns.len().saturating_sub(1);
            if let (true, Some(turn)) = (part["type"] == "tool_use", turns.last_mut()) {
                let cmd = part["input"]["command"].as_str().unwrap_or_default();
                let handed = cmd.contains("make builder-done");
                if handed {
                    let places = cmd.contains(" REPORT=");
                    hand_ins.insert(part["id"].to_string(), (at, places));
                }
                if part["name"] == "Read" || part["name"] == "Bash" && !cmd.contains("make ") {
                    readers.insert(part["id"].to_string(), context);
                }
                let edits = part["name"] == "Edit" || part["name"] == "Write" || hit(&EDITS, cmd);
                turn.1[0] |= edits && !handed;
                turn.1[1] |= cmd.contains("make decide");
                turn.1[2] |= handed;
            } else if part["type"] == "tool_result" {
                let (said, words) = (&part["content"], part["content"].as_str());
                let said = words.map_or_else(|| text_of(said), str::to_owned);
                let call = hand_ins.get(&part["tool_use_id"].to_string());
                if let (Some(call), true) = (call, WENT.iter().any(|w| said.contains(w))) {
                    through = Some(*call);
                }
                let refused = part["is_error"] == true && said.contains("BLOCKED");
                let barred = refused && said.contains("a builder's call reads at most");
                n[5] += f64::from(barred);
                if barred && refused_at != turns.len() {
                    refused_at = turns.len();
                    n[9] += 1.0;
                }
                let late = readers.get(&part["tool_use_id"].to_string());
                if part["is_error"] != true && late.is_some_and(|at| *at >= LATE) {
                    n[10] += f64::from(LET_IN.contains(&said.len()));
                    n[11] += f64::from(u32::try_from(said.len()).unwrap_or(u32::MAX)) / 1000.0;
                }
                n[6] += f64::from(turns.len() <= 3 && said.starts_with("<persisted-output"));
                n[7] += f64::from(refused && said.contains("a GUARD FILE written from a shell"));
                n[8] += f64::from(refused);
            }
        }
    }
    n[12] = if peak > PAST { 100.0 } else { 0.0 };
    let all = turns.len();
    let from = |at: usize, k: usize| (at..all).find(|i| turns[*i].1[k]).unwrap_or(all);
    let edit = from(0, 0);
    let decide = from(edit, 1);
    let last = turns.iter().rposition(|t| t.1[2]).unwrap_or(all);
    let hand_in = last.max(decide);
    let marks = [edit, decide - edit, hand_in - decide, all - hand_in, all];
    for (row, turns) in n.iter_mut().zip(marks) {
        *row = f64::from(u32::try_from(turns).unwrap_or(u32::MAX));
    }
    // read from the hand-in itself, since a small change may never ask `make decide`
    let through = through
        .filter(|(at, _)| *at == last)
        .map(|(at, places)| [count(all - at), if places { 100.0 } else { 0.0 }]);
    (all >= LEAST && began >= since).then_some((brief, n, through))
}

// Each task's code lines, over the commits of `staging` whose subject opens with it, those `gone` names as taken out again left aside.
fn sizes(log: &str, gone: &TakenOut) -> BTreeMap<String, u64> {
    // a task's commits, each its hash and its lines
    let mut own: BTreeMap<String, Vec<(String, u64)>> = BTreeMap::new();
    let (mut sha, mut task) = (String::new(), String::new());
    for line in log.lines() {
        if let Some((at, subject)) = line.strip_prefix('@').and_then(|l| l.split_once(' ')) {
            at.clone_into(&mut sha);
            let found = SUBJECT.find(subject).ok().flatten();
            task = found.map_or_else(String::new, |m| m.as_str().to_owned());
        } else if let [added, deleted, path] = line.split('\t').collect::<Vec<_>>()[..] {
            let count = |s: &str| s.parse::<u64>().unwrap_or(0);
            if hit(&CODE, path) {
                let lines = count(added).max(count(deleted));
                own.entry(task.clone())
                    .or_default()
                    .push((sha.clone(), lines));
            }
        }
    }
    let lines = |of| {
        gone.standing(of, |c: &(String, u64)| &c.0, |_| true)
            .iter()
            .map(|c| c.1)
            .sum()
    };
    own.into_iter()
        .map(|(task, of)| (task, lines(of)))
        .collect()
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn mean(of: &[f64]) -> f64 {
    of.iter().fold(0.0, |a, b| a + b) / count(of.len().max(1))
}

// `measure builder-turns <root> <since, ISO UTC>`
#[must_use]
pub fn cli(args: &[String], projects: &Path) -> Reply {
    let [root, since] = args else {
        return super::reply(
            String::new(),
            "usage: make builder-turns SINCE=<ISO UTC>\n".to_owned(),
            2,
        );
    };
    let from = karo_check_rounds::checks::arbiter::epoch_iso(since);
    let fresh = |p: &Path| {
        let at = std::fs::metadata(p).and_then(|m| m.modified()).ok();
        at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .is_some_and(|t| t.as_secs_f64() >= from)
    };
    let found: Vec<_> = every_transcript(projects, fresh)
        .iter()
        .filter_map(|p| one(&records_of(p), since))
        .collect();
    let since = format!("--since={since}");
    let staging = karo_project::text("{branches.staging}");
    let log = [
        "log",
        &since,
        "--no-merges",
        "--format=@%H %s",
        "--numstat",
        staging,
    ];
    let gone = git(Path::new(root), &[&ASK[..], &[staging]].concat());
    let size = sizes(&git(Path::new(root), &log), &TakenOut::read(&gone));
    let small = |t: &str| size.get(t).is_some_and(|n| (1..=10).contains(n));
    let few = found.iter().filter(|b| small(&b.0)).count();
    let mut out = format!(
        "| a builder, at the mean | {few} small tasks | all {} |\n|---|---:|---:|\n",
        found.len()
    );
    let mut row = |name: &str, of: &dyn Fn(&Counted) -> Option<f64>| {
        let every: Vec<f64> = found.iter().filter_map(of).collect();
        let few = found.iter().filter(|b| small(&b.0)).filter_map(of);
        let _ = writeln!(
            out,
            "| {name} | {:.2} | {:.2}{} |",
            mean(&few.collect::<Vec<_>>()),
            mean(&every),
            scatter::behind(scatter::mean(&every))
        );
    };
    for (i, name) in ROWS.iter().enumerate() {
        row(name, &|b| Some(b.1[i]));
    }
    for (i, name) in THROUGH_ROWS.iter().enumerate() {
        row(name, &|b| b.2.map(|n| n[i]));
    }
    super::reply(out, String::new(), 0)
}

#[cfg(test)]
mod tests;

// The figures a trial's answer rests on, read off the records over a span: how busy the machine was while something compiled, the minutes of
// compiling a task, and any setting that is a number.
//
// Only samples with a compiler at work are read. The machine stands idle for hours between two batches of work, so a mean over all of a day
// says how long the work paused and not what it was done under.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use karo_lane_facts::knobs;
use karo_os::iso;
use serde_json::Value;

use crate::measure::how_sure::known::Period;
use crate::measure::how_sure::sums::num;

pub type Figures = BTreeMap<String, f64>;

pub const COMPILE_MIN: &str = "compile-min";
// The sampler's folder under the git common directory, by the name that `karo_lane_facts::machine_load` reads it by.
const SAMPLES: &str = "karo-events/samples";
// The log of finished tasks, by the name that the `pace` crate reads it by.
const FINISHED: &str = "karo-events/usage/usage.jsonl";
// The samples under which a span tells nothing: ten minutes of them. GUESS.
// PROCESS: GUESS
pub const FEWEST: usize = 60;

// What each figure that is no setting is, as it is told.
pub const MEASURED: [(&str, &str); 6] = [
    (
        "processor-wait",
        "% of the time work waited for a processor",
    ),
    ("disk-wait", "% of the time all work waited for the disk"),
    ("memory-wait", "% of the time all work waited for memory"),
    ("memory-gib", "GiB of memory in use"),
    ("ghz", "GHz, the processors' mean speed"),
    (COMPILE_MIN, "minutes of compiling a task that compiled"),
];

// When a line of a log was written, read off its head alone: a day holds 8,000 samples of 2 kB.
pub fn written(line: &str) -> Option<f64> {
    let at = line.strip_prefix("{\"utc\":\"").and_then(|l| l.get(..20));
    at.and_then(iso::parse)
}

// The files of `dir` whose names begin with `name`, written to since `from`.
pub fn files(dir: &Path, name: &str, from: f64) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let last = e.metadata().and_then(|m| m.modified()).ok();
        let last = last.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        let mine = e.file_name().to_string_lossy().starts_with(name) && e.path().is_file();
        if mine && last.is_some_and(|w| w.as_secs_f64() >= from) {
            out.push(e.path());
        }
    }
    out
}

// Each line of `file`, one at a time: a log of ours may hold hundreds of megabytes.
pub fn each_line(file: &Path, mut take: impl FnMut(&str)) {
    let Ok(file) = std::fs::File::open(file) else {
        return;
    };
    for line in BufReader::new(file).split(b'\n').map_while(Result::ok) {
        take(&String::from_utf8_lossy(&line));
    }
}

// Each of the sampler's lines within `over`, with its time.
pub fn samples(common: &Path, over: Period, mut take: impl FnMut(f64, &str)) {
    for file in files(&common.join(SAMPLES), "mem-samples", over.0) {
        each_line(&file, |line| {
            if let Some(at) = written(line).filter(|t| (over.0..over.1).contains(t)) {
                take(at, line);
            }
        });
    }
}

// The readings of one sample that had a compiler at work, by the names of [`MEASURED`].
fn sample(line: &str) -> Option<[(&'static str, Option<f64>); 5]> {
    let s: Value = serde_json::from_str(line).ok()?;
    if s["rustc"].as_u64().unwrap_or(0) == 0 {
        return None;
    }
    // the kernel's average of a minute
    let own = |k: &str| s["own"][k][1].as_f64();
    Some([
        ("processor-wait", own("cpu_some")),
        ("disk-wait", own("io_full")),
        ("memory-wait", own("mem_full")),
        (
            "memory-gib",
            s["anon"].as_f64().map(|b| b / 1_073_741_824.0),
        ),
        ("ghz", s["cpu_ghz"].as_f64()),
    ])
}

// The mean of each reading over the samples of `over`, one held by fewer than [`FEWEST`] left out.
fn machine(common: &Path, over: Period) -> Figures {
    let mut held: BTreeMap<&str, (f64, usize)> = BTreeMap::new();
    samples(common, over, |_, line| {
        for (name, read) in sample(line).into_iter().flatten() {
            if let Some(v) = read {
                let sum = held.entry(name).or_default();
                *sum = (sum.0 + v, sum.1 + 1);
            }
        }
    });
    held.into_iter()
        .filter(|(_, (_, n))| *n >= FEWEST)
        .map(|(name, (sum, n))| (name.to_owned(), sum / num(n)))
        .collect()
}

// The mean minutes of compiling a task, over the tasks finished within `over` that compiled, by the log of finished tasks.
fn compiling(common: &Path, over: Period) -> Option<f64> {
    let (mut sum, mut tasks) = (0.0, 0);
    each_line(&common.join(FINISHED), |line| {
        if !written(line).is_some_and(|t| (over.0..over.1).contains(&t)) {
            return;
        }
        let row: Value = serde_json::from_str(line).unwrap_or_default();
        let minutes = row["minutes"]["by"]["compile"].as_f64();
        if let Some(m) = minutes.filter(|m| *m > 0.0) {
            sum += m;
            tasks += 1;
        }
    });
    (tasks > 0).then(|| sum / num(tasks))
}

// The figures of [`MEASURED`] over `over`, to a hundredth; one that no record holds is left out.
pub fn measured(common: &Path, over: Period) -> Figures {
    let mut all = machine(common, over);
    if let Some(m) = compiling(common, over) {
        all.insert(COMPILE_MIN.to_owned(), m);
    }
    for v in all.values_mut() {
        *v = (*v * 100.0).round() / 100.0;
    }
    all
}

// The value of `figure` now: one of `measured`, else the setting of that name.
pub fn now(tree: &Path, measured: &Figures, figure: &str) -> Option<f64> {
    if let Some(v) = measured.get(figure) {
        return Some(*v);
    }
    knobs::value(tree, figure).ok()?.parse().ok()
}

// The setting that says whether validation runs, and the log that holds its moves.
pub const VALIDATION: &str = "validation";
const LANE_LOG: &str = "lane.jsonl";
// The share of a span that must lie between two states of validation for it to have been turned: a hold of minutes is none. GUESS.
// PROCESS: GUESS
const TURNED: f64 = 0.5;

// The moves of validation in the lane's log, `(when, whether it ran from then on)`. Two things stop it, the setting and a hold of the lane, by
// which it has been off since 2026-12-22 with the setting at `on`; it runs while neither does.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near
pub fn validation(common: &Path) -> Vec<(f64, bool)> {
    let (mut held, mut off, mut moves) = (false, false, Vec::new());
    each_line(&karo_text::names::lane_dir(common).join(LANE_LOG), |line| {
        // the log is large, so a line is parsed only where it can be one
        if !["\"hold\"", "\"release\"", "\"validation\""]
            .iter()
            .any(|w| line.contains(w))
        {
            return;
        }
        let row: Value = serde_json::from_str(line).unwrap_or_default();
        match row["event"].as_str() {
            Some("hold") => held = true,
            Some("release") => held = false,
            Some("knob") if row["knob"] == VALIDATION => off = row["to"] == "off",
            _ => return,
        }
        if let Some(at) = row["utc"].as_str().and_then(iso::parse) {
            moves.push((at, !held && !off));
        }
    });
    moves
}

// The share of `over` in which validation ran, by its `moves`; before the first of them it ran.
pub fn ran(moves: &[(f64, bool)], over: Period) -> f64 {
    let (mut on, mut from, mut ran) = (true, over.0, 0.0);
    for (at, now_on) in moves.iter().copied().chain([(over.1, true)]) {
        let at = at.clamp(from, over.1);
        if on {
            ran += at - from;
        }
        (from, on) = (at, now_on);
    }
    ran / (over.1 - over.0)
}

// Whether validation was turned between two spans, of which it ran `then` and `now`, each a share.
pub fn turned(then: f64, now: f64) -> bool {
    (then - now).abs() > TURNED
}

// `figure` in words, with its value.
pub fn said(figure: &str, value: f64) -> String {
    let what = MEASURED.iter().find(|(name, _)| *name == figure);
    what.map_or_else(
        || format!("{figure} {value}"),
        |(_, what)| format!("{value} {what}"),
    )
}

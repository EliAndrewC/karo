// The next value of a count of compiler places: up, down, or as it is, with the figures that say so.
//
// The word of a trial (`super::look`) is reckoned from the tasks landed, and four hours of them are seldom sure. What a further place would
// give is seen sooner in how long each builder waited for its first one. So a builder that waits sends the count up, where memory holds; tasks
// landed or a compiled task's minutes that got worse send it down, where nobody waits. A wait alone never sends it down.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at

use std::collections::BTreeMap;
use std::path::Path;

use karo_lane_facts::machine_load;
use karo_os::iso::parse;
use serde_json::{json, Value};

use super::conditions::{each_line, files, samples};
use super::look::Figures;
use super::sheet::Lines;
use crate::measure::how_sure::known::{Figure, Period};
use crate::measure::how_sure::sums::{median, num, Word};
use crate::measure::how_sure::Loss;

// The event logs, under the git common directory.
const EVENTS: &str = "karo-events";
// The steps by which a builder asks for a compile; the first is the wait for a first place.
const STEPS: [&str; 7] = [
    "slot-wait",
    "build",
    "test",
    "rust-test",
    "compile",
    "check",
    "lint",
];
// The minutes over which a builder counts as one that waited.
// PROCESS: GUESS
const WAITED_MIN: f64 = 1.0;
// The builders under which a side names nothing: of fewer, one is over one in four. GUESS.
// PROCESS: GUESS
const FEWEST: usize = 4;

// What the builders of one side waited, in minutes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waits {
    pub builders: usize,
    pub middle: f64,
    // Those that waited over [`WAITED_MIN`].
    pub over: usize,
}

impl Waits {
    fn of(each: &[f64]) -> Self {
        Self {
            builders: each.len(),
            middle: median(each).unwrap_or_default(),
            over: each.iter().filter(|m| **m > WAITED_MIN).count(),
        }
    }

    // The builders of a hundred that waited over a minute.
    fn share(&self) -> f64 {
        100.0 * num(self.over) / num(self.builders.max(1))
    }

    fn said(&self) -> String {
        format!(
            "of {} builders the middle one waited {:.1} minutes for a first place, and {} ({:.0} of a hundred) over a minute",
            self.builders,
            self.middle,
            self.over,
            self.share()
        )
    }
}

// The builder a line of the event logs is of, its tree and its task, with the line's step, start and end; none of a line that is no step
// of a Rust builder's, or that a measurement held a slot for.
fn step(line: &str) -> Option<((String, String), bool, Period)> {
    if !line.contains("\"Phase\"") || !STEPS.iter().any(|s| line.contains(&format!("\"{s}\""))) {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    let of = |k: &str| v[k].as_str().unwrap_or_default();
    let tree = of("clone").rsplit(['/', '-']).next().unwrap_or_default();
    let numbered = tree
        .strip_prefix('b')
        .is_some_and(|n| n.parse::<u32>().is_ok());
    if !numbered || !STEPS.contains(&of("step")) || v["scratch"] == true {
        return None;
    }
    let who = if of("task").is_empty() {
        of("sid")
    } else {
        of("task")
    };
    let span = (parse(of("t0"))?, parse(of("t1"))?);
    let waited = of("step") == STEPS[0];
    Some(((tree.to_owned(), who.to_owned()), waited, span))
}

// What the builders of each side waited, a wait counted where it began, by the event logs under `common`.
pub fn waits(common: &Path, sides: [&[Period]; 2]) -> [Waits; 2] {
    let first = sides.iter().flat_map(|s| s.iter()).map(|p| p.0);
    let first = first.fold(f64::INFINITY, f64::min);
    let mut each: [BTreeMap<(String, String), f64>; 2] = Default::default();
    for file in files(&common.join(EVENTS), "", first) {
        each_line(&file, |line| {
            let Some((who, waited, (from, to))) = step(line) else {
                return;
            };
            for (side, held) in sides.iter().zip(&mut each) {
                if side.iter().any(|p| (p.0..p.1).contains(&from)) {
                    let minutes = if waited { (to - from) / 60.0 } else { 0.0 };
                    *held.entry(who.clone()).or_default() += minutes;
                }
            }
        });
    }
    each.map(|held| Waits::of(&held.into_values().collect::<Vec<_>>()))
}

// How memory stood: the share of the time that all work waited for it, and the kills.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    pub stall: f64,
    pub kills: u64,
}

// How memory stood over `side`; none where no sample was taken.
pub fn memory(common: &Path, side: &[Period]) -> Option<Memory> {
    let stall = machine_load::over(common, side)?.memory;
    let mut kills = 0;
    for period in side {
        let mut seen: Vec<(f64, u64)> = Vec::new();
        samples(common, *period, |at, line| {
            let count = line.split_once("\"oom_kill\":").map(|(_, rest)| rest);
            let count = count.and_then(|r| r.split([',', '}']).next()?.trim().parse().ok());
            seen.extend(count.map(|n| (at, n)));
        });
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        // a container made anew counts from nothing
        let more = seen.windows(2).map(|w| w[1].1.saturating_sub(w[0].1));
        kills += more.sum::<u64>();
    }
    Some(Memory { stall, kills })
}

// The figures that got worse by what matters, sure or possible.
fn worse(figures: &Figures) -> Vec<String> {
    let of = |figure: Figure, what: &str| {
        let (_, c) = figures.iter().find(|(f, _)| *f == figure)?;
        let c = c.as_ref().ok()?;
        let sure = c.word == Word::Worse;
        let may = if sure { "" } else { "possibly " };
        (sure || c.loss != Loss::No)
            .then(|| format!("{may}{what}, {:.1} to {:.1}", c.before, c.after))
    };
    let all = [
        of(Figure::All, "fewer tasks landed an hour"),
        of(Figure::Compiled, "fewer compiled tasks an hour"),
        of(Figure::Minutes, "longer minutes a compiled task"),
    ];
    all.into_iter().flatten().collect()
}

// The next value of a count at `now`, moved there from `from`: the word, the value, and why, all in one line of the look.
pub fn value(
    lines: &Lines,
    (from, now): (f64, f64),
    [before, after]: [Waits; 2],
    memory: Option<Memory>,
    figures: &Figures,
) -> Value {
    let said = |word: &str, to: f64, why: &str| {
        let move_to = match word {
            "STAYS" => "at",
            "CANNOT SAY" => "from",
            _ => "to",
        };
        let waits = json!({"before": before.said(), "after": after.said()});
        let line = format!(
            "NEXT VALUE: {word} {move_to} {to}, for {why}. Now {}; before, {}.",
            after.said(),
            before.said()
        );
        json!({"word": word, "to": to, "why": why, "waits": waits, "said": line})
    };
    if after.builders < FEWEST {
        let why = format!("under {FEWEST} builders asked for a compile, too few to go by");
        return said("CANNOT SAY", now, &why);
    }
    let waiting = after.middle > lines.middle || after.share() >= lines.share;
    let worse = worse(figures).join("; ");
    if waiting {
        let tight = match memory {
            None => "how memory stood is not on record".to_owned(),
            Some(m) if m.kills > 0 => format!("memory does not hold, with {} kills", m.kills),
            Some(m) if m.stall >= lines.memory => {
                format!(
                    "memory does not hold: all work waited for it {:.1}% of the time",
                    m.stall
                )
            }
            Some(_) => {
                let beside = if worse.is_empty() {
                    String::new()
                } else {
                    format!(", though {worse}")
                };
                let why = format!("builders wait for a place and memory holds{beside}");
                return said("UP", now + lines.step, &why);
            }
        };
        return said(
            "STAYS",
            now,
            &format!("builders wait for a place, but {tight}"),
        );
    }
    if worse.is_empty() {
        return said("STAYS", now, "few builders wait and nothing got worse");
    }
    let to = if from < now {
        from
    } else {
        (now - lines.step).max(1.0)
    };
    said(
        "DOWN",
        to,
        &format!("few builders wait, and it cost {worse}"),
    )
}

// The number of a set's value; none of one that is a word.
pub fn number(value: &Value) -> Option<f64> {
    value.as_str()?.parse().ok()
}

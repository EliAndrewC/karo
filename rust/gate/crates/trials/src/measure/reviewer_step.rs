// `make reviewer-step FILE=`: whether a step put into a reviewer's prompt, or one that stands there, is TAKEN, OUT or CANNOT TELL, by
// numbers written down before its trial's runs.
//
// The file is JSON in three parts. `lines` is what settles it, and the first call, before any run, seals them: it stands them beside the
// time under `sealed`. The second call reads the marks of the runs in `runs`, and judges only by lines that are still the sealed ones.
// `with` is the page that has the step, `without` the page that lacks it, whichever of the two stands today.
// PROCESS: REVIEWER_CALIBRATION.step_judged_by_numbers

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_os::iso::utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::how_sure::sums::{num, range, word, Block, Middle, Word};
use super::reply;
use crate::Reply;

#[cfg(test)]
mod tests;

const USAGE: &str = "usage: make reviewer-step FILE=<numbers.json>: once before the runs, with \"lines\" alone, and once after them, with \"runs\" too. Both parts: docs/process/REVIEWER_CALIBRATION/CLAUDE.md, step_judged_by_numbers\n";

// How many faults of another kind, looked up and seen to do harm, are more than an anecdote: as `BUILDER_STEP_WEIGHED.worth_weighed` has it.
// PROCESS: REVIEWER_CALIBRATION.step_judged_by_numbers
const FEW: f64 = 2.0;
// Under this many runs on sound plans a share sent back is not read: as `REVIEWER_CALIBRATION.min_runs` has it.
// PROCESS: REVIEWER_CALIBRATION.step_judged_by_numbers
const SOUND_RUNS: usize = 20;
// The points of a week from which the GM is told the price of a step that is taken (`WORK_PRICED_BEFORE_START`).
// PROCESS: REVIEWER_CALIBRATION.step_judged_by_numbers
const TOLD_POINTS: f64 = 1.0;
// The faults a step must turn before the word can be BETTER: drawn again, fewer come out as none once in 40 times or more.
// PROCESS: NONE
const TURNED: f64 = 4.0;

// Faults counted in real work: `count` of them over `days`, each costing `min_each` minutes to mend, as the file `from` holds all three.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Faults {
    what: String,
    count: f64,
    days: f64,
    min_each: f64,
    from: String,
}

// What is settled before the runs: the step, the cases by name, the smallest gain in the share of known faults caught that would matter,
// the share of sound plans that may be sent back at most, and the faults the step is for.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lines {
    step: String,
    known: BTreeSet<String>,
    sound: BTreeSet<String>,
    gain: f64,
    sent_back_at_most: f64,
    faults: Faults,
}

// One case's runs on each page, 1 where the fault was caught, or the sound plan sent back, and 0 where not.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Marks {
    with: Vec<u8>,
    without: Vec<u8>,
}

// What the runs gave: the marks, what the step adds to the minutes a builder waits on a review, how many reviews a week there are, the
// points of the week it adds, and the faults of another kind that did harm.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Runs {
    known: BTreeMap<String, Marks>,
    sound: BTreeMap<String, Marks>,
    wait_min: f64,
    reviews_week: f64,
    points_week: f64,
    harmful: Option<Faults>,
}

fn share(marks: &[u8]) -> f64 {
    marks.iter().map(|m| f64::from(*m)).sum::<f64>() / num(marks.len())
}

// The gain over the cases, and the word of `make how-sure`'s own sum on it. Both pages judged the same cases, so each case is its own
// comparison: what it gained with the step, against nothing gained.
fn gained(each: &[f64], matters: f64) -> (f64, Word) {
    let side = |values: Vec<f64>| -> Vec<Block> {
        let block = |v| Block {
            hours: 0.0,
            values: vec![v],
        };
        values.into_iter().map(block).collect()
    };
    let none = side(vec![0.0; each.len()]);
    range(&none, &side(each.to_vec()), Middle::Mean).map_or((0.0, Word::CannotTell), |r| {
        // an exact gain of what matters is no smaller than it
        (r.diff, word(r, matters - 1e-9, each.len(), false))
    })
}

// Whether `n` cases can show that the step catches `gain` more of them: the fewest of them it must then turn, each in every run.
fn can_show(n: usize, gain: f64) -> bool {
    let turned = (0..=n).find(|k| num(*k) >= gain * num(n) - 1e-9);
    let each: Vec<f64> = (0..n)
        .map(|i| f64::from(u8::from(i < turned.unwrap_or(n))))
        .collect();
    gained(&each, gain).1 == Word::Better
}

fn faults_hold(f: &Faults, root: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(root.join(&f.from))
        .unwrap_or_default()
        .replace(',', "");
    let stands = |n: f64| {
        text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .any(|w| w.trim_matches('.').parse() == Ok(n))
    };
    if f.days > 0.0
        && f.count >= 0.0
        && f.min_each >= 0.0
        && [f.count, f.days, f.min_each].into_iter().all(stands)
    {
        return Ok(());
    }
    Err(format!("{:?}: {} faults of {} minutes each over {} days: no number is under 0, the days are more, and {} must hold all three", f.what, f.count, f.min_each, f.days, f.from))
}

// The minutes a week that `f` costs.
fn minutes_week(f: &Faults) -> f64 {
    f.count / f.days * 7.0 * f.min_each
}

fn lines_hold(l: &Lines, root: &Path) -> Result<(), String> {
    faults_hold(&l.faults, root)?;
    let shares = l.gain > 0.0 && l.gain <= 1.0 && (0.0..1.0).contains(&l.sent_back_at_most);
    if !shares {
        return Err(
            "\"gain\" is a share over 0 and up to 1, \"sent_back_at_most\" one from 0 and under 1"
                .to_owned(),
        );
    }
    let n = l.known.len();
    if can_show(n, l.gain) {
        return Ok(());
    }
    let enough = (TURNED / l.gain).ceil();
    Err(format!("{n} known faults cannot show a gain of {}: name {enough}, or a larger gain that would still matter", l.gain))
}

fn marks_hold(
    named: &BTreeSet<String>,
    marks: &BTreeMap<String, Marks>,
    kind: &str,
) -> Result<(), String> {
    let whole = |m: &Vec<u8>| !m.is_empty() && m.iter().all(|x| *x <= 1);
    let bad = marks
        .iter()
        .find(|(_, m)| !whole(&m.with) || !whole(&m.without));
    if let Some((case, _)) = bad {
        return Err(format!(
            "{kind} {case}: a mark of 0 or 1 for each run, on both pages"
        ));
    }
    if named.iter().eq(marks.keys()) {
        return Ok(());
    }
    Err(format!("the cases under \"{kind}\" are not those the lines name: a case left out or added after the runs moves the word"))
}

// The word, and why, a line for each number.
fn judged(l: &Lines, r: &Runs, sealed: &str) -> String {
    let each: Vec<f64> = r
        .known
        .values()
        .map(|m| share(&m.with) - share(&m.without))
        .collect();
    let (gain, sure) = gained(&each, l.gain);
    let few = r.harmful.as_ref().filter(|f| f.count >= FEW);
    let saved = minutes_week(&l.faults) * gain.max(0.0) + few.map_or(0.0, minutes_week);
    let waited = r.wait_min * r.reviews_week;
    let all = |side: fn(&Marks) -> &Vec<u8>| -> Vec<u8> {
        r.sound
            .values()
            .flat_map(|m| side(m).iter().copied())
            .collect()
    };
    let (with, without) = (all(|m| &m.with), all(|m| &m.without));
    let read = with.len().min(without.len());
    // the share of no runs at all is no number, and is over no line
    let risen = share(&with) > l.sent_back_at_most && share(&with) > share(&without);
    let out = sure != Word::Better || saved <= waited || (read >= SOUND_RUNS && risen);
    let verdict = match (out, read < SOUND_RUNS) {
        (true, _) => "OUT",
        (false, true) => "CANNOT TELL",
        (false, false) => "TAKEN",
    };
    let mut text = format!("{verdict}: {}\n\n- Lines sealed {sealed}.\n", l.step);
    let _ = writeln!(text, "- Known faults: {:+.0}% caught over {} cases; a gain of {:.0}% matters: {}. Anything but BETTER is OUT.", gain * 100.0, each.len(), l.gain * 100.0, sure.said());
    if sure == Word::CannotTell && gain > 0.0 {
        text += "  A gain may be there all the same: a new trial on more cases could show it.\n";
    }
    let _ = writeln!(
        text,
        "- Faults of another kind seen to do harm: {}{}.",
        r.harmful.as_ref().map_or(0.0, |f| f.count),
        if few.is_some() {
            ", counted in the sum below"
        } else {
            ", under 2 and not counted"
        }
    );
    let _ = writeln!(text, "- Minutes a week: {saved:.0} of mending saved, {waited:.0} waited by builders. No more saved than waited is OUT.");
    if read < SOUND_RUNS {
        let _ = writeln!(text, "- Sound plans: {read} runs a page, and {SOUND_RUNS} are needed to read a share: CANNOT TELL, unless it is OUT already.");
    } else {
        let _ = writeln!(text, "- Sound plans sent back: {:.0}% with the step, {:.0}% without it, {:.0}% at most. Risen past that is OUT.", share(&with) * 100.0, share(&without) * 100.0, l.sent_back_at_most * 100.0);
    }
    let _ = writeln!(
        text,
        "- Points of the week: {:.1}, told apart and weighed against no minutes.",
        r.points_week
    );
    text += match verdict {
        "TAKEN" if r.points_week >= TOLD_POINTS => {
            "\nThe page has the step. Tell the GM its price, a point of the week or more.\n"
        }
        "TAKEN" => "\nThe page has the step. Nothing is asked of the GM.\n",
        "OUT" => "\nThe page does not have the step. Nothing is asked of the GM.\n",
        _ => "\nThe page stays as it is. Nothing is asked of the GM.\n",
    };
    text
}

fn told(file: &Path, root: &Path, now: f64) -> Result<String, String> {
    let shown = file.display();
    let of_file = |e: std::io::Error| format!("{shown}: {e}");
    let text = std::fs::read_to_string(file).map_err(of_file)?;
    let mut whole: Value = serde_json::from_str(&text).map_err(|e| format!("{shown}: {e}"))?;
    let sealed = whole["sealed"]["at"].as_str().unwrap_or("").to_owned();
    let moved = whole["sealed"]["lines"] != whole["lines"];
    let lines: Lines =
        serde_json::from_value(whole["lines"].clone()).map_err(|e| format!("\"lines\": {e}"))?;
    if whole["runs"].is_null() {
        lines_hold(&lines, root)?;
        if !sealed.is_empty() {
            return if moved {
                Err(format!(
                    "these lines are not those sealed {sealed}: a new trial has a file of its own"
                ))
            } else {
                Ok(format!("SEALED {sealed} already, and not moved since.\n"))
            };
        }
        let at = utc(std::time::Duration::from_secs_f64(now).as_secs());
        whole["sealed"] = serde_json::json!({"at": at, "lines": whole["lines"]});
        std::fs::write(file, format!("{whole:#}\n")).map_err(of_file)?;
        return Ok(format!("SEALED {at}: {} known faults can show a gain of {:.0}%. Start the runs, then write their marks under \"runs\" and ask again.\n", lines.known.len(), lines.gain * 100.0));
    }
    if moved {
        return Err("the lines are not those sealed before the runs: put back the sealed ones, or begin a new trial in a file of its own".to_owned());
    }
    let runs: Runs =
        serde_json::from_value(whole["runs"].clone()).map_err(|e| format!("\"runs\": {e}"))?;
    marks_hold(&lines.known, &runs.known, "known")?;
    marks_hold(&lines.sound, &runs.sound, "sound")?;
    if let Some(f) = &runs.harmful {
        faults_hold(f, root)?;
    }
    Ok(judged(&lines, &runs, &sealed))
}

// `karo-gate measure reviewer-step <file>`: 0 whatever the word, 1 where the file cannot be judged, 2 with no file.
#[must_use]
pub fn cli(args: &[String], root: &Path, now: f64) -> Reply {
    let Some(file) = args.first().filter(|f| !f.is_empty()) else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    match told(&root.join(file), root, now) {
        Ok(text) => reply(text, String::new(), 0),
        Err(why) => reply(String::new(), format!("reviewer-step: {why}\n"), 1),
    }
}

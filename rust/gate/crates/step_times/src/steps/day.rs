// A LINE A STEP A DAY, `karo-lane/step-times.jsonl`: how often it ran, its usual, high and longest time, and its slowest runs. Only a day that has
// ended has lines, so that none is written over and no flag rests on a morning.
//
// A run's time is first divided by how many times as long the machine's load made it ([`Load::slowed`], over the minutes it ran in). One
// past the trusted slowdown, or with no sample, is counted and not judged: the quiet minutes of a busy day still tell what a step takes.
//
// The processor's speed is taken out of a step that mostly computes alone ([`Kind`], by what its runs of the day logged), and there as far as such a
// step goes by it, which is not the whole: a line says too how many of its runs, and of its slow ones, ran under a low power cap ([`capped`]).
//
// A slow run is one many times the usual that is also past what its step was estimated to take for the amount it was of: where most runs have nothing
// to do, ten times the usual one is far less than the real work needs. That grows less than the amount does, which is worked on side by side
// ([`Settings::grows`]). The estimate is the one that stood when the day was added.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged

use std::collections::BTreeMap;
use std::sync::Arc;

use karo_lane_facts::machine_load::{self, Kind, Load, LOW_W};
use karo_os::guard_times::{Counted, SLOT_S};
use serde::{Deserialize, Serialize};

use super::read::{stamp, Run};
use super::settings::{estimate_of, Estimate, Settings};

// PROCESS: NONE - the seconds of a day
pub const DAY_S: f64 = 86_400.0;
// The slow runs that a line names.
// PROCESS: NONE - how much a line holds
const NAMED: usize = 3;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    pub day: String,
    pub step: String,
    pub runs: usize,
    // the runs that ended well under a load that can be taken out: what `median` and `p90` are of
    pub judged: usize,
    // the seconds of all runs, as the clock had them
    pub total: f64,
    pub median: Option<f64>,
    pub p90: Option<f64>,
    // as the clock had it
    pub longest: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<f64>,
    // the usual slowdown its runs met
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load: Option<f64>,
    // the share of the runs that somebody sat through
    pub waited: f64,
    pub red: usize,
    // the median for one of each amount, by how the time grows with it
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub per: BTreeMap<String, f64>,
    // the runs many times the median and past the estimate, of those whose load can be taken out, and the seconds they took over the larger of the two
    pub slow: usize,
    pub slow_s: f64,
    // of the judged runs and of the slow ones, those at a low power cap; none in a line written before S3486
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_slow: Option<usize>,
    // what the step spent its time on that day; none in a line written before S3607
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub slowest: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub common: Vec<String>,
}

#[expect(clippy::cast_possible_truncation, reason = "days since 1970")]
#[must_use]
pub fn number(at: f64) -> i64 {
    (at / DAY_S).floor() as i64
}

#[expect(clippy::cast_precision_loss, reason = "days since 1970")]
#[must_use]
pub fn begins(day: i64) -> f64 {
    day as f64 * DAY_S
}

#[must_use]
pub fn name(day: i64) -> String {
    stamp(begins(day))[..10].to_owned()
}

#[must_use]
pub fn named(day: &str) -> Option<i64> {
    karo_os::iso::parse(&format!("{day}T00:00:00Z")).map(number)
}

#[must_use]
pub fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

// To a thousandth of a second.
#[must_use]
pub fn round(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

// To a hundredth of a thousandth, for the usual time of a guard: it takes some thousandths, and 50,000 times a day.
#[must_use]
pub fn fine(x: f64) -> f64 {
    (x * 1e5).round() / 1e5
}

// The value that `part` of `of` are at or under; of two in the middle the lower, so that one slow run of two is told as the slow one.
#[must_use]
pub fn at_part(of: &mut [f64], part: f64) -> Option<f64> {
    of.sort_by(f64::total_cmp);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a place in a list"
    )]
    let place = (count(of.len()) * part).ceil() as usize;
    of.get(place.saturating_sub(1)).copied()
}

// How many times as long the load made what a step of `kind` ran from `from` to `to`; none where no sample stands for its minutes.
fn slowdown((from, to): (f64, f64), load: &BTreeMap<i64, Load>, kind: Kind) -> Option<f64> {
    let minute = machine_load::minute;
    let met: Vec<f64> = load
        .range(minute(from)..=minute(to))
        .map(|(_, l)| l.slowed_for(kind))
        .collect();
    (!met.is_empty()).then(|| met.iter().sum::<f64>() / count(met.len()))
}

// What the step of `runs` spends its time on, by those that logged their processor seconds and have a sample.
fn kind(runs: &[&Run], load: &BTreeMap<i64, Load>) -> Kind {
    Kind::of(runs.iter().filter_map(|r| {
        // the wait alone, which is in every step's time
        let met = slowdown((r.from, r.to), load, Kind::Waits)?;
        Some((r.cpu?, r.worked.unwrap_or(r.secs) / met))
    }))
}

// Whether what ran over `span` ran under a power cap of [`LOW_W`] or less, at the mean.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
fn capped(span: (f64, f64), load: &BTreeMap<i64, Load>) -> bool {
    machine_load::cap_over(load, &[span]).is_some_and(|w| w <= LOW_W)
}

// The most seconds that a run of these amounts may take by the estimate of its step, one that counts no such amount being of one; 0 with no estimate.
fn expected(estimate: Option<&Estimate>, of: &[(Arc<str>, f64)], set: &Settings) -> f64 {
    estimate.map_or(0.0, |e| {
        let n = of
            .iter()
            .find(|(word, _)| e.amount.as_deref() == Some(&**word));
        set.sizes[e.size].1 * n.map_or(1.0, |(_, n)| *n)
    })
}

// The lines of `runs`, by day and step.
#[must_use]
pub fn rows(
    runs: &[Run],
    load: &BTreeMap<i64, Load>,
    estimates: &BTreeMap<String, Estimate>,
    set: &Settings,
) -> Vec<Row> {
    let mut by: BTreeMap<(i64, &str), Vec<&Run>> = BTreeMap::new();
    for r in runs {
        by.entry((number(r.to), &r.step)).or_default().push(r);
    }
    by.into_iter()
        .map(|((day, step), runs)| {
            let estimate = estimate_of(estimates, step);
            row((day, step), &runs, load, estimate, set)
        })
        .collect()
}

fn row(
    (day, step): (i64, &str),
    runs: &[&Run],
    load: &BTreeMap<i64, Load>,
    estimate: Option<&Estimate>,
    set: &Settings,
) -> Row {
    let kind = kind(runs, load);
    let met: Vec<Option<f64>> = runs
        .iter()
        .map(|r| slowdown((r.from, r.to), load, kind))
        .collect();
    // each run whose load can be taken out, and its time without it
    let clean = runs
        .iter()
        .zip(&met)
        .filter_map(|(r, met)| Some((*r, r.secs / met.filter(|m| *m <= set.trusted)?)));
    let clean: Vec<(&Run, f64)> = clean.collect();
    let well: Vec<&(&Run, f64)> = clean.iter().filter(|(r, _)| !r.red).collect();
    let mut secs: Vec<f64> = well.iter().map(|(_, s)| *s).collect();
    let median = at_part(&mut secs, 0.5);
    let mut slow: Vec<&(&Run, f64)> = clean
        .iter()
        .filter(|(r, s)| {
            median.is_some_and(|m| m > 0.0 && *s >= m * set.tail.times)
                && *s > expected(estimate, &r.of, set)
        })
        .collect();
    slow.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut per: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (r, s) in &well {
        for (word, n) in &r.of {
            per.entry(word.to_string()).or_default().push(s / n);
        }
    }
    let low = |r: &Run| capped((r.from, r.to), load);
    let cpu: Vec<f64> = runs.iter().filter_map(|r| r.cpu).collect();
    Row {
        day: name(day),
        step: step.to_owned(),
        runs: runs.len(),
        judged: well.len(),
        total: round(runs.iter().map(|r| r.secs).sum()),
        median: median.map(round),
        p90: at_part(&mut secs, 0.9).map(round),
        longest: round(runs.iter().map(|r| r.secs).fold(0.0, f64::max)),
        cpu: (!cpu.is_empty()).then(|| round(cpu.iter().sum())),
        load: at_part(&mut met.into_iter().flatten().collect::<Vec<_>>(), 0.5).map(round),
        waited: round(count(runs.iter().filter(|r| r.waited).count()) / count(runs.len())),
        red: runs.iter().filter(|r| r.red).count(),
        per: per
            .into_iter()
            .filter_map(|(w, mut s)| Some((w, round(at_part(&mut s, 0.5)?))))
            .collect(),
        slow: slow.len(),
        slow_s: round(
            slow.iter()
                .map(|(r, s)| s - expected(estimate, &r.of, set).max(median.unwrap_or_default()))
                .sum(),
        ),
        low: Some(well.iter().filter(|(r, _)| low(r)).count()),
        low_slow: Some(slow.iter().filter(|(r, _)| low(r)).count()),
        kind: Some(kind),
        slowest: slow
            .iter()
            .take(NAMED)
            .map(|(r, s)| format!("{s:.1} s to {}{}", stamp(r.to), found_by(r)))
            .collect(),
        common: common(&slow, runs, set),
    }
}

// The lines of what the guards counted, by day and step, each slot's load taken out of it. Each event is a step of its own: what a guard does before a
// call and after it are two things, and the usual time of both together would be now the one's and now the other's.
//
// Its slow runs are told where they lose the seconds of a slower step that day: of 25,000 runs a day three are soon ten times the usual one.
#[must_use]
pub fn counted_rows(
    counted: &[Counted],
    load: &BTreeMap<i64, Load>,
    estimates: &BTreeMap<String, Estimate>,
    set: &Settings,
) -> Vec<Row> {
    let low = |c: &Counted| capped((c.from, c.from + f64::from(SLOT_S) - 1.0), load);
    // by slot, the slowdown of a guard that computes and that of one that waits or does not say
    let mut slots: BTreeMap<i64, [Option<f64>; 2]> = BTreeMap::new();
    let mut by: BTreeMap<(i64, &str, &str), Vec<(&Counted, [Option<f64>; 2])>> = BTreeMap::new();
    for c in counted {
        let met = slots
            .entry(machine_load::minute(c.from))
            .or_insert_with(|| {
                let span = (c.from, c.from + f64::from(SLOT_S) - 1.0);
                [Kind::Computes, Kind::Waits].map(|kind| slowdown(span, load, kind))
            });
        by.entry((number(c.from), &c.guard, &c.event))
            .or_default()
            .push((c, *met));
    }
    let runs = |c: &Counted| usize::try_from(c.runs).unwrap_or(usize::MAX);
    let rows = by.into_iter().map(|((day, guard, event), of)| {
        let step = format!("hook:{guard}:{event}");
        let kind = Kind::of(of.iter().filter_map(|(c, [_, waits])| {
            let n = f64::from(c.runs);
            Some((c.cpu? * n, c.secs * n / (*waits)?))
        }));
        let met = |[computes, waits]: [Option<f64>; 2]| {
            if kind == Kind::Computes {
                computes
            } else {
                waits
            }
        };
        let of: Vec<(&Counted, Option<f64>)> =
            of.into_iter().map(|(c, both)| (c, met(both))).collect();
        let cpu = of
            .iter()
            .filter_map(|(c, _)| Some(c.cpu? * f64::from(c.runs)));
        let cpu = cpu.reduce(|a, b| a + b);
        let clean = of.iter().filter_map(|(c, met)| {
            let met = met.filter(|m| *m <= set.trusted)?;
            Some((*c, c.secs / met))
        });
        let mut clean: Vec<(&Counted, f64)> = clean.collect();
        clean.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut secs: Vec<(f64, usize)> = clean.iter().map(|(c, s)| (*s, runs(c))).collect();
        let all_low = clean.iter().filter(|(c, _)| low(c));
        let all_low = all_low.map(|(c, _)| runs(c)).sum();
        let median = at_part_of_runs(&mut secs, 0.5);
        let usual = median.unwrap_or_default();
        let due = expected(estimate_of(estimates, &step), &[], set);
        clean.retain(|(_, s)| *s >= usual * set.tail.times && *s > due);
        let over = clean
            .iter()
            .map(|(c, s)| (s - usual.max(due)) * f64::from(c.runs));
        let slow_s = round(over.sum());
        if slow_s < set.slower.loses {
            clean.clear();
        }
        let loads = of.iter().filter_map(|(c, met)| Some(((*met)?, runs(c))));
        Row {
            day: name(day),
            step,
            runs: of.iter().map(|(c, _)| runs(c)).sum(),
            judged: secs.iter().map(|(_, n)| n).sum(),
            total: round(of.iter().map(|(c, _)| c.secs * f64::from(c.runs)).sum()),
            median: median.map(fine),
            p90: at_part_of_runs(&mut secs, 0.9).map(fine),
            cpu: cpu.map(round),
            longest: fine(of.iter().map(|(c, _)| c.secs).fold(0.0, f64::max)),
            load: at_part_of_runs(&mut loads.collect::<Vec<_>>(), 0.5).map(round),
            waited: 1.0,
            slow: clean.iter().map(|(c, _)| runs(c)).sum(),
            slow_s: if clean.is_empty() { 0.0 } else { slow_s },
            low: Some(all_low),
            low_slow: Some(
                clean
                    .iter()
                    .filter(|(c, _)| low(c))
                    .map(|(c, _)| runs(c))
                    .sum(),
            ),
            kind: Some(kind),
            slowest: clean
                .iter()
                .take(NAMED)
                .map(|(c, s)| format!("{} of {s:.1} s from {}", c.runs, stamp(c.from)))
                .collect(),
            ..Row::default()
        }
    });
    rows.collect()
}

// As [`at_part`], each value standing for so many runs.
fn at_part_of_runs(of: &mut [(f64, usize)], part: f64) -> Option<f64> {
    of.sort_by(|a, b| a.0.total_cmp(&b.0));
    let place = count(of.iter().map(|(_, n)| n).sum()) * part;
    let mut had = 0;
    let at = of.iter().find(|(_, n)| {
        had += n;
        count(had) >= place
    });
    at.map(|(x, _)| *x)
}

// The run's id in its log, where it has one.
fn found_by(run: &Run) -> String {
    if run.id.is_empty() {
        String::new()
    } else {
        format!(" (run {})", run.id)
    }
}

// What the slow runs share and most others do not.
fn common(slow: &[&(&Run, f64)], all: &[&Run], set: &Settings) -> Vec<String> {
    let mut seen: BTreeMap<(&Arc<str>, &Arc<str>), usize> = BTreeMap::new();
    for (field, value) in slow.iter().flat_map(|(r, _)| &r.fields) {
        *seen.entry((field, value)).or_default() += 1;
    }
    let shared = seen
        .into_iter()
        .filter(|(_, n)| *n > 1 && count(*n) >= set.in_common.slow * count(slow.len()));
    let told = shared.filter_map(|((field, value), n)| {
        let of_all = all
            .iter()
            .filter(|r| r.fields.iter().any(|(f, v)| f == field && v == value))
            .count();
        let rare = count(of_all) <= set.in_common.all * count(all.len());
        rare.then(|| {
            format!(
                "{field} {value}: {n} of the {} slow, {of_all} of all {}",
                slow.len(),
                all.len()
            )
        })
    });
    told.collect()
}

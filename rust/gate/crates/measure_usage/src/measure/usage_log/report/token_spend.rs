// `make token-spend SINCE=<utc> [UNTIL=<utc>]`: the tokens this project spent an hour in a stretch of time, weighted by price, from the
// usage log's hour lines ([`super::super::sources`]), its last line `NUMBER <millions an hour> WORK <tasks finished>`.
//
// WHOEVER PAID: an hour line holds what the transcripts say was used, a login's and an API key's alike, so work moved from one account to
// another moves no figure here. `make week-usage` reads the percentage of a login's week, which a key's tokens never raise.
//
// WHOLE HOURS ALONE: a line is a clock hour's, so the hours, tokens and tasks counted are those of the hours wholly in the stretch and
// finished. UNKNOWN IS NEVER 0: with no such hour, one the log has no line for, or one whose work's tokens are
// not seen ([`super::seen`]), there is no `NUMBER` line and the exit is 1.
//
// BUILDERS ON A KEY: the starts that two records name, the lane's launches with an `account` and [`super::super::keyed::BY_HAND`], which a launcher made by
// hand wrote. What of an hour a key paid for is told by `make week-usage` ([`super::on_keys`]).
//
// A POINT OF THE WEEK, for whoever sets a bar: the weighted tokens of each day over the points the week rose in it. Hours in which a
// builder may have run on a key are left out, since their tokens raise no point.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_lane_facts::launched;
use serde_json::Value;

use super::super::super::events::ts;
use super::super::super::shared::iso_of;
use super::super::after::QUIET_S;
use super::super::keyed::{by_hand, KEYED_H};
use super::super::list_prices::BASE_DOLLARS;
use super::super::log;
use super::super::sources::{hour_of, HOUR, HOUR_UNKNOWN};
use super::super::{secs, utc_of};
use super::busy_spend::Changed;
use super::rate::{courses_of, finished, readings, stretch};
use super::seen::or_unknown;
use super::{by_source, head, line, millions, text, Row, Week, BASE, FILL, SOURCES};
use crate::Reply;

// How many days before the end of the stretch the tokens a point are read over.
// PROCESS: GUESS (a week and a half, so that one week's reset leaves the rest)
const DAYS: u32 = 10;
// Under how many telling days they are read from further back, a day at a time.
// PROCESS: GUESS (the middle of two days is neither)
const ENOUGH: usize = 3;
// How far back at the most.
// PROCESS: GUESS (a month back the models were others)
const FAR: u32 = 30;
// Under how many points a day tells no ratio.
// PROCESS: GUESS (a percentage is read in whole points, so one of ten is a tenth off)
const FEW: f64 = 10.0;
// A day, in seconds.
// PROCESS: NONE (a unit, no process decision)
const DAY: f64 = 24.0 * HOUR;
// What spends and is in no hour line, as it was looked for on 2026-12-28.
const LEFT_OUT: &str = "In no figure here: a short read of `claude -p` stopped at its time limit, or made before S2735 landed, since \
                        none was kept till then. Other projects' sessions are in no total either, and raise the week's percentage too.\n";

// A start on a key: its moment and its account.
type Start = (f64, String);

// The starts on a key that both records name.
pub(super) fn starts(common: &Path, home: &Path) -> Vec<Start> {
    let lane = std::fs::read_to_string(launched::path(common)).unwrap_or_default();
    let lane = lane.lines().filter_map(|l| serde_json::from_str(l).ok());
    let all = by_hand(home).into_iter().chain(lane);
    let start = |row: Value| {
        let account = row["account"].as_str()?.to_owned();
        Some((ts(row["utc"].as_str()?).ok()?, account))
    };
    all.filter_map(start).collect()
}

// The weight of every source in the hour's line `row`, added to `all`.
pub(super) fn weight(all: &mut Week, row: &Row) -> f64 {
    all.apart(row);
    let each = SOURCES.map(|name| all.source(row, name));
    each.iter().sum()
}

// The hour lines by the hour's start, a rewritten hour's last; none for an hour whose last says that its transcripts were not found.
// PROCESS: TASK_USAGE_LOGGED.unread_is_unknown
pub(super) fn lines(rows: &[Row]) -> BTreeMap<&str, &Row> {
    let held = rows.iter().filter(|r| r.contains_key("hour"));
    let mut held: BTreeMap<&str, &Row> = held.map(|r| (text(r, "hour"), r)).collect();
    held.retain(|_, r| !r.contains_key(HOUR_UNKNOWN));
    held
}

// The starts on a key in the hours `lo` to `hi`, by account.
fn on_key(out: &mut String, starts: &[Start], (lo, hi): (f64, f64)) {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, account) in starts.iter().filter(|s| s.0 >= lo && s.0 < hi) {
        *by.entry(account).or_default() += 1;
    }
    if by.is_empty() {
        out.push_str("No builder's start on an API key is recorded in these hours.\n");
        return;
    }
    let by: Vec<String> = by.iter().map(|(a, n)| format!("{n} on {a}'s")).collect();
    let _ = writeln!(
        out,
        "Builders started on an API key in these hours: {}. The figures above hold their tokens, and `make week-usage` says what they come to.",
        by.join(", ")
    );
}

// The tokens a point of the week went with, on each of the last [`DAYS`] whole days before `hi`, and further back where under [`ENOUGH`] of
// them tell; and how many days were looked at.
fn each_day(rows: &[Row], starts: &[Start], hi: f64) -> (Vec<(f64, String)>, u32) {
    let (held, read) = (lines(rows), readings(rows));
    let end = (hi / DAY).floor() * DAY;
    let (mut each, mut looked) = (Vec::new(), 0);
    for back in 1..=FAR {
        if back > DAYS && each.len() >= ENOUGH {
            break;
        }
        looked = back;
        let from = end - f64::from(back) * DAY;
        let weeks = courses_of(&read, (from, from + DAY));
        let (mut tokens, mut points) = (0.0, 0.0);
        for n in 0..24_u32 {
            let hour = from + f64::from(n) * HOUR;
            let keyed = |s: &Start| s.0 < hour + HOUR && s.0 > hour - KEYED_H * HOUR;
            let row = held.get(utc_of(hour).as_str());
            let Some(row) = row.filter(|_| !starts.iter().any(keyed)) else {
                continue;
            };
            tokens += weight(&mut Week::default(), row);
            let rises = weeks.iter().flat_map(|w| &w.rises);
            let rises = rises.filter(|r| r.at > hour && r.at <= hour + HOUR);
            points += rises.map(|r| r.points).sum::<f64>();
        }
        if points >= FEW {
            each.push((tokens / points, utc_of(from)[..10].to_owned()));
        }
    }
    each.sort_by(|a, b| a.0.total_cmp(&b.0));
    (each, looked)
}

// The day in the middle of `each`, in its order; of an even number the two in the middle halved, of none nothing.
fn middle(each: &[(f64, String)]) -> Option<f64> {
    let n = each.len().checked_sub(1)?;
    Some(f64::midpoint(each[n / 2].0, each[n.div_ceil(2)].0))
}

// The weighted tokens a point of the week went with before `hi`, for a report that tells a task's points; none where no day tells.
pub(super) fn of_a_point(common: &Path, home: &Path, rows: &[Row], hi: f64) -> Option<f64> {
    middle(&each_day(rows, &starts(common, home), hi).0)
}

// The dollars of list price a point of the week went with before `now` (epoch seconds), by the log under `common`; none where no day tells.
#[must_use]
pub fn dollars_of_a_point(common: &Path, home: &Path, now: f64) -> Option<f64> {
    let tokens = of_a_point(common, home, &log(common), now)?;
    Some(tokens * BASE_DOLLARS[0] / 1e6)
}

// That, and the days it was read from in words, for `make week-usage`.
#[derive(Clone)]
pub(super) struct Point {
    pub(super) tokens: f64,
    pub(super) told: String,
}

pub(super) fn point(rows: &[Row], starts: &[Start], hi: f64) -> Option<Point> {
    let (each, looked) = each_day(rows, starts, hi);
    let (tokens, least, most) = (middle(&each)?, each.first()?, each.last()?);
    let told = format!(
        "{} million weighted tokens in the middle of {} days, from {} ({}) to {} ({}): days of the last {looked} with {FEW} points or more, \
         hours with builders on a key left out",
        millions(tokens),
        each.len(),
        millions(least.0),
        least.1,
        millions(most.0),
        most.1
    );
    Some(Point { tokens, told })
}

// What is said where no day tells it.
pub(super) fn no_day() -> String {
    format!("No day of the {FAR} before tells how many tokens a point of the week goes with")
}

// That, told.
fn a_point(out: &mut String, rows: &[Row], starts: &[Start], hi: f64) {
    let _ = match point(rows, starts, hi) {
        Some(p) => writeln!(
            out,
            "A point of the week went with {}. Other projects raise points too, and their tokens are not here.",
            p.told
        ),
        None => writeln!(out, "{}.", no_day()),
    };
}

// Why no number is given of a stretch with no whole hour.
pub(super) const NO_HOUR: &str =
    "no whole finished hour lies in the stretch: the log's lines are whole clock hours'";

// The whole finished hours of the stretch at `now`, from the first's start to the last's end; none lies in it where the two are not in
// that order. An hour is in the log only once it is over and quiet.
pub(super) fn whole((since, until): (f64, f64), now: f64) -> (f64, f64) {
    let lo = (since / HOUR).ceil() * HOUR;
    (lo, hour_of(until.min(now - QUIET_S)))
}

// Why no number is given where the log has no line for the hours `missing`.
pub(super) fn unlogged(missing: &[String]) -> String {
    let missing = missing.join(", ");
    format!("the usage log has no line for {missing}, or one whose transcripts were not found, so what was spent is unknown ({FILL})")
}

// The report of the log's `rows` over the stretch at `now`, and why it gives no number where it gives none.
fn render(
    rows: &[Row],
    starts: &[Start],
    (since, until): (f64, f64),
    now: f64,
) -> (String, Option<String>) {
    let (lo, hi) = whole((since, until), now);
    let mut out = format!(
        "# The tokens spent, {} to {}\n\nIn millions weighted by price, a fresh token of {BASE} the unit, whichever account or API key \
         paid.\n\n",
        iso_of(since),
        iso_of(until)
    );
    if lo >= hi {
        return (out, Some(NO_HOUR.to_owned()));
    }
    let _ = writeln!(
        out,
        "Counted: the whole finished hours {} to {}. What of the stretch lies outside them is in no figure.\n",
        iso_of(lo),
        iso_of(hi)
    );
    let held = lines(rows);
    let tasks = finished(rows, (lo, hi));
    let mut all = Week::default();
    let mut total = 0.0;
    head(&mut out, &["hour", "tokens", "tasks finished"]);
    let mut hour = lo;
    while hour < hi {
        let at = utc_of(hour);
        let done = tasks.iter().filter(|t| **t > hour && **t <= hour + HOUR);
        let done = done.count().to_string();
        let cell = if let Some(row) = held.get(at.as_str()) {
            let own = weight(&mut all, row);
            total += own;
            millions(own)
        } else {
            all.missing.push(at.clone());
            "-".to_owned()
        };
        line(&mut out, &[at, cell, done]);
        hour += HOUR;
    }
    by_source(&mut out, &all);
    on_key(&mut out, starts, (lo, hi));
    a_point(&mut out, rows, starts, hi);
    all.name_unpriced(&mut out);
    out.push_str(LEFT_OUT);
    if !all.missing.is_empty() {
        return (out, Some(unlogged(&all.missing)));
    }
    let rate = millions(total / ((hi - lo) / HOUR));
    let _ = writeln!(out, "NUMBER {rate} WORK {}", tasks.len());
    (out, None)
}

// `karo-gate measure token-spend [--root <tree>] --since <utc> [--until <utc>]`, the home directory `home`, `changed` finding the
// tasks' commits.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, changed: Changed) -> Reply {
    stretch("token-spend", args, now, &|at, rows, span| {
        let common = at.common;
        let told = render(rows, &starts(common, home), span, secs(now));
        or_unknown(told, (at, rows, changed), whole(span, secs(now)))
    })
}

#[cfg(test)]
mod tests;

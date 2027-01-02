// `make week-usage SINCE=<utc> [UNTIL=<utc>] [BUSIEST=<n>]`: how many points of the week's usage rose an hour in a stretch of time, from the usage log
// alone, its last line `NUMBER <points an hour> WORK <tasks finished>`.
//
// A READING counts at the moment it was read, not when its line was written, and of those after UNTIL none is used but the one that [`late`]
// takes, so a past stretch gives what it gave then. Each week is followed apart, known by when it resets and given to the account that logged it most ([`super::week::owned`]), and
// the rises are added: a change of account or a reset hides no rise and makes none.
//
// A LOWER READING than the one before is one of two things. Two sessions, one holding an old figure, log turn about, for hours: such a
// figure is left out. Or the week was set back before its end, and what rises from there is new use. It is an old figure where the next
// reading, or one within [`TURNS_S`], stands nearer the level before the fall than the low one.
//
// A RISE IS NOT ALWAYS ITS MOMENT'S ([`Rise`]). After an hour or more with no reading it is spread evenly from the reading before. And the figure
// itself stands still at times: from 2026-12-26T20:57Z to 12-27T01:57Z it was read as 86 at every hand-in, with 1,000 builders' turns an
// hour, and then as 98 at once. A point comes every quarter of an hour at the most, so two or more read at once are spread from when the figure last
// moved.
//
// WITH `BUSIEST=<n>` the number is the mean of the n clock hours of most points, so that idle hours cannot lower it, and WORK is the pace
// of `make busy-spend` ([`super::busy_spend::Worked`]), which cutting tasks up cannot raise. The hours hold the spread rises. One with no reading and
// no part of a rise is unknown, and under n known hours there is no number. Without `BUSIEST` a rise stands at the hour it was read in.
//
// UNKNOWN IS NEVER 0: with no reading in the stretch, or the last one [`OLD_S`] before its end, there is no `NUMBER` line and the exit is 1. Nor
// is there one over an hour whose work's tokens are not seen ([`super::seen`]): its points may be another account's, not read.
//
// AN ACCOUNT NOT READ at the end of the stretch is named, and the number is given: one that nobody is logged in to stands unread for days, so
// no stretch would have a number, and what is spent there unseen is caught by the tokens ([`super::as_before`]). What it is found to have risen at its next
// reading, after UNTIL too, is spread over the hours it was not read in, and the stretch's share counts ([`late`]): asked again then, a
// stretch once called cheap says what it cost (S3171). A week that ends before its account is read again is never known.
//
// BUILDERS ON AN API KEY raise no percentage: the points that their tokens would have been are added, told apart ([`super::on_keys`]), so that
// free credits flatter no number. With `BUSIEST` the hours are ranked by both, and one in which a key paid and no percentage was read counts by
// the key's alone, which can only raise the mean.
//
// A TASK FINISHED, here and in the other three, is one that was done: a withdrawn one is none ([`done_alone`]), and each task of a bundle is
// one, once.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::args::{parse_with, Spec};

use super::super::super::events::{fixed, ts};
use super::super::super::reply;
use super::super::super::shared::ended::{repair, tasks_of, Ends};
use super::super::super::shared::iso_of;
use super::super::sources::{hour_of, BUILDERS, HOUR};
use super::super::{log, secs, utc_of, UNKNOWN};
use super::busy_spend::{count, Changed, Commits, Key, Worked};
use super::on_keys::OnKeys;
use super::seen::or_unknown;
use super::token_spend::{lines, whole, NO_HOUR};
use super::{common_of, head, key_of, line, millions, read_at, text, Row, Week, SOURCES};
use crate::Reply;

// How long two sessions' figures may go between turns.
// PROCESS: GUESS (half an hour and an hour give every week of the log of 2026-12-19 to 12-28 the same rise)
const TURNS_S: f64 = 1800.0;
// How long before the end the last reading may stand, and before the start the one a rise is counted from without a word.
// PROCESS: GUESS (a working pool logs a line every few minutes)
const OLD_S: f64 = HOUR;
// How many points read at once are no moment's rise.
// PROCESS: NONE (one more than the one point a rise read in time brings)
const AT_ONCE: f64 = 2.0;
// From how much of a point on the week is said to rise in an hour.
// PROCESS: GUESS (the larger part of a point: a spread rise leaves crumbs in the hours beside it)
const STIRS: f64 = 0.5;
// Under how many hours the report warns of the whole points.
// PROCESS: GUESS (a point over 3 hours is a third of a point an hour, half of a week spread evenly)
const SHORT_H: f64 = 3.0;
// A week, in hours.
// PROCESS: NONE (the length of the weekly limit)
const WEEK_H: f64 = 168.0;

// A rise of the week.
pub(super) struct Rise {
    // From when it may have come (this file's header).
    since: f64,
    // When it was read.
    pub(super) at: f64,
    pub(super) points: f64,
}

impl Rise {
    // Its points between `lo` and `hi`, spread evenly over its time.
    fn within(&self, (lo, hi): (f64, f64)) -> f64 {
        let time = self.at - self.since;
        if time <= 0.0 {
            // two readings of one moment
            let here = self.at > lo && self.at <= hi;
            return if here { self.points } else { 0.0 };
        }
        let both = self.at.min(hi) - self.since.max(lo);
        self.points * both.max(0.0) / time
    }
}

// One account's week as the stretch left it.
pub(super) struct Course<'a> {
    account: &'a str,
    resets: &'a str,
    // The level at the start of the stretch, and when it was last read; no moment where nothing was read before the stretch.
    from: (f64, Option<f64>),
    // Whether the week was under way with nothing read of it before the stretch.
    unseen: bool,
    // The level at the end, and when it was last read.
    to: (f64, f64),
    // Each rise read in the stretch.
    pub(super) rises: Vec<Rise>,
}

impl Course<'_> {
    fn risen(&self) -> f64 {
        added(self.rises.iter())
    }
}

// The points of `rises`; a sum of none is -0, and would be printed so.
fn added<'a>(rises: impl Iterator<Item = &'a Rise>) -> f64 {
    rises.fold(0.0, |sum, r| sum + r.points)
}

// Whether the reading at `i`, under `level`, is another session's old figure (this file's header).
fn old_figure(read: &[(f64, f64)], i: usize, level: f64) -> bool {
    let (at, low) = read[i];
    let after = read[i + 1..].iter().enumerate();
    after
        .take_while(|(n, r)| *n == 0 || r.0 <= at + TURNS_S)
        .any(|(_, r)| 2.0 * r.1 >= level + low)
}

// The week that resets at `resets`, from its readings `read`, each its moment and percentage, in order and none past the end; none where
// the stretch from `lo` holds no reading of it.
#[expect(
    clippy::float_cmp,
    reason = "the same stored figure, compared as it was read"
)]
fn course<'a>(
    (account, resets): (&'a str, &'a str),
    read: &[(f64, f64)],
    lo: f64,
) -> Option<Course<'a>> {
    let inside = read.iter().position(|r| r.0 > lo)?;
    let begins = ts(resets).ok()? - WEEK_H * HOUR;
    let unseen = inside == 0 && begins < lo;
    // a week that began in the stretch began at 0
    let fresh = inside == 0 && !unseen;
    let mut level = if fresh { 0.0 } else { read[0].1 };
    let mut from = (level, None);
    let mut rises = Vec::new();
    // when the figure was last read, and when it last moved
    let mut last = if fresh { begins } else { read[0].0 };
    let mut moved = last;
    for (i, (at, percent)) in read.iter().copied().enumerate() {
        if i == inside {
            from.0 = level;
        }
        if i < inside {
            from.1 = Some(at);
        } else if percent > level {
            let points = percent - level;
            let stood = points >= AT_ONCE && at - last <= OLD_S;
            rises.push(Rise {
                since: if stood { moved } else { last },
                at,
                points,
            });
        }
        if percent >= level || !old_figure(read, i, level) {
            if percent != level {
                moved = at;
            }
            (level, last) = (percent, at);
        }
    }
    Some(Course {
        account,
        resets,
        from,
        unseen,
        to: (level, read[read.len() - 1].0),
        rises,
    })
}

// Every week read in the stretch `lo` to `hi`, the one read last at the end.
pub(super) fn courses(rows: &[Row], span: (f64, f64)) -> Vec<Course<'_>> {
    courses_of(&readings(rows), span)
}

// Each week's readings, by its account and when it resets: each its moment and percentage, in order.
pub(super) type Readings<'a> = BTreeMap<(&'a str, &'a str), Vec<(f64, f64)>>;

pub(super) fn readings(rows: &[Row]) -> Readings<'_> {
    let mut weeks = Readings::new();
    for (r, at) in read_at(rows) {
        let week = weeks.entry((r.account, r.resets)).or_default();
        week.push((at, r.percent));
    }
    for read in weeks.values_mut() {
        // stable: of two readings at one moment the later written stands last
        read.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    weeks
}

// [`courses`] of the weeks `weeks`, for whoever asks of many stretches.
pub(super) fn courses_of<'a>(weeks: &Readings<'a>, (lo, hi): (f64, f64)) -> Vec<Course<'a>> {
    let mut out: Vec<Course> = Vec::new();
    for (week, read) in weeks {
        let till = read.partition_point(|r| r.0 <= hi);
        out.extend(course(*week, &read[..till], lo));
    }
    out.sort_by(|a, b| a.to.1.total_cmp(&b.to.1));
    out
}

// A rise found at the first reading after a stretch at whose end its account was not read.
struct Late<'a> {
    account: &'a str,
    rise: Rise,
    // Its points in the stretch.
    here: f64,
}

// Each account's, spread from its last reading, or from its week's beginning at 0 where nothing was read of it. An account read in the hour
// before the end is one in use, whose next rise is the next stretch's.
fn late<'a>(weeks: &Readings<'a>, (lo, hi): (f64, f64)) -> Vec<Late<'a>> {
    let mut out = Vec::new();
    for ((account, resets), read) in weeks {
        let till = read.partition_point(|r| r.0 <= hi);
        let begins = ts(resets).map(|t| t - WEEK_H * HOUR);
        let (Some((at, percent)), Ok(begins)) = (read.get(till).copied(), begins) else {
            continue;
        };
        let (since, level) = read[..till].last().copied().unwrap_or((begins, 0.0));
        let points = percent - level;
        let rise = Rise { since, at, points };
        let here = rise.within((lo, hi));
        if since < hi - OLD_S && here > 0.0 {
            out.push(Late {
                account,
                rise,
                here,
            });
        }
    }
    out
}

// The points of `late` in the stretch.
fn laid(late: &[Late]) -> f64 {
    late.iter().fold(0.0, |sum, l| sum + l.here)
}

// When each task of the stretch was finished.
pub(super) fn finished(rows: &[Row], span: (f64, f64)) -> Vec<f64> {
    let each = named(rows, span).into_iter();
    each.flat_map(|(at, _, tasks)| vec![at; tasks]).collect()
}

// Each hand-in of the stretch: when it was, its feature and its ids joined by commas, and how many tasks it finished. A task is finished by
// the first line in the whole log that names it, since a line is written again as its figures come and a task counts in one stretch alone; a
// line that finished none is left out. A repair counts as one.
pub(super) fn named(rows: &[Row], (lo, hi): (f64, f64)) -> Vec<(f64, (String, String), usize)> {
    let own = rows.iter().filter(|r| !r.contains_key("after"));
    let lines = own.filter_map(|r| Some((ts(text(r, "utc")).ok()?, key_of(r)?)));
    let mut lines: Vec<_> = lines.collect();
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (at, (feature, tasks)) in lines {
        let each = if repair(&feature, &tasks) {
            vec![(feature.clone(), tasks.clone())]
        } else {
            tasks_of(&feature, &tasks)
        };
        let new = each.into_iter().filter(|t| seen.insert(t.clone())).count();
        if new > 0 && at > lo && at <= hi {
            out.push((at, (feature, tasks), new));
        }
    }
    out
}

// The log's `rows` with no task on the line of a withdrawn one, which keeps its reading of the week.
fn done_alone(common: &Path, mut rows: Vec<Row>) -> Vec<Row> {
    let ends = Ends::read(common);
    for row in &mut rows {
        let (at, key) = (ts(text(row, "utc")), key_of(row));
        if let (Ok(at), Some((feature, tasks))) = (at, key) {
            if ends.withdrawn((&feature, &tasks), at) {
                row.remove("tasks");
            }
        }
    }
    rows
}

// The weighted tokens of the hour's line `row`: the builders', and all others'; added to `all`.
fn tokens(all: &mut Week, row: &Row) -> [String; 2] {
    let (mut builders, mut others) = (0.0, 0.0);
    for name in SOURCES {
        let of = if name == BUILDERS {
            &mut builders
        } else {
            &mut others
        };
        *of += all.source(row, name);
    }
    [builders, others].map(millions)
}

// Whether the hour that began at `hour` saw work by the log's `rows`: a task finished, or the week's figure risen.
pub(in super::super) fn stirred(rows: &[Row], hour: f64) -> bool {
    let span = (hour, hour + HOUR);
    let risen = || {
        let weeks = courses(rows, span);
        let rises = weeks.iter().flat_map(|w| &w.rises);
        rises.map(|r| r.within(span)).sum::<f64>() >= STIRS
    };
    !finished(rows, span).is_empty() || risen()
}

// A line for each clock hour the stretch touches.
fn hours(
    out: &mut String,
    (rows, keys): (&[Row], &OnKeys),
    (lo, hi): (f64, f64),
    weeks: &[Course],
    tasks: &[f64],
) {
    out.push_str(
        "Points, points' worth and tasks are the stretch's alone, tokens the whole clock hour's, in millions weighted by price; `-` where the log has \
         no line for the hour. A rise stands at the hour it was read in.\n\n",
    );
    let columns = "hour,points risen,points' worth on an API key,tasks finished,builders' tokens,all others' tokens";
    head(out, &columns.split(',').collect::<Vec<_>>());
    let held = lines(rows);
    let mut all = Week::default();
    let mut hour = hour_of(lo);
    while hour < hi {
        // a moment on the hour closes the hour before it, as the stretch's own end does
        let within = |at: f64| at > hour && at <= hour + HOUR;
        let rises = weeks.iter().flat_map(|w| &w.rises);
        let points = fixed(added(rises.filter(|r| within(r.at))), 0);
        let done = tasks.iter().filter(|at| within(**at)).count();
        let at = utc_of(hour);
        let row = held.get(at.as_str());
        let none = || ["-", "-"].map(str::to_owned);
        let [builders, others] = row.map_or_else(none, |r| tokens(&mut all, r));
        let key = fixed(keys.in_hour(hour), 2);
        line(out, &[at, points, key, done.to_string(), builders, others]);
        hour += HOUR;
    }
    all.name_unpriced(out);
    out.push('\n');
}

// What each week did, and what is not known of it; then what was found `late`, and each account with no reading in the stretch.
fn told(out: &mut String, rows: &[Row], (weeks, late): (&[Course], &[Late]), (lo, hi): (f64, f64)) {
    for w in weeks {
        let (from, to, risen) = (w.from.0, w.to.0, w.risen());
        let _ = writeln!(
            out,
            "{}: {from}% to {to}% of the week that resets {}, {risen} points risen. Last read at {}.",
            w.account,
            w.resets,
            iso_of(w.to.1)
        );
        if w.unseen {
            out.push_str("  Nothing was read of it before the stretch: its rise is counted from its first reading.\n");
        }
        let old = w.from.1.filter(|at| *at < lo - OLD_S && risen > 0.0);
        if let Some(at) = old.map(iso_of) {
            let _ = writeln!(
                out,
                "  Last read before the stretch at {at}: some of its rise may be from before the stretch."
            );
        }
        if to < from + risen {
            out.push_str(
                "  It was set back in the stretch: what rose from there is counted too.\n",
            );
        }
    }
    // each other account the log has met by then, at its last reading
    let mut others: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    for (r, at) in read_at(rows).into_iter().filter(|(_, at)| *at <= hi) {
        let one = others.entry(r.account).or_insert((at, r.percent));
        if at >= one.0 {
            *one = (at, r.percent);
        }
    }
    others.retain(|account, _| weeks.iter().all(|w| w.account != *account));
    for l in late {
        others.remove(l.account);
        let _ = writeln!(
            out,
            "{}: not read at the end of the stretch, and {} points higher at its next reading, {}. Spread over the time since {}, {} of them \
             are the stretch's and count in its figure.",
            l.account,
            l.rise.points,
            iso_of(l.rise.at),
            iso_of(l.rise.since),
            fixed(l.here, 2)
        );
    }
    for (account, (at, percent)) in others {
        let _ = writeln!(
            out,
            "{account}: not read in the stretch, so what it rose is unknown. Last read at {}, at {percent}%.",
            iso_of(at)
        );
    }
}

// Why the week's rise is unknown at the end `hi` of the stretch, where it is.
fn unread(weeks: &[Course], hi: f64) -> Option<String> {
    let Some(last) = weeks.last() else {
        let why = "the usage log holds no reading of the week in the stretch: its rise is unknown";
        return Some(why.to_owned());
    };
    let at = last.to.1;
    (at < hi - OLD_S).then(|| {
        let at = iso_of(at);
        format!("the last reading, at {at}, is over an hour before the end of the stretch: what rose after it is unknown")
    })
}

// The points that `make week-usage` counts over the stretch `lo` to `hi`, and why they are unknown where they are.
pub(super) fn risen(rows: &[Row], (lo, hi): (f64, f64)) -> Result<f64, String> {
    let weeks = courses(rows, (lo, hi));
    let all =
        || weeks.iter().map(Course::risen).sum::<f64>() + laid(&late(&readings(rows), (lo, hi)));
    unread(&weeks, hi).map_or_else(|| Ok(all()), Err)
}

// The mean of the `n` largest of `each`.
fn mean_of_most(each: impl Iterator<Item = f64>, n: usize) -> f64 {
    let mut each: Vec<f64> = each.collect();
    each.sort_by(|a, b| b.total_cmp(a));
    each.truncate(n);
    each.iter().sum::<f64>() / count(n)
}

// What the `n` hours of most points give in a day that rises evenly by `rate` points an hour, each read as it comes in whole points.
fn even(rate: f64, n: usize) -> f64 {
    let day = (0..n.max(24)).map(|h| ((count(h) + 1.0) * rate).floor() - (count(h) * rate).floor());
    mean_of_most(day, n)
}

// The report of the `n` hours of most points of the stretch at `now`, `changed` finding the tasks' commits, and why it gives no number where
// it gives none.
fn busiest(
    (rows, keys): (&[Row], &OnKeys),
    changed: &dyn Fn(&str, &[Key]) -> Commits,
    (lo, hi): (f64, f64),
    (n, now): (usize, f64),
) -> (String, Option<String>) {
    let weeks = courses(rows, (lo, hi));
    let late = late(&readings(rows), (lo, hi));
    let read: Vec<f64> = read_at(rows).into_iter().map(|r| r.1).collect();
    let mut out = format!(
        "# The week's usage in its {n} busiest hours, {} to {}\n\nThe whole account's, other projects' use with it, from the percentages in \
         the usage log. A rise after an hour or more with no reading is spread over the time since the reading before it, and one of {AT_ONCE} \
         points or more at once over the time since the figure last moved: both are marked `spread`. `unknown` is an hour with no \
         reading.\n\n",
        iso_of(lo),
        iso_of(hi)
    );
    // each clock hour the stretch touches: its start, its points in the stretch where they are known, the points' worth a key paid for, and
    // whether a part of the points is spread
    let mut hours: Vec<(f64, Option<f64>, f64, bool)> = Vec::new();
    let mut hour = hour_of(lo);
    while hour < hi {
        let span = (hour.max(lo), (hour + HOUR).min(hi));
        let rises = weeks.iter().flat_map(|w| &w.rises);
        let rises: Vec<&Rise> = rises.filter(|r| r.within(span) > 0.0).collect();
        let points: f64 = rises.iter().map(|r| r.within(span)).fold(0.0, |a, b| a + b);
        let seen = !rises.is_empty() || read.iter().any(|at| *at > span.0 && *at <= span.1);
        // one found late makes no hour known: the other accounts were not read in it
        let after: f64 = late.iter().map(|l| l.rise.within(span)).sum();
        let points = points + after;
        let spread = after > 0.0 || rises.iter().any(|r| r.at - r.since > OLD_S);
        hours.push((hour, seen.then_some(points), keys.in_hour(hour), spread));
        hour += HOUR;
    }
    let known = hours.iter().filter(|h| h.1.is_some()).count();
    let any = hours.iter().filter(|h| h.1.is_some() || h.2 > 0.0);
    let mut most: Vec<(f64, f64)> = any.map(|h| (h.1.unwrap_or(0.0) + h.2, h.0)).collect();
    most.sort_by(|a, b| b.0.total_cmp(&a.0));
    most.truncate(n);
    head(
        &mut out,
        &[
            "hour",
            "points risen",
            "",
            "points' worth on an API key",
            "one of the busiest",
        ],
    );
    for (hour, points, key, spread) in &hours {
        let taken = most.iter().any(|m| m.1.total_cmp(hour).is_eq());
        let cells = [
            utc_of(*hour),
            points.map_or_else(|| UNKNOWN.to_owned(), |p| fixed(p, 2)),
            if *spread { "spread" } else { "" }.to_owned(),
            fixed(*key, 2),
            if taken { "yes" } else { "" }.to_owned(),
        ];
        line(&mut out, &cells);
    }
    out.push('\n');
    told(&mut out, rows, (&weeks, &late), (lo, hi));
    keys.tell(&mut out, hours.iter().filter_map(|h| h.1).sum());
    if let Some(why) = unread(&weeks, hi).or_else(|| keys.unknown()) {
        return (out, Some(why));
    }
    if known < n {
        let why = format!("{known} hours of the stretch have a reading, under the {n} the figure is the mean of: ask for a longer one");
        return (out, Some(why));
    }
    let figure = mean_of_most(most.iter().map(|m| m.0), n);
    let days =
        [0.75, 1.0, 1.25, 1.5, 2.0].map(|rate| format!("{rate} gives {}", fixed(even(rate, n), 2)));
    let _ = writeln!(
        out,
        "\n{} points an hour in the {n} hours of most, of {known} known. A percentage is read in whole points, so an even day reads high \
         here: by points an hour, {}. Where each point is read about the turn of an hour, 1 can give as much as 2.00. A week spread evenly \
         is {}.\n",
        fixed(figure, 2),
        days.join(", "),
        fixed(100.0 / WEEK_H, 2)
    );
    let span = whole((lo, hi), now);
    if span.0 >= span.1 {
        return (out, Some(NO_HOUR.to_owned()));
    }
    let work = Worked::read(rows, changed, span).and_then(|w| w.pace(&mut out));
    match work {
        Ok(work) => {
            let _ = writeln!(out, "NUMBER {} WORK {}", fixed(figure, 2), fixed(work, 1));
            (out, None)
        }
        Err(why) => (out, Some(why)),
    }
}

// The report of the log's `rows` over the stretch, and why it gives no number where it gives none.
fn render((rows, keys): (&[Row], &OnKeys), (lo, hi): (f64, f64)) -> (String, Option<String>) {
    let weeks = courses(rows, (lo, hi));
    let late = late(&readings(rows), (lo, hi));
    let tasks = finished(rows, (lo, hi));
    let mut out = format!(
        "# The week's usage, {} to {}\n\nThe whole account's, other projects' use with it, from the percentages in the usage log.\n\n",
        iso_of(lo),
        iso_of(hi)
    );
    hours(&mut out, (rows, keys), (lo, hi), &weeks, &tasks);
    told(&mut out, rows, (&weeks, &late), (lo, hi));
    let read = weeks.iter().map(Course::risen).sum::<f64>() + laid(&late);
    keys.tell(&mut out, read);
    if let Some(why) = unread(&weeks, hi).or_else(|| keys.unknown()) {
        return (out, Some(why));
    }
    let last = &weeks[weeks.len() - 1];
    let span = (hi - lo) / HOUR;
    // what the login's own week rose by, and with what keys paid for
    let (own, rate) = (read / span, (read + keys.points()) / span);
    // a point for each week read
    let off = weeks.iter().map(|_| 1.0).sum::<f64>() / span;
    let _ = writeln!(
        out,
        "\n{} points an hour over {} hours, up to {} off either way: a percentage is read in whole points. A week spread evenly is {}.",
        fixed(rate, 2),
        fixed(span, 1),
        fixed(off, 2),
        fixed(100.0 / WEEK_H, 2)
    );
    if span < SHORT_H {
        let _ = writeln!(
            out,
            "WARNING: under {SHORT_H} hours, one point moves the rate much: ask for a longer stretch."
        );
    }
    let left = ts(last.resets).map_or(0.0, |t| t - hi) / HOUR;
    if left > 0.0 {
        let _ = writeln!(
            out,
            "At the rate read {}'s week would stand at {}% when it resets, in {} hours.",
            last.account,
            fixed(last.to.0 + own * left, 0),
            fixed(left, 1)
        );
    }
    let _ = writeln!(out, "NUMBER {} WORK {}", fixed(rate, 2), tasks.len());
    (out, None)
}

// Where a report is asked: the tree, and its clone's git common directory.
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    pub(super) root: &'a Path,
    pub(super) common: &'a Path,
}

// A report's text over the stretch `lo` to `hi`, from where it is asked and the log's rows, and why it gives no number where it
// gives none.
pub(super) type Render<'a> = &'a dyn Fn(Place, &[Row], (f64, f64)) -> (String, Option<String>);

// A report's text over the stretch `lo` to `hi` of the tree `root`, and why it gives no number where it gives none.
pub(super) type Told = Result<(String, Option<String>), String>;

// The ends of a stretch in seconds.
fn ends((since, until): (&str, &str), now: f64) -> Result<(f64, f64), String> {
    if since.is_empty() {
        return Err("SINCE=<utc> is wanted".to_owned());
    }
    let hi = if until.is_empty() { now } else { ts(until)? };
    let lo = ts(since)?;
    if lo >= hi || hi > now {
        let (lo, hi) = (iso_of(lo), iso_of(hi));
        return Err(format!(
            "SINCE={lo} is not before UNTIL={hi}, or that is still to come"
        ));
    }
    Ok((lo, hi))
}

// The command `name` over the stretch its `args` name, `--since <utc> [--until <utc>] [--root <tree>]`: exit 1 where `render` gives no
// number.
pub(super) fn stretch(name: &str, args: &[String], now: u64, render: Render) -> Reply {
    unlogged(name, args, now, &|root, span| {
        let common = common_of(root)?;
        let rows = done_alone(&common, log(&common));
        let place = Place {
            root,
            common: &common,
        };
        Ok(render(place, &rows, span))
    })
}

// [`stretch`] for a report that reads nothing of the usage log, which takes some seconds to read.
pub(super) fn unlogged(
    name: &str,
    args: &[String],
    now: u64,
    render: &dyn Fn(&Path, (f64, f64)) -> Told,
) -> Reply {
    let specs = ["--since", "--until", "--root"].map(Spec::value);
    let failed = |out: String, why: String, code| reply(out, format!("{name}: {why}\n"), code);
    match parse_with(args, &specs, 0) {
        Ok(p) => {
            let asked = (p.text("--since", ""), p.text("--until", ""));
            let root = Path::new(p.text("--root", "."));
            match ends(asked, secs(now)).and_then(|span| render(root, span)) {
                Ok((out, None)) => reply(out, String::new(), 0),
                Ok((out, Some(why))) => failed(out, why, 1),
                Err(why) => failed(String::new(), why, 1),
            }
        }
        Err(why) => failed(String::new(), why, 2),
    }
}

// `karo-gate measure week-usage [--busiest <n>] [--root <tree>] --since <utc> [--until <utc>]`, the home directory `home`, `changed`
// finding the tasks' commits.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, changed: Changed) -> Reply {
    let name = "week-usage";
    let Some(i) = args.iter().position(|a| a == "--busiest") else {
        return stretch(name, args, now, &|at, rows, span| {
            let keys = OnKeys::of((at.common, home), rows, span);
            or_unknown(render((rows, &keys), span), (at, rows, changed), span)
        });
    };
    let n = args.get(i + 1).and_then(|n| n.parse::<usize>().ok());
    let Some(n) = n.filter(|n| *n > 0) else {
        let why = format!("{name}: BUSIEST=<how many hours> is a number from 1 up\n");
        return reply(String::new(), why, 2);
    };
    let rest = [&args[..i], &args[i + 2..]].concat();
    stretch(name, &rest, now, &|at, rows, span| {
        let by_clone = |since: &str, tasks: &[Key]| changed(at.common, since, tasks);
        let keys = OnKeys::of((at.common, home), rows, span);
        let told = busiest((rows, &keys), &by_clone, span, (n, secs(now)));
        or_unknown(told, (at, rows, changed), span)
    })
}

#[cfg(test)]
mod tests;

// WHAT STANDS OUT: each step's days read from the first to the last, a flag raised by a wide gap over several runs and ended only well inside
// it. What stands today is worked out from the days each time, so nothing but the days is kept.
//
// - above, below: against the estimate of what the step does.
// - slower: against its own week before the day it began. That week is kept with the flag and does not move on, or a step that stays slow
//   would become its own past and be let off. Once somebody has found that nothing is owed for it, its time at that moment is its past.
// - tail: a few runs many times as long as the usual one.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged

use super::day::{at_part, count, named, Row};
use super::settings::{Estimate, Settings};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Above,
    Below,
    Slower,
    Tail,
}

pub const KINDS: [Kind; 4] = [Kind::Above, Kind::Below, Kind::Slower, Kind::Tail];

impl Kind {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Above => "above",
            Self::Below => "below",
            Self::Slower => "slower",
            Self::Tail => "tail",
        }
    }
}

// A flag that stands: the day it began, the seconds a day loses by it, and for a slower step the median of the week before.
#[derive(Debug, Clone, PartialEq)]
pub struct Flag {
    pub kind: Kind,
    pub since: i64,
    pub loss: f64,
    pub past: Option<f64>,
}

// One step's days as they were read: the flags that stand at the end, every raising (`true`) and ending with its day, and whether it got
// slower but loses too little to be flagged.
#[derive(Debug, Default)]
pub struct Told {
    pub flags: Vec<Flag>,
    pub moves: Vec<(i64, Kind, bool)>,
    pub little: bool,
}

impl Told {
    fn flag(&self, kind: Kind) -> Option<&Flag> {
        self.flags.iter().find(|f| f.kind == kind)
    }

    // The flag `kind` on `day`: as it is, where that is another thing than before a move too.
    fn set(&mut self, day: i64, kind: Kind, is: Option<Flag>) {
        let had = self.flag(kind).is_some();
        self.flags.retain(|f| f.kind != kind);
        if had != is.is_some() {
            self.moves.push((day, kind, !had));
        }
        self.flags.extend(is);
    }

    // How many flags came, went and came again from `day` on.
    #[must_use]
    pub fn flipped(&self, day: i64) -> usize {
        let again = |k: &Kind| {
            let raised = self
                .moves
                .iter()
                .filter(|(d, kind, up)| *d >= day && kind == k && *up);
            raised.count() > 1
        };
        KINDS.iter().filter(|k| again(k)).count()
    }
}

// A day that can be judged: its number, the median, and that for the amount its estimate is for.
struct Judged {
    day: i64,
    median: f64,
    of_one: f64,
    runs: f64,
}

// The time of `row` that its estimate is held to.
#[must_use]
pub fn of_one(row: &Row, estimate: Option<&Estimate>) -> Option<f64> {
    let per = estimate
        .and_then(|e| row.per.get(e.amount.as_ref()?))
        .copied();
    per.or(row.median)
}

// The days `rows` of one step, the oldest first; `answered` are the days on which nothing was found owed for it.
#[must_use]
pub fn told(rows: &[Row], estimate: Option<&Estimate>, answered: &[i64], set: &Settings) -> Told {
    let mut told = Told::default();
    let mut days: Vec<Judged> = Vec::new();
    let mut answers = answered.iter().copied().peekable();
    let mut pinned: Option<(i64, f64)> = None;
    for (i, row) in rows.iter().enumerate() {
        let Some(day) = named(&row.day) else {
            continue;
        };
        while let Some(at) = answers.next_if(|a| *a <= day) {
            answer(&mut told, &days, &mut pinned, at);
        }
        tail(&mut told, &rows[..=i], day, set);
        let judged = row
            .median
            .zip(of_one(row, estimate))
            .filter(|_| row.judged >= set.runs);
        let Some((median, of_one)) = judged else {
            continue;
        };
        days.push(Judged {
            day,
            median,
            of_one,
            runs: count(row.runs),
        });
        if let Some(e) = estimate {
            against_estimate(&mut told, &days, e.size, set);
        }
        slower(&mut told, &days, pinned, set);
    }
    for at in answers {
        answer(&mut told, &days, &mut pinned, at);
    }
    told
}

fn answer(told: &mut Told, days: &[Judged], pinned: &mut Option<(i64, f64)>, at: i64) {
    if told.flag(Kind::Slower).is_some() {
        *pinned = days.last().map(|d| (at, d.median));
        told.set(at, Kind::Slower, None);
    }
}

fn against_estimate(told: &mut Told, days: &[Judged], size: usize, set: &Settings) {
    let now = days
        .last()
        .unwrap_or_else(|| unreachable!("asked after a day is added"));
    let last = &days[days.len().saturating_sub(set.above.of)..];
    // the flag as it stands, or a new one of the first of enough days past the line
    let next = |told: &Told, kind, past: &dyn Fn(f64) -> bool, ended: bool, loss: f64| {
        let flag = |since| Flag {
            kind,
            since,
            loss,
            past: None,
        };
        if let Some(f) = told.flag(kind) {
            return (!ended).then(|| flag(f.since));
        }
        let mut hit = last.iter().filter(|d| past(d.of_one));
        let first = hit.next()?.day;
        (1 + hit.count() >= set.above.days).then(|| flag(first))
    };
    let top = set.sizes[size].1;
    // what one amount takes too much, as a share of the run's own time
    let over = if now.of_one > 0.0 {
        now.median * (1.0 - top / now.of_one)
    } else {
        0.0
    };
    let is = next(
        told,
        Kind::Above,
        &|s| s >= set.above.raised * top,
        now.of_one < set.above.ended * top,
        (over * now.runs).max(0.0),
    );
    told.set(now.day, Kind::Above, is);
    if let Some(under) = size.checked_sub(set.below.sizes).map(|s| set.sizes[s].1) {
        // one day over the line ends it no more than one under it raises it, and no day from before it was raised helps to
        let over = days
            .iter()
            .rev()
            .take_while(|d| d.of_one >= set.below.ended * under)
            .count();
        let is = next(
            told,
            Kind::Below,
            &|s| s < under,
            over >= set.above.days,
            0.0,
        );
        told.set(now.day, Kind::Below, is);
    }
}

fn slower(told: &mut Told, days: &[Judged], pinned: Option<(i64, f64)>, set: &Settings) {
    told.little = false;
    let s = &set.slower;
    let [.., first, now] = days else {
        return;
    };
    let lost = |d: &Judged, past: f64| (d.median - past) * d.runs;
    if let Some(f) = told.flag(Kind::Slower) {
        let past = f.past.unwrap_or_default();
        let (since, stands) = (f.since, now.median >= s.ended * past);
        let is = Flag {
            kind: Kind::Slower,
            since,
            loss: lost(now, past),
            past: Some(past),
        };
        told.set(now.day, Kind::Slower, stands.then_some(is));
        return;
    }
    // the days since an answer alone, and never a slower past than the one it set
    let from = pinned.map_or(i64::MIN, |(at, _)| at);
    let week = days
        .iter()
        .filter(|d| d.day < first.day && d.day >= (first.day - s.week).max(from));
    let mut week: Vec<f64> = week.map(|d| d.median).collect();
    let own = if week.len() >= s.week_least {
        at_part(&mut week, 0.5)
    } else {
        None
    };
    let set_by = pinned.filter(|(at, _)| *at <= first.day).map(|(_, m)| m);
    let past = match (own, set_by) {
        (Some(a), Some(b)) => a.min(b),
        (a, b) => match a.or(b) {
            Some(past) => past,
            None => return,
        },
    };
    let both = |is: &dyn Fn(&Judged) -> bool| is(first) && is(now);
    if past > 0.0 && both(&|d| d.median >= s.raised * past) {
        if both(&|d| lost(d, past) >= s.loses) {
            let is = Flag {
                kind: Kind::Slower,
                since: first.day,
                loss: lost(now, past),
                past: Some(past),
            };
            told.set(now.day, Kind::Slower, Some(is));
        } else {
            told.little = true;
        }
    }
}

// The rows of the last days, the row of `day` being the last of `rows`.
#[must_use]
pub fn last(rows: &[Row], day: i64, days: i64) -> &[Row] {
    let from = rows
        .iter()
        .rposition(|r| named(&r.day).is_some_and(|d| d <= day - days));
    &rows[from.map_or(0, |i| i + 1)..]
}

fn tail(told: &mut Told, rows: &[Row], day: i64, set: &Settings) {
    let of = last(rows, day, set.tail.days);
    let slow: usize = of.iter().map(|r| r.slow).sum();
    #[expect(clippy::cast_precision_loss, reason = "a few days")]
    let loss = of.iter().map(|r| r.slow_s).sum::<f64>() / set.tail.days as f64;
    let flag = |since| Flag {
        kind: Kind::Tail,
        since,
        loss,
        past: None,
    };
    let is = match told.flag(Kind::Tail) {
        // days with hardly a run do not show that the slow ones are gone
        Some(f) => (slow > 0 || of.iter().map(|r| r.judged).sum::<usize>() < set.runs)
            .then(|| flag(f.since)),
        // however little they lose: a rare broken case is what it is for, and the page puts what loses most first
        None => (slow >= set.tail.runs).then(|| {
            let first = of.iter().find(|r| r.slow > 0).and_then(|r| named(&r.day));
            flag(first.unwrap_or(day))
        }),
    };
    told.set(day, Kind::Tail, is);
}

// THE POINTS THAT AN API KEY'S TOKENS WOULD HAVE BEEN (S3763), for `make week-usage`, and for what shares
// its points out, `make usage-report` and `make work-price` (S3794): builders on a key raise no percentage, so while the
// month's free credits went first its number fell to a third with as many tokens spent, and would climb again once they were gone.
//
// THE TOKENS of each clock hour are those its line keeps, or read from the transcripts where its line keeps none ([`super::super::keyed`]). Of an
// hour that the stretch holds in part, a line's count by the part of the hour, since it says no moment.
//
// THE PRICE is what a point of the week went with on the days before ([`super::token_spend::point`]), in hours with no builder on a key.
//
// UNKNOWN IS NEVER 0: a launch on a key whose transcript is not found, or tokens with no day to price them by, gives no number.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use super::super::super::events::fixed;
use super::super::keyed::{read, FIELD};
use super::super::list_prices::{price, told, Unlisted};
use super::super::sources::{hour_of, Counts, HOUR, NAMES};
use super::super::{folders, utc_of};
use super::token_spend::{no_day, point, starts, Point};
use super::{int, millions, text, weigh, Row};

// What keys paid for in a stretch.
#[derive(Default)]
pub(super) struct OnKeys {
    // The weighted tokens of each clock hour that has any, by its start as the log spells it.
    hours: BTreeMap<String, f64>,
    // The launches whose transcripts are not found.
    lost: BTreeSet<String>,
    point: Option<Point>,
    unpriced: Unlisted,
}

impl OnKeys {
    // That of the stretch `lo` to `hi` by the log's `rows`, in the clone of `common`, `home` the user's.
    // PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
    pub(super) fn of(at: (&Path, &Path), rows: &[Row], (lo, hi): (f64, f64)) -> Self {
        Self::each(at, rows, (&[lo], hi)).remove(0)
    }

    // That of each stretch from one of `froms` to `hi`, the transcripts and the price of a point read once for them all.
    pub(super) fn each(
        (common, home): (&Path, &Path),
        rows: &[Row],
        (froms, hi): (&[f64], f64),
    ) -> Vec<Self> {
        let kept = rows.iter().filter(|r| r.contains_key("hour"));
        // an hour written again counts by its last line
        let kept: BTreeMap<&str, &Row> = kept.map(|r| (text(r, "hour"), r)).collect();
        let held = |h: f64| kept.get(utc_of(h).as_str()).and_then(|r| r.get(FIELD));
        let hours = |lo: f64| {
            std::iter::successors(Some(hour_of(lo)), |h| Some(h + HOUR)).take_while(|h| *h < hi)
        };
        let lacking = froms.iter().filter_map(|lo| {
            let first = hours(*lo).find(|h| held(*h).is_none())?;
            Some(first.max(*lo))
        });
        let paid = lacking.min_by(f64::total_cmp).map(|from| {
            let projects = folders::projects(common, &home.join(".claude/projects"));
            read((common, &projects), (from, hi))
        });
        let one = |lo: &f64| {
            let mut out = Self::default();
            for hour in hours(*lo) {
                let at = utc_of(hour);
                if let Some(own) = held(hour) {
                    let share = ((hour + HOUR).min(hi) - hour.max(*lo)) / HOUR;
                    out.add(&at, own, share);
                } else if let Some(own) = paid.as_ref().and_then(|p| p.of_hour_from(hour, *lo)) {
                    out.add(&at, &own, 1.0);
                }
            }
            out
        };
        let mut all: Vec<Self> = froms.iter().map(one).collect();
        if all.iter().any(|k| k.tokens() > 0.0) {
            let price = point(rows, &starts(common, home), hi);
            for own in all.iter_mut().filter(|k| k.tokens() > 0.0) {
                own.point.clone_from(&price);
            }
        }
        all
    }

    // Adds `share` of what keys paid for in the hour `at`, `own` as its line keeps it.
    fn add(&mut self, at: &str, own: &serde_json::Value, share: f64) {
        let lost = own["lost"].as_array().into_iter().flatten();
        let lost = lost.filter_map(|l| l.as_str());
        self.lost.extend(lost.map(str::to_owned));
        for (model, n) in own["models"].as_object().into_iter().flatten() {
            let counts: Counts = NAMES.map(|k| int(&n[k]));
            let p = price(model);
            if !p.own {
                self.unpriced.insert(model.clone(), p.row);
            }
            *self.hours.entry(at.to_owned()).or_default() += weigh(model, &counts) * share;
        }
    }

    fn tokens(&self) -> f64 {
        self.hours.values().fold(0.0, |sum, t| sum + t)
    }

    // The points that `tokens` would have been; 0 where no day tells, which [`Self::unknown`] says.
    fn worth(&self, tokens: f64) -> f64 {
        self.point.as_ref().map_or(0.0, |p| tokens / p.tokens)
    }

    // The points' worth of the clock hour that began at `hour`.
    pub(super) fn in_hour(&self, hour: f64) -> f64 {
        self.worth(self.hours.get(&utc_of(hour)).copied().unwrap_or_default())
    }

    // That of the whole stretch.
    pub(super) fn points(&self) -> f64 {
        self.worth(self.tokens())
    }

    // Both sums, the tokens and the price, where a key paid for any; `read` the points read in the stretch.
    pub(super) fn tell(&self, out: &mut String, read: f64) {
        let Some(p) = &self.point else {
            return;
        };
        let _ = writeln!(
            out,
            "Builders on an API key took {} million weighted tokens, which raise no percentage: {} points' worth, beside {} points read. A \
             point went with {}.",
            millions(self.tokens()),
            fixed(self.points(), 2),
            fixed(read, 2),
            p.told
        );
        out.push_str(&told(&self.unpriced));
    }

    // Why what keys paid for is unknown, where it is.
    pub(super) fn unknown(&self) -> Option<String> {
        if !self.lost.is_empty() {
            let lost: Vec<&str> = self.lost.iter().map(String::as_str).collect();
            return Some(format!(
                "no transcript is found of a builder started on an API key, so what it spent is unknown: {}",
                lost.join("; ")
            ));
        }
        let unpriced = self.tokens() > 0.0 && self.point.is_none();
        unpriced.then(|| {
            format!(
                "{}, so what builders on an API key spent is unknown",
                no_day()
            )
        })
    }
}

#[cfg(test)]
pub(super) mod tests;

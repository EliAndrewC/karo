// WHAT A PIECE OF WORK SPENT OF THE WEEK SINCE A MOMENT, from the usage log alone, for whoever holds a feature to its price
// (`make work-price`): the points the week rose, and those that the tokens of builders on an API key would have been ([`super::on_keys`]),
// times the work's share of the tokens of every task finished since, whoever paid for them.
//
// The coordinating session's tokens and the work not handed in yet are in no task's line, so they fall to each piece of work by its
// share. UNKNOWN IS NEVER 0: with no reading of the week since the moment there is no answer, and where what a key paid for is not
// all known the points are the least it can be, and [`Spend::unknown`] says why: a price already passed is passed all the same.
// PROCESS: WORK_PRICED_BEFORE_START.spend_beside_share

use std::collections::BTreeSet;
use std::path::Path;

use super::super::super::events::ts;
use super::super::list_prices::Unlisted;
use super::super::{log, price};
use super::on_keys::OnKeys;
use super::rate::courses;
use super::{key_of, list, text, Row};

// What the work spent, and how it was reckoned.
#[derive(Debug, Clone, PartialEq)]
pub struct Spend {
    // The points of the week that are its own.
    pub points: f64,
    // The points the week rose, every account's added, and the work's share of the finished tasks' tokens.
    pub risen: f64,
    pub share: f64,
    // The points that the tokens of builders on an API key would have been, beside those risen.
    pub on_keys: f64,
    // Why that is not all of it, where it is not.
    pub unknown: Option<String>,
    // Its tasks finished since, each `<feature> <task>`; a repair is none of them.
    pub finished: BTreeSet<String>,
    // The models of either that no price is known for.
    pub unlisted: Unlisted,
}

// The tasks of the line `row`, each `<feature> <task>`, and those it mended.
fn named(row: &Row) -> (Vec<String>, Vec<String>) {
    let feature = text(row, "feature");
    let own = list(row, "tasks").into_iter();
    let mended = list(row, "for").into_iter();
    // `532:T02` another feature's, `T02` its own
    let mended = mended.map(|t| {
        t.split_once(':')
            .map_or_else(|| format!("{feature} {t}"), |(of, id)| format!("{of} {id}"))
    });
    let own = own.map(|t| format!("{feature} {t}"));
    (own.collect(), mended.collect())
}

// A piece of work asked about: from when (epoch seconds), and whether a task, `<feature> <task>`, is its own.
pub type Ask<'a> = (f64, &'a dyn Fn(&str) -> bool);

// What each work of `asks` spent until `now` (epoch seconds), by the log under `common`, `home` the user's; none where the week was not
// read in that time. A repair is its work's where a task it mended is. Asked at once, the log and the transcripts are read once.
#[must_use]
pub fn since((common, home): (&Path, &Path), now: f64, asks: &[Ask]) -> Vec<Option<Spend>> {
    let rows = log(common);
    let froms: Vec<f64> = asks.iter().map(|a| a.0).collect();
    let keys = OnKeys::each((common, home), &rows, (&froms, now));
    let each = asks.iter().zip(&keys);
    each.map(|(ask, keys)| one(&rows, keys, (ask, now)))
        .collect()
}

// That of one work, `keys` what keys paid for in its time.
fn one(rows: &[Row], keys: &OnKeys, ((from, inside), now): (&Ask, f64)) -> Option<Spend> {
    let from = *from;
    let weeks = courses(rows, (from, now));
    if weeks.is_empty() {
        return None;
    }
    let rises = weeks.iter().flat_map(|w| &w.rises);
    let risen = rises.fold(0.0, |sum, r| sum + r.points);
    let in_time = |r: &&Row| ts(text(r, "utc")).is_ok_and(|t| t > from && t <= now);
    let mut ours = BTreeSet::new();
    let mut finished = BTreeSet::new();
    let mut lines = Vec::new();
    for row in rows.iter().filter(in_time) {
        let Some((feature, tasks)) = key_of(row) else {
            continue;
        };
        lines.push(serde_json::Value::Object(row.clone()).to_string());
        let (own, mended) = named(row);
        if own.iter().chain(&mended).any(|n| inside(n)) {
            ours.insert(format!("{feature} {tasks}"));
        }
        finished.extend(own.into_iter().filter(|n| inside(n)));
    }
    let (mut own, mut all) = (0.0, 0.0);
    let mut unlisted = Unlisted::new();
    for (key, cost) in price::of_tasks(lines.into_iter()) {
        unlisted.extend(cost.unlisted);
        all += cost.tokens;
        if ours.contains(&key) {
            own += cost.tokens;
        }
    }
    let share = if all > 0.0 { own / all } else { 0.0 };
    Some(Spend {
        points: (risen + keys.points()) * share,
        risen,
        share,
        on_keys: keys.points(),
        unknown: keys.unknown(),
        finished,
        unlisted,
    })
}

#[cfg(test)]
mod tests;

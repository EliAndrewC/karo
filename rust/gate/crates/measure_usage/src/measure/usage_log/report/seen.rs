// WORK WHOSE TOKENS ARE NOT SEEN: whether the usage log can hold what a stretch of time spent, asked by each of the five reports of the
// week's usage (`make week-usage`, its `BUSIEST=`, `token-spend`, `throttle-spend`, `busy-spend`) before it gives its `NUMBER`. An hour that
// fails is unknown, and there is no number over it: its hours and tasks are named (S3082).
//
// WHY: a builder that does its work where the log does not look, such as a session on another account, while its own only waits, lowers
// each of those numbers and none of the use. However it hides, its tasks are finished and change as many lines.
//
// AN HOUR FAILS WHERE:
// - a task finished in it changed lines of code or tests, and its builders' tokens are under [`least`] for as many, or their transcripts were
//   not found. A task that changed documents alone changed no line and is never one, and a withdrawn one is not asked of;
// - the builders' tokens in the hours that its tasks were built in are under what those tasks' own lines say, of which they are a
//   part: the hours' lines do not hold them;
// - a session ran in it with another configuration folder, and its use is not all seen ([`super::super::folders`]).
//
// THE BAR is of work, so every model's tokens are weighed at one price for it: at its own, half of Opus's, an honest task of Sonnet's was under it
// (S3170). What the reports print keeps each model's price. Counted 2026-12-31 over the 2,703 tasks finished from 2026-12-21T00:00Z: 2,021
// changed lines, 57 of them built on Sonnet alone. None is under it, and at a twentieth of its tokens 95 in 100 would be, each of Sonnet's too.
// In the 206 hours whose lines stand whole to 2026-12-30T20:00Z, the hours' tokens are 1.03 times the tasks' or more.

use std::collections::BTreeMap;
use std::path::Path;

use super::super::super::shared::iso_of;
use super::super::list_prices::BASE;
use super::super::sources::{hour_of, BUILDERS, HOUR, HOUR_UNKNOWN};
use super::super::{folders, utc_of};
use super::busy_spend::{count, tasks_in, Changed, Key, BACK_S};
use super::token_spend::lines;
use super::{int, key_of, millions, text, weigh, Row, Week};

// The tokens, weighted at [`BASE`]'s price, that a builder takes for any change at all, and for each line up to [`LINES`].
// PROCESS: GUESS (this file's header has what falls under them)
const ANY: f64 = 60_000.0;
// PROCESS: GUESS (as above)
const A_LINE: f64 = 200.0;
// The lines past which a change asks no more tokens: a rename sweeps thousands of them in a few turns.
// PROCESS: GUESS (one of 11,483 lines took 0.6 million, less than the middle task of 400)
const LINES: f64 = 300.0;
// The share of its tasks' tokens that the hours' lines must hold at the least.
// PROCESS: GUESS (a tenth of slack: the lowest seen is 1.03)
const HELD: f64 = 0.9;

// The parts of a task's line that are its builders' (`super::super::parts`): one sent by a close-out is called a fix round.
const DOES: [&str; 2] = ["builder", "fix round"];

// The least weighted tokens that `lines` changed are believed of.
fn least(lines: f64) -> f64 {
    ANY + A_LINE * lines.min(LINES)
}

// What a task's builders spent, and for how long, in seconds.
#[derive(Clone, Copy, Default)]
struct Spent {
    // weighted by each model's own price, as the hours' lines are
    tokens: f64,
    // weighted all at [`BASE`]'s: how much work was seen, whichever model did it, which [`least`] is asked of
    work: f64,
    wall: f64,
}

// Each task's, by the most that a line of it says; 0 where its transcripts were not found. One that no line tells the parts of is left
// out: it is still to be read.
fn spent(rows: &[Row]) -> BTreeMap<(String, String), Spent> {
    let mut out: BTreeMap<(String, String), Spent> = BTreeMap::new();
    for row in rows.iter().filter(|r| !r.contains_key("after")) {
        let (Some(key), Some(parts)) = (key_of(row), row.get("parts")) else {
            continue;
        };
        let builders = parts.as_array().into_iter().flatten();
        let builders = builders.filter(|p| DOES.iter().any(|d| p["agent"] == *d));
        let tokens = builders.map(|p| {
            let n = |kind: &str| int(&p["tokens"][kind]);
            let own = [
                0,
                n("fresh"),
                n("cache_write"),
                0,
                n("cache_read"),
                n("output"),
            ];
            let model = p["model"].as_str().unwrap_or_default();
            (weigh(model, &own), weigh(BASE, &own))
        });
        let (tokens, work) = tokens.fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        let wall = row.get("minutes").and_then(|m| m["wall"].as_f64());
        let one = out.entry(key).or_default();
        one.tokens = one.tokens.max(tokens);
        one.work = one.work.max(work);
        one.wall = one.wall.max(wall.unwrap_or(0.0) * 60.0);
    }
    out
}

// The hours of the stretch in which a task was finished whose builders' tokens are too few for its lines, each with those tasks.
fn too_few(
    tasks: &[(f64, Key, Spent)],
    changed: &dyn Fn(&str, &[Key]) -> super::busy_spend::Commits,
    lo: f64,
) -> Result<Vec<(f64, String)>, String> {
    if tasks.is_empty() {
        return Ok(Vec::new());
    }
    let keys: Vec<Key> = tasks.iter().map(|t| t.1.clone()).collect();
    let commits = changed(&iso_of(lo - BACK_S), &keys)
        .map_err(|why| format!("the tasks' commits cannot be read: {why}"))?;
    // by hour
    let mut few: BTreeMap<String, (f64, Vec<String>)> = BTreeMap::new();
    for ((at, (feature, ids), spent), own) in tasks.iter().zip(commits) {
        let lines: usize = own.iter().flatten().map(|c| c.1).sum();
        if lines > 0 && spent.work < least(count(lines)) {
            let (hour, ids) = (before(*at), ids.join(","));
            let tokens = millions(spent.work);
            let named = format!("{feature} {ids} ({lines} lines, {tokens} million)");
            let one = few.entry(utc_of(hour)).or_insert((hour, Vec::new()));
            one.1.push(named);
        }
    }
    let told = |(hour, tasks): (f64, Vec<String>)| {
        let tasks = tasks.join(", ");
        let why = "too few builders' tokens for the lines their tasks changed";
        (hour, format!("{why}: {tasks}"))
    };
    Ok(few.into_values().map(told).collect())
}

// The start of the hour that a task finished at `at` counts in: one on the hour closes the hour before it.
fn before(at: f64) -> f64 {
    (at / HOUR).ceil() * HOUR - HOUR
}

// The hours whose lines hold fewer builders' tokens than the tasks finished in them took. One is not judged where the line of an hour that
// they were built in is not there.
fn not_held(rows: &[Row], tasks: &[(f64, Key, Spent)]) -> Vec<(f64, String)> {
    let held = lines(rows);
    // by hour: what its tasks took, and when the first of them began
    let mut by: BTreeMap<String, (f64, f64, f64)> = BTreeMap::new();
    for (at, _, spent) in tasks {
        let hour = before(*at);
        let one = by.entry(utc_of(hour)).or_insert((hour, 0.0, hour));
        one.1 += spent.tokens;
        one.2 = one.2.min(hour_of(at - spent.wall));
    }
    let mut out = Vec::new();
    for (hour, took, from) in by.into_values() {
        let (mut sum, mut each) = (Some(0.0), from);
        while each <= hour {
            let row = held.get(utc_of(each).as_str());
            let own = row.map(|r| Week::default().source(r, BUILDERS));
            sum = sum.zip(own).map(|(a, b)| a + b);
            each += HOUR;
        }
        if let Some(sum) = sum.filter(|s| *s < took * HELD) {
            let (sum, took) = (millions(sum), millions(took));
            out.push((
                hour,
                format!("the builders' tokens of the hours its tasks were built in are {sum} million, and the tasks' own {took}"),
            ));
        }
    }
    out
}

// The hours of the stretch in which a session's use is not all seen: by their lines, and by the kept folders where none is written yet.
fn elsewhere(common: &Path, rows: &[Row], (lo, hi): (f64, f64)) -> Vec<(f64, String)> {
    let kept = folders::unseen(common);
    let written = rows.iter().filter(|r| r.contains_key("hour"));
    let written: BTreeMap<&str, &Row> = written.map(|r| (text(r, "hour"), r)).collect();
    let mut out = Vec::new();
    let mut hour = hour_of(lo);
    while hour < hi {
        let at = utc_of(hour);
        let why = match written.get(at.as_str()) {
            Some(row) => row.get(HOUR_UNKNOWN).and_then(|w| w.as_str()),
            None => kept.get(&at).map(String::as_str),
        };
        out.extend(why.map(|w| (hour, w.to_owned())));
        hour += HOUR;
    }
    out
}

// Why what was spent in the stretch is not all seen, `changed` finding the tasks' commits; none where nothing says so.
fn unseen(common: &Path, rows: &[Row], changed: Changed, span: (f64, f64)) -> Option<String> {
    let took = spent(rows);
    let tasks = tasks_in(rows, span)
        .0
        .into_iter()
        .filter_map(|(at, key, _)| {
            let own = took.get(&(key.0.clone(), key.1.join(",")))?;
            Some((at, key, *own))
        });
    let tasks: Vec<(f64, Key, Spent)> = tasks.collect();
    let of = |since: &str, keys: &[Key]| changed(common, since, keys);
    let mut all = match too_few(&tasks, &of, span.0) {
        Ok(few) => few,
        Err(why) => return Some(why),
    };
    all.extend(not_held(rows, &tasks));
    all.extend(elsewhere(common, rows, span));
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let all: Vec<String> = all
        .iter()
        .map(|(hour, why)| format!("{}: {why}", utc_of(*hour)))
        .collect();
    (!all.is_empty()).then(|| {
        format!(
            "not all that was spent is seen, so there is no number over these hours:\n{}",
            all.join("\n")
        )
    })
}

// The report `told` over the stretch `span` of the log's `rows`, its `NUMBER` line, the last, taken out where not all is seen.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// PROCESS: TASK_USAGE_LOGGED.unread_is_unknown
pub(super) fn or_unknown(
    told: (String, Option<String>),
    (common, rows, changed): (&Path, &[Row], Changed),
    span: (f64, f64),
) -> (String, Option<String>) {
    let (mut out, None) = told else {
        return told;
    };
    let why = unseen(common, rows, changed, span);
    if why.is_some() {
        out.truncate(out.rfind("NUMBER ").unwrap_or(out.len()));
    }
    (out, why)
}

#[cfg(test)]
mod tests;

// `make step-times`: EACH STEP'S LOGGED TIMES BESIDE ITS ESTIMATE AND ITS OWN PAST. It adds a line a step for each day that has ended since the last one
// kept ([`day`]), then reads all of them for what stands out ([`flags`]). It builds and times nothing.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_lane_facts::machine_load;
use karo_text::names::lane_dir;
use serde_json::Value;

pub mod day;
pub mod flags;
pub mod line;
pub mod page;
pub mod read;
pub mod settings;

use day::Row;
use settings::{Estimate, Settings};

pub const ROWS: &str = "step-times.jsonl";
const LOCK: &str = "step-times.lock";
// How long a call waits for another that adds the same days.
// PROCESS: GUESS
const LOCK_S: f64 = 120.0;
const USAGE: &str =
    "usage: make step-times [TEXT=1 | STEP=<name> [OF=tail] | DAYS=<n>] [AGAIN=<YYYY-MM-DD>]\n";

// Where it works: the clone, the tree whose settings it reads, the folder of the hooks' own times, and how git is asked there.
pub struct Place<'a> {
    pub common: PathBuf,
    pub tree: PathBuf,
    pub hooks: PathBuf,
    pub git: &'a dyn Fn(&[&str]) -> Result<String, String>,
}

// All that the forms print from.
pub struct Steps {
    pub set: Settings,
    pub estimates: BTreeMap<String, Estimate>,
    pub rows: BTreeMap<String, Vec<Row>>,
    pub told: BTreeMap<String, flags::Told>,
    // the last day that has ended
    pub day: i64,
    // what could not be read or judged
    pub left: Vec<String>,
}

// The words after the verb, `<name>=<value>`, one with no value being as if it were not there.
#[must_use]
pub fn cli(args: &[String], now: f64, place: &Place<'_>) -> Reply {
    let said: Vec<(&str, &str)> = args
        .iter()
        .filter_map(|a| a.split_once('='))
        .filter(|(_, v)| !v.is_empty())
        .collect();
    let known = ["TEXT", "STEP", "OF", "DAYS", "AGAIN"];
    let of = |name: &str| said.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
    let again = of("AGAIN").map(day::named);
    let days = of("DAYS").map(str::parse::<i64>);
    if args
        .iter()
        .any(|a| a.split_once('=').is_none_or(|(n, _)| !known.contains(&n)))
        || again == Some(None)
        || days.as_ref().is_some_and(Result::is_err)
        || of("OF").is_some_and(|k| k != "tail")
    {
        return reply(Err((USAGE.to_owned(), 2)));
    }
    let steps = match gathered(place, now, again.flatten()) {
        Ok(steps) => steps,
        Err(e) => return reply(Err((format!("step-times: {e}\n"), 1))),
    };
    reply(match (of("STEP"), days, of("TEXT")) {
        (Some(step), _, _) => page::one(&steps, step, of("OF").is_some()).map_err(|e| (e, 1)),
        (_, Some(Ok(days)), _) => Ok(page::moves(&steps, days)),
        (_, _, Some(_)) => Ok(page::text(&steps, place)),
        _ => Ok(page::table(&steps, place)),
    })
}

fn reply(said: Result<String, (String, i32)>) -> Reply {
    let (stdout, stderr, code) = match said {
        Ok(out) => (out, String::new(), 0),
        Err((why, code)) => (String::new(), why, code),
    };
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The days kept, those since the last added first, and what stands out in them.
//
// # Errors
// The settings could not be read, or the days not be written.
pub fn gathered(place: &Place<'_>, now: f64, again: Option<i64>) -> Result<Steps, String> {
    let (set, instead) = Settings::read_or_of(&place.tree, page::branch(), place.git)?;
    let today = day::number(now);
    let (all, mut left) = kept(place, &set, today, again)?;
    let (mut estimates, faults) = settings::estimates(&place.tree, &set);
    left.extend(instead);
    left.extend(faults);
    let mut rows: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    for r in all {
        rows.entry(r.step.clone()).or_default().push(r);
    }
    // what a guard was estimated to take holds for each event it is told by
    for step in rows.keys().filter(|s| s.starts_with("hook:")) {
        let guard = step.rsplit_once(':').and_then(|(g, _)| estimates.get(g));
        if let Some(e) = guard.cloned() {
            estimates.entry(step.clone()).or_insert(e);
        }
    }
    let answers = answered(&lane_dir(&place.common).join(&set.answers));
    let told = rows.iter().map(|(step, rows)| {
        let days = answers.get(step).map_or(&[][..], Vec::as_slice);
        (
            step.clone(),
            flags::told(rows, estimates.get(step), days, &set),
        )
    });
    let told = told.collect();
    Ok(Steps {
        set,
        estimates,
        rows,
        told,
        day: today - 1,
        left,
    })
}

// Every line kept, the days up to `today` that have none added; those from `again` on are read anew. A day already kept is asked of no log.
fn kept(
    place: &Place<'_>,
    set: &Settings,
    today: i64,
    again: Option<i64>,
) -> Result<(Vec<Row>, Vec<String>), String> {
    let dir = lane_dir(&place.common);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let lock = karo_os::tool::flock_within(&dir.join(LOCK), LOCK_S);
    let busy = "another call has been adding the days for two minutes: ask again";
    let _held = lock.ok().flatten().ok_or(busy)?;
    let at = dir.join(ROWS);
    let text = std::fs::read_to_string(&at).unwrap_or_default();
    let mut rows: Vec<Row> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let first = today - set.fill_days;
    if let Some(day) = again {
        // what the logs are not read back to stays as it was
        rows.retain(|r| day::named(&r.day).is_some_and(|d| d < day.max(first)));
    }
    let last = rows.iter().filter_map(|r| day::named(&r.day)).max();
    let from = last.map_or(first, |d| (d + 1).max(first));
    if from >= today {
        return Ok((rows, Vec::new()));
    }
    let span = (day::begins(from), day::begins(today));
    let read = read::runs(&place.common, &place.hooks, set, span);
    let load = machine_load::minutes(&place.common, (span.0 - day::DAY_S, span.1));
    rows.extend(day::rows(&read.runs, &load, set));
    rows.extend(day::counted_rows(&read.counted, &load, set));
    let lines: Vec<String> = rows
        .iter()
        .filter_map(|r| serde_json::to_string(r).ok())
        .collect();
    let new = at.with_extension("new");
    let written = std::fs::File::create(&new).and_then(|mut f| writeln!(f, "{}", lines.join("\n")));
    written
        .and_then(|()| std::fs::rename(&new, &at))
        .map_err(|e| format!("{}: {e}", at.display()))?;
    Ok((rows, read.left))
}

// The days on which a step was found to be rightly slower, by the rows of `file`.
fn answered(file: &Path) -> BTreeMap<String, Vec<i64>> {
    let mut out: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for l in std::fs::read_to_string(file).unwrap_or_default().lines() {
        let v: Value = serde_json::from_str(l).unwrap_or_default();
        let at = v["run"]
            .as_str()
            .and_then(karo_os::iso::parse)
            .map(day::number);
        for step in v["nothing"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            out.entry(step.to_owned()).or_default().extend(at);
        }
    }
    out.values_mut().for_each(|days| days.sort_unstable());
    out
}

#[cfg(test)]
mod tests;

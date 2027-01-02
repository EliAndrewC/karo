// What the status line said of the queued tasks, kept: a row each time it changes, written by whoever makes the line, since the line's own
// file holds the last one alone. A row stands until the next, for the line stays on the screen while none is made.
//
// A row says the count as the line's words give it and the tasks that made it up. The tasks a hold stands on are read from the
// holds' own records (`make pool-hold`, [`other_hold`]) and not from the count, so that a hold the count misses is seen.

use std::path::{Path, PathBuf};

use karo_lane::pool_hold;
use karo_queue::builder_queue::policy::{count, other_hold};
use serde::{Deserialize, Serialize};

use super::said::Said;

// The log's name in the lane's directory.
const FILE: &str = "queued-shown.jsonl";

// The counted tasks held by what [`other_hold`] reads, under the first line of the count they were looked for at.
const OTHER: &str = "karo-cache/queued-held";

// The log is swept once it is larger than this, in bytes, of its rows older than [`KEPT_S`]. Each a GUESS, a knob: complaints are judged
// over a day or a week, and a row is some 200 bytes.
// PROCESS: GUESS
const LARGE: u64 = 1024 * 1024;
// PROCESS: GUESS
const KEPT_S: f64 = 14.0 * 86_400.0;

// What stood on the line from `utc` on.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Row {
    pub utc: String,
    // the number of queued tasks the line shows ([`super::said`]); none where it gives no such number
    pub shown: Option<usize>,
    // the tasks counted, as `standalone S12`
    pub tasks: Vec<String>,
    // those of them that a hold stood on
    pub held: Vec<String>,
    pub paused: bool,
    // the line, kept where the tasks named do not cover all it says of waiting ones, so that the stretch can be judged again; a row from
    // before S3814 holds the words on the builders, and only where tasks were counted and no number was shown
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub said: String,
}

fn file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join(FILE)
}

// The rows kept under `common`, in their order.
pub fn rows(common: &Path) -> Vec<Row> {
    let text = std::fs::read_to_string(file(common)).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// Those of the counted `tasks` that [`other_hold`] finds held. They are looked for once each time the count is made and kept beside it: the line is
// made every few seconds, and each look reads the tasks' files and starts the project's own program.
fn other_held(common: &Path, tasks: &[String]) -> Vec<String> {
    let count = std::fs::read_to_string(common.join(count::FILE)).unwrap_or_default();
    let made = count.lines().next().unwrap_or_default();
    let file = common.join(OTHER);
    let kept = std::fs::read_to_string(&file).unwrap_or_default();
    if let Some((_, names)) = kept.split_once('\n').filter(|(of, _)| *of == made) {
        return names.lines().map(str::to_owned).collect();
    }
    let clone = karo_lane_facts::knobs::clone_of(common);
    let _memo = karo_queue::builder_queue::memo::Scope::begin();
    let held = tasks.iter().filter(|t| other_hold::of(&clone, t).is_some());
    let held: Vec<String> = held.cloned().collect();
    // one that cannot be written is looked for again at the next line
    let _ = karo_os::file_swap::put(&file, format!("{made}\n{}", held.join("\n")).as_bytes());
    held
}

// The row of the line `line`, just made at `now`, added under `common` where it says something else than the last. A log that cannot be
// written is no fault of the line's.
pub fn keep(common: &Path, line: &str, now: f64) {
    let mut tasks = count::names(common);
    let Said { shown, unplaced } = super::said::read(line, tasks.len());
    let covered = unplaced.is_empty() && shown.map_or(tasks.is_empty(), |n| n <= tasks.len());
    tasks.sort();
    let holds = pool_hold::read(common);
    let other = other_held(common, &tasks);
    let holding = |t: &&String| pool_hold::holding(&holds, t).is_some() || other.contains(t);
    let mut row = Row {
        utc: String::new(),
        shown,
        held: tasks.iter().filter(holding).cloned().collect(),
        paused: pool_hold::paused(common).is_some(),
        said: if covered {
            String::new()
        } else {
            line.to_owned()
        },
        tasks,
    };
    let mut all = rows(common);
    if let Some(last) = all.last() {
        row.utc.clone_from(&last.utc);
        if *last == row {
            return;
        }
    }
    row.utc = crate::passed_over::utc(now);
    all.push(row);
    let path = file(common);
    let large = std::fs::metadata(&path).is_ok_and(|m| m.len() > LARGE);
    if large {
        all.retain(|r| karo_os::iso::epoch(&r.utc) > now - KEPT_S);
    }
    let from = if large { 0 } else { all.len() - 1 };
    let text: String = all[from..]
        .iter()
        .filter_map(|r| serde_json::to_string(r).ok())
        .map(|l| l + "\n")
        .collect();
    let _ = if large {
        karo_os::file_swap::put(&path, text.as_bytes())
    } else {
        append(&path, &text)
    };
}

fn append(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    log.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests;

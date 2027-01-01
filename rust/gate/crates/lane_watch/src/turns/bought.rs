// PROCESS: COORDINATOR_KEPT_AWAKE.woken_only_to_act
//
// What a day's reading bought, and how long the GM waited for the session: the tokens it read for each task closed that day (RN-069), and
// the waits of the messages they sent while it worked ([`super::waits`]).
//
// A task is closed when its work is handed in, by the `done` lines of the pool's log. The usage log holds a task found built already, and so
// withdrawn, in the same form as one that was done. The moves of the task files in git say something else: on 2026-12-27 and 12-29 more
// than half of them were tasks withdrawn together, or moved to another project.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::bundle::thousands;
use karo_lane::lane_log::kept::pool_lines;
use serde_json::Value;

use super::{lately, local, waits, Day};

// How many tasks were closed on each local day, each once, on the day it was first handed in. A bundle's line names a task of another
// feature with its number (`490:T94` in one of 496), which is that feature's own task. A repair (`r692`) is no task.
fn closed(common: &Path, day: &Day) -> Result<HashMap<String, u64>, String> {
    let (mut seen, mut hours, mut by) = (BTreeSet::new(), HashMap::new(), HashMap::new());
    for r in pool_lines(common, &["\"done\""]) {
        let (Some("done"), Some(hour), Some((feature, tasks))) = (
            r["event"].as_str(),
            r["utc"].as_str().and_then(|t| t.get(..13)),
            r["detail"].as_str().and_then(|d| d.split_once(' ')),
        ) else {
            continue;
        };
        for task in tasks.split(',') {
            let (of, id) = task.split_once(':').unwrap_or((feature, task));
            if !id.starts_with('r') && seen.insert(format!("{of} {id}")) {
                *by.entry(local(&mut hours, hour, day)?).or_insert(0) += 1;
            }
        }
    }
    Ok(by)
}

// The last `last` days of the counts `state`, a row a day; nothing where no day is counted.
//
// # Errors
// A time of the pool's log that `day` does not read.
pub(super) fn table(
    state: &Value,
    last: usize,
    common: &Path,
    day: &Day,
) -> Result<String, String> {
    let days = lately(state, last);
    if days.is_empty() {
        return Ok(String::new());
    }
    let closed = closed(common, day)?;
    let mut out = format!(
        "\nthe tokens the session read for each task closed that day, and how long the GM's messages, sent while it worked, stood queued\n\
         {:<10}  {:>12}  {:>13}  {:>8}  {:>8}  {:>9}\n",
        "day", "tasks closed", "tokens a task", "messages", "median s", "longest s"
    );
    for (name, d) in days {
        let tasks = closed.get(name).copied().unwrap_or(0);
        let read = d["tokens"].as_u64().unwrap_or(0);
        let each = read.checked_div(tasks).map_or("-".to_owned(), |n| {
            thousands(usize::try_from(n).unwrap_or(usize::MAX))
        });
        let (n, median, longest) = waits::of_day(&d["waits"])
            .map_or((0, "-".to_owned(), "-".to_owned()), |(n, m, l)| {
                (n, format!("{m:.1}"), format!("{l:.1}"))
            });
        let _ = writeln!(
            out,
            "{name:<10}  {tasks:>12}  {each:>13}  {n:>8}  {median:>8}  {longest:>9}"
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests;

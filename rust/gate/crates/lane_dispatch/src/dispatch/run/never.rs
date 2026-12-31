// A TASK THAT CAN NEVER START, SAID AT ONCE (S3306): a task whose `waits-on` names nothing that exists waits for ever, and the ranking
// holds it as it holds any wait. Each sweep looks, and writes a waking `owed` line, which the desk takes, once for each set of them:
// under a run list, designated work or neither.

use std::path::Path;

use karo_records::features::lookup::{dead_waits, Dead};
use serde_json::json;
use serde_json::Value;

use super::WHY;
use crate::{log, moves};

// The move the line is logged with.
pub const NEVER: &str = "run-never";

fn joined(dead: &[Dead]) -> String {
    let each: Vec<String> = dead.iter().map(Dead::said).collect();
    each.join("; ")
}

// The faults of the tree `clone` as another line opens with them, "" with none.
pub(super) fn first(clone: &Path) -> String {
    let dead = dead_waits(clone);
    if dead.is_empty() {
        String::new()
    } else {
        format!("{} - and ", joined(&dead))
    }
}

// The line and its move at `now`, where the set of dead waits is not the one last said; the lines written.
#[must_use]
pub fn said(common: &Path, now: &str) -> Vec<Value> {
    let dead = dead_waits(&crate::git::pool_tree(common));
    let set: Vec<String> = dead
        .iter()
        .map(|d| format!("{} {}", d.task, d.on))
        .collect();
    let lines = log::read(common);
    let last = lines
        .iter()
        .rev()
        .find(|l| l["event"] == moves::MOVE && l["move"] == NEVER);
    if last.map_or(set.is_empty(), |l| l["waits"] == json!(set)) {
        return Vec::new();
    }
    let mv = json!({"move": NEVER, "waits": set});
    if set.is_empty() {
        // written so that the same set, come again, is said again
        return Vec::from_iter(log::written(common, now, moves::MOVE, &mv));
    }
    let line = format!("lane: {}", joined(&dead));
    super::said(common, now, &json!({"why": WHY, "line": line}), &mv)
}

#[cfg(test)]
mod tests;

// THE COVERAGE RUNS OF EACH TASK (538 T29): the coverage step logs every run with its task (`cover-runs.jsonl`, 538 T27), and this counts
// them, so that the report names a task that took more than a piece of coverage work owes: one run with all tests written, one after the
// mends, one to confirm. Nothing counted them, and a task of 19 runs passed unseen until its transcript was read. A run refused built
// nothing and is not counted.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests

use std::collections::HashMap;
use std::path::Path;

use serde_json::{json, Value};

use super::super::super::read::number;
use super::Whole;

// PROCESS: GUESS
pub(super) const OWED: usize = 3;

// The runs that built something, by task.
pub(super) struct Covers(HashMap<String, usize>);

// A task as the log and the report each name it, `<feature> <task>[,<task>]`, in one spelling.
fn spelled(task: &str) -> String {
    let (feature, ids) = task.split_once(' ').unwrap_or((task, ""));
    format!("{} {ids}", number(feature))
}

impl Covers {
    pub(super) fn read(common: &Path) -> Self {
        let log = common.join("karo-events").join("cover-runs.jsonl");
        let mut runs = HashMap::new();
        for line in std::fs::read_to_string(log).unwrap_or_default().lines() {
            let row: Value = serde_json::from_str(line).unwrap_or_default();
            let task = row["task"].as_str().unwrap_or_default();
            if !task.is_empty() && row["refused"] != true {
                *runs.entry(spelled(task)).or_default() += 1;
            }
        }
        Self(runs)
    }

    // The runs of the task `key`, where they are more than it owes.
    pub(super) fn over(&self, key: &str) -> Option<usize> {
        let runs = self.0.get(&spelled(key)).copied();
        runs.filter(|n| *n > OWED)
    }
}

// Every task told that is over, for the page: the four told whole are not all of them.
pub(super) fn told(all: &[Whole]) -> Value {
    let over = all.iter().filter_map(|w| {
        let runs = w.covers?;
        Some(json!({"name": w.name, "runs": runs}))
    });
    over.collect()
}

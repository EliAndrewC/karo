// Whether a review that ruled BLOCKED still holds a task whose section says small change. The hand-in, the tick and `make decide` ask it here
// alone: each read it for itself once, and `make decide` said that no review was owed where the hand-in asked one (S3603).
//
// A review of several tasks at once gives every block it read its one verdict, whichever task its faults name. Such a verdict holds a small
// change only where a fault names its task. A fault that names none of the tasks read holds them all, since nothing says whose it is.
//
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed

use std::collections::BTreeSet;
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{Map, Value};

use super::super::sections::{heading_text, leading_tasks, re, section_blocks, TASK_ID};
use super::{reviewed_blocks, section_clear, text_of};

// The record's field of the reviews' rounds, read of it as it is written (`status::kept`).
const ROUNDS: &str = "block_reviews";

// A range of tasks, as a fault of the plan's own tables names them (`T25 to T29 have no row`): it names none of them by itself.
static RANGE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b[ST]\d+[a-z]?(?:\s+(?:to|through)\s+|-)[ST]\d+[a-z]?\b"));

// The tasks that the headings `keys` open with.
fn tasks_of<'k>(keys: impl Iterator<Item = &'k str>) -> BTreeSet<String> {
    let titles: Vec<String> = keys.map(heading_text).collect();
    let leads = titles.iter().flat_map(|t| leading_tasks(t));
    leads.map(str::to_owned).collect()
}

// Whether the faults among `decisions`, a BLOCKED review's of the tasks `read`, hold one of `own`.
fn faults_hold(decisions: &Value, read: &BTreeSet<String>, own: &BTreeSet<String>) -> bool {
    let decisions = decisions.as_array().map_or(&[][..], Vec::as_slice);
    let mut faults = decisions
        .iter()
        .filter(|d| text_of(d, "ruling") == Some("NOT LEGITIMATE"))
        .peekable();
    // a verdict whose faults are not recorded holds all it read, as does one on these tasks alone
    faults.peek().is_none()
        || read.is_subset(own)
        || faults.any(|d| {
            let words = ["id", "summary", "why"].map(|k| text_of(d, k).unwrap_or(""));
            let words = words.join("\n");
            let words = RANGE.replace_all(&words, "");
            let ids = TASK_ID.find_iter(&words).map_while(Result::ok);
            let named: BTreeSet<&str> = ids
                .map(|m| m.as_str())
                .filter(|t| read.contains(*t))
                .collect();
            named.is_empty() || named.iter().any(|t| own.contains(*t))
        })
}

// Whether the verdict BLOCKED that `entry` records on the block `key` holds one of `own`. An entry that names who declared it came of a
// review of blocks, whose faults stand in its row of `rounds`; one that names nobody, of the whole plan's, whose faults the record itself holds.
fn holds(
    (review, rounds): (&Value, &dyn Fn() -> Rc<Value>),
    have: &Map<String, Value>,
    (key, entry): (&str, &Value),
    own: &BTreeSet<String>,
) -> bool {
    let blocked = |r: &Value| text_of(r, "verdict") == Some("BLOCKED");
    let keys = |r: &Value| -> Vec<String> {
        let keys = r["blocks"].as_array().into_iter().flatten();
        keys.filter_map(|k| k.as_str().map(str::to_owned)).collect()
    };
    if entry.get("declared").is_none() {
        let read = tasks_of(have.keys().map(String::as_str));
        return !blocked(review) || faults_hold(&review["decisions"], &read, own);
    }
    let rounds = rounds();
    let rows = rounds[ROUNDS].as_array().into_iter().flatten();
    // a row with `tasks` is a section's own review, which gives its blocks no verdict
    let mut of_blocks = rows.filter(|r| blocked(r) && r.get("tasks").is_none());
    let row = of_blocks.rfind(|r| keys(r).iter().any(|k| k == key));
    row.is_none_or(|r| {
        faults_hold(
            &r["decisions"],
            &tasks_of(keys(r).iter().map(String::as_str)),
            own,
        )
    })
}

// Why a small change of `task`, its section `section` in the feature's directory `dir`, owes a review after all, or None: the last review
// of the section ruled it BLOCKED, whatever its text says now, or one of its blocks stands BLOCKED by a review that holds it ([`holds`]).
#[must_use]
pub fn small_blocked(dir: &Path, task: &str, section: &str) -> Option<String> {
    let review = super::super::once::record(dir);
    // 5 MB of the standalone tasks' record, so parsed only for a block that stands BLOCKED
    let rounds = || super::super::once::written_of(dir, &[(ROUNDS, None)]);
    let have = reviewed_blocks(&review);
    let keys: Vec<String> = section_blocks(section).map(|(k, ..)| k).collect();
    let mut own = tasks_of(keys.iter().map(String::as_str));
    own.insert(task.to_owned());
    let blocked = |e: &Value| text_of(e, "verdict") == Some("BLOCKED");
    // a section's own BLOCKED review gives its blocks no verdict, so it is read where it stands, until their own review clears them
    let alone = blocked(&review["tasks"][task]) && !section_clear(&review, section, None);
    let found = keys.iter().filter_map(|k| Some((k.as_str(), have.get(k)?)));
    let mut found = found.filter(|(_, e)| blocked(e));
    (alone || found.any(|at| holds((&review, &rounds), &have, at, &own))).then(|| {
        format!("{task}'s section says small change, but its plan review ruled BLOCKED, and a fault found is answered whatever the size")
    })
}

#[cfg(test)]
mod tests;

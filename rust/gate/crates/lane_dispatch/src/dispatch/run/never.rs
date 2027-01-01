// A TASK THAT CAN NEVER START, SAID AT ONCE (S3306): a task whose `waits-on` names nothing that exists waits for ever, and the ranking
// holds it as it holds any wait. Each sweep looks, and writes a waking `owed` line, which the desk takes, once for each set of them:
// under a run list, designated work or neither.
//
// TASKS THAT WAIT ON EACH OTHER are as stuck, and are told by the same sweep, each round once (S3706). A round is refused where it is
// written, which reads one writer's tree: two halves written apart meet on `staging` with nobody told, and a hold of `make pool-hold
// ON=F<n>` or a stopped builder's report (`until <task> lands`) is in no task file.
// PROCESS: POOL_TREES_KEPT_BUSY.unread_wait_refused

use std::path::Path;

use karo_lane::pool_hold::{self, on};
use karo_queue::builder_queue::policy::awaits::held_until;
use karo_queue::builder_queue::policy::early;
use karo_records::features::lookup::{dead_waits, standing_rounds, Dead, Round};
use serde_json::json;
use serde_json::Value;

use super::WHY;
use crate::{log, moves};

// The move the line is logged with.
pub const NEVER: &str = "run-never";
// The move a round is logged with.
pub const ROUND: &str = "run-round";

// The task or whole feature a hold or a report names (`468 T108`, `standalone-tasks S12`, `468`), as a `waits-on` words it; none for a
// lane repair.
fn word(name: &str) -> Option<String> {
    let digits = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
    match name.split_once(' ') {
        Some((_, id)) if id.starts_with('S') => Some(id.to_owned()),
        Some((key, id)) => Some(format!("F{key}.{id}")),
        None if digits(name) => Some(format!("F{name}")),
        None => name.starts_with('S').then(|| name.to_owned()),
    }
}

// The waits no task file holds, each with who waits: of each hold on a feature's close, and of each builder that stopped till a task
// lands.
fn unfiled(common: &Path, clone: &Path, now: f64) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    for h in pool_hold::read(common) {
        let features = h.on.iter().filter_map(|w| match on::read(w) {
            Some(on::Cond::Feature(n)) => Some(format!("F{n}")),
            _ => None,
        });
        out.extend(word(&h.name).map(|who| (who, features.collect())));
    }
    for e in early::standing(common, clone, now) {
        let key = e.name.split_once(' ').map_or("", |(key, _)| key);
        let on = held_until(key, &e.why);
        let on = on.iter().filter_map(|t| word(t)).collect();
        out.extend(word(&e.name).map(|who| (who, on)));
    }
    out
}

// The line and its move at `now` for each round that stands and was not in the set last logged; the lines written.
fn rounds_said(common: &Path, clone: &Path, now: &str) -> Vec<Value> {
    let at = karo_os::iso::parse(now).unwrap_or_default();
    let rounds = standing_rounds(clone, &unfiled(common, clone, at));
    let set: Vec<String> = rounds.iter().map(|r| r.tasks.join(" ")).collect();
    let lines = log::read(common);
    let last = lines
        .iter()
        .rev()
        .find(|l| l["event"] == moves::MOVE && l["move"] == ROUND);
    if last.map_or(set.is_empty(), |l| l["rounds"] == json!(set)) {
        return Vec::new();
    }
    let told = |r: &&Round| {
        let key = json!(r.tasks.join(" "));
        last.and_then(|l| l["rounds"].as_array())
            .is_some_and(|a| a.contains(&key))
    };
    let new: Vec<&str> = rounds
        .iter()
        .filter(|r| !told(r))
        .map(|r| r.said.as_str())
        .collect();
    let mv = json!({"move": ROUND, "rounds": set});
    if new.is_empty() {
        // written so that a round gone and come again is said again
        return Vec::from_iter(log::written(common, now, moves::MOVE, &mv));
    }
    let line = format!(
        "lane: tasks wait on each other, so none of them can start: {} - break one wait of each round: its waits-on in the task's file, or make pool-hold CLEAR=1 TASKS= for a hold or a stopped builder's report",
        new.join("; ")
    );
    super::said(common, now, &json!({"why": WHY, "line": line}), &mv)
}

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

// The lines and their moves at `now` for the dead waits and the rounds not yet said; the lines written.
#[must_use]
pub fn said(common: &Path, now: &str) -> Vec<Value> {
    let clone = crate::git::pool_tree(common);
    let mut made = dead_said(common, &clone, now);
    made.extend(rounds_said(common, &clone, now));
    made
}

// The line and its move, where the set of dead waits is not the one last said.
fn dead_said(common: &Path, clone: &Path, now: &str) -> Vec<Value> {
    let dead = dead_waits(clone);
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

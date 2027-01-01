// PROCESS: `POOL_TREES_KEPT_BUSY.out_of_work_checked`
// OUT OF WORK, SAID TO THE SESSION ONCE WITH THE CHECK IT OWES: no builder is at work, no queued task can start and promotion is empty; or
// some builders' places stand empty and nothing in the queue can start for them. The line names the checklist
// (`docs/process/question-lists/out-of-work.md`), which has the session hold each goal of the GM's against what was done. On 2026-12-31 the
// work stopped for a wait that could never end: the line that it ran short was news for the GM, named no check, and nobody looked for ten
// hours.
//
// [`OUT`] moves keep how it stands. [`ALL`] is said again only after a builder has been at work since, which [`BEGUN`] keeps with no line.
// [`PART`] is said once, and again only after the work ran out whole and every place was filled since ([`NONE`]): said after each filling, it
// would have woken the session 12 times from 04:52Z to 15:25Z on 2026-12-31. A promotion alone is no new work, and changes nothing kept.
//
// WHOEVER STARTS THE BUILDERS: the runner sweeps at either setting of `run-dispatch`, and at `session` it only asks ([`by_session`]). There
// nobody reads the ends of the builders it started before the setting moved, and no sweep briefs a stopped task again. So a held tree
// with no builder in it counts for nothing ([`manned`]), and a stopped task the session can brief again is work that can start.
//
// The notices that work runs short ([`super::short`], [`super::dry`]) are for the GM. While a check is owed they wait for its answer, and end
// with it; where none is, as while a task can start or every place is filled, they go at once ([`check`]).

use std::path::Path;
use std::time::SystemTime;

use karo_gate_task_brief::pool_hold::goals::{self, PAGE};
use karo_lane::lane_wake::Reading;
use karo_queue::builder_queue::{builders, policy};
use karo_queue::handout::idle::stopped;
use karo_text::builder_pool::Tree;
use serde_json::{json, Value};

use super::several::NO_PICK;
use super::{dry, places, DISPATCHED, WHY};
use crate::{log, moves};

// The move, its field `at` one of the four below.
pub const OUT: &str = "run-out";
const ALL: &str = "all";
const PART: &str = "part";
const BEGUN: &str = "begun";
const NONE: &str = "none";

// How the line opens, by which the watchdog takes it past the desk to the session.
pub const OPENS: &str = "lane: out of work";

// The line and its move at `now`, or the move alone, where it stands otherwise than last kept; the sweep picked no more for `why`, with
// `open` places open at its last pick; `keyed` as `crate::offer::runner_pause` takes it.
pub(super) fn said(
    common: &Path,
    now: &str,
    (why, open): (&str, usize),
    keyed: bool,
) -> Vec<Value> {
    // a sweep that stopped for want of memory, or by its bound, has not looked for work
    if why != NO_PICK || crate::offer::runner_pause(common, keyed).is_some() {
        return Vec::new();
    }
    let lines = log::read(common);
    let last = lines.iter().rev().find(|l| l["move"] == OUT);
    let last = last.and_then(|l| l["at"].as_str()).unwrap_or(NONE);
    let trees = karo_text::builder_pool::read(common);
    let read = Reading::new(common.to_path_buf());
    let (busy, filled) = at_work(common, &trees, &lines);
    let clone = crate::git::pool_tree(common);
    let quiet = |at: &str| {
        let mv = json!({"move": OUT, "at": at});
        Vec::from_iter(log::written(common, now, moves::MOVE, &mv))
    };
    if open == 0 {
        // every place filled at the last pick
        return if busy && [ALL, BEGUN].contains(&last) {
            quiet(NONE)
        } else {
            Vec::new()
        };
    }
    if last == ALL {
        // work has started since: the next end of it is said anew
        return if busy { quiet(BEGUN) } else { Vec::new() };
    }
    if (busy && last != NONE)
        || (!busy && promoting(common))
        || !crate::offer::rust_room(common, &trees)
        || dry::startable(&policy::kept::ranked(&clone, &read), &clone, common, 0) > 0
        || unbriefed(common)
    {
        return Vec::new();
    }
    let (at, how) = if busy {
        let of = builders(Some(&clone));
        let empty = open.min(of.saturating_sub(filled));
        let how = format!(
            " in part - {empty} of {of} builders' places stand empty and no queued task can start"
        );
        (PART, how)
    } else {
        let how = " - no builder is at work, no queued task can start and promotion is empty";
        (ALL, how.to_owned())
    };
    let line = format!("{OPENS}{how}. Hold each goal the GM set against what was done, by {PAGE} (make goals prints what a program can tell); make goals ANSWER= writes down what you found and prints what to tell the GM. Said once");
    let owed = json!({"why": WHY, "line": line});
    super::said(common, now, &owed, &json!({"move": OUT, "at": at}))
}

// [`said`] where the session starts the builders, `keyed` as there; nothing while the lane is wound down.
pub(super) fn by_session(common: &Path, now: &str, keyed: bool) -> Vec<Value> {
    if karo_lane::lane_hold::winding(common).is_some() {
        return Vec::new();
    }
    let _one = policy::sweep::Sweep::begin();
    let trees = karo_text::builder_pool::read(common);
    // a clone with no pool has no builder's place, as [`places::open`] reads it
    if karo_queue::builder_queue::poolless(common, &trees) {
        return Vec::new();
    }
    let (_, filled) = at_work(common, &trees, &[]);
    let of = builders(Some(&crate::git::pool_tree(common)));
    said(common, now, (NO_PICK, of.saturating_sub(filled)), keyed)
}

// The trees of `trees` less the held ones with no builder in them.
fn manned(common: &Path, trees: &[Tree]) -> Vec<Tree> {
    let left = stopped::empty(common, &crate::dispatch::proc(), SystemTime::now());
    let gone = |t: &&Tree| left.iter().any(|s| s.tree.tree == t.tree);
    trees.iter().filter(|t| !gone(t)).cloned().collect()
}

// Whether a stopped task waits for the session to brief it again; the runner's own are counted as at work.
fn unbriefed(common: &Path) -> bool {
    !karo_lane::tiers::run_dispatches(common)
        && stopped::stopped(common, &crate::dispatch::proc(), SystemTime::now())
            .iter()
            .any(|s| !s.over())
}

// Whether promotion has something: a hand-in waiting, a batch open or a repair owed.
fn promoting(common: &Path) -> bool {
    let lines = log::read(common);
    crate::log::batches(&lines)
        .iter()
        .any(crate::log::Batch::open)
        || !karo_queue::builder_queue::repairs::open(common).is_empty()
        || !karo_gate_lane_base::waiting::waiting_on(common).is_empty()
}

// How the check of the goals stands for a notice that work runs short.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Check {
    // Asked and not answered, or sure to be asked by a coming sweep: the notice waits.
    Owed,
    // Answered, with no builder started since: the notice ends with this.
    Found(String),
    // None is owed, as where some task can start or every place is filled: the notice goes at once.
    Free,
}

// How it stands under `common`, by the ranking `r` of `clone`.
pub(super) fn check(common: &Path, clone: &Path, r: &policy::Ranking) -> Check {
    let lines = log::read(common);
    let last = lines.iter().rev().find(|l| l["move"] == OUT);
    let at = last.and_then(|l| l["at"].as_str()).unwrap_or(NONE);
    let utc = |l: Option<&Value>| {
        l.and_then(|l| l["utc"].as_str())
            .unwrap_or_default()
            .to_owned()
    };
    if [ALL, PART].contains(&at) {
        let goals = goals::read(common);
        if goals.checked < utc(last) {
            return Check::Owed;
        }
        let begun = utc(lines.iter().rev().find(|l| l["move"] == DISPATCHED));
        if goals.checked >= begun {
            return Check::Found(goals.result());
        }
    }
    let trees = karo_text::builder_pool::read(common);
    let (busy, _) = at_work(common, &trees, &lines);
    // by the count the sweep takes, so that no notice waits for a question no sweep asks
    let coming = if busy { at == NONE } else { at != ALL };
    if coming && places::open(common) > 0 && dry::startable(r, clone, common, 0) == 0 {
        Check::Owed
    } else {
        Check::Free
    }
}

// Whether a builder is at work, and how many of the builders' places are filled; one just started, its tree not yet read as worked, is at
// work by the log `lines`. Where the session starts them, the trees alone tell it ([`manned`]).
fn at_work(common: &Path, trees: &[Tree], lines: &[Value]) -> (bool, usize) {
    let read = Reading::new(common.to_path_buf());
    let light = |trees: &[Tree]| trees.iter().any(|t| t.light() && !t.free());
    if !karo_lane::tiers::run_dispatches(common) {
        let trees = manned(common, trees);
        let filled = karo_queue::builder_queue::at_work(&read, &trees);
        return (filled > 0 || light(&trees), filled);
    }
    let filled = places::filled(&read, trees);
    (
        filled > 0 || light(trees) || !super::open(lines).is_empty(),
        filled,
    )
}

#[cfg(test)]
mod tests;

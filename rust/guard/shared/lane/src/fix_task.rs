// Whether an open tooling fix holds a tick. A fix the round arbiter recommends holds every tick of its ruling's feature until it is made,
// so that it is not lost. While its own task is being worked (a builder's tree holds it, or `make prioritize` put it first) it cannot be
// lost, and its feature cannot close without it; it then holds only the ticks of the ruling's task and of the fix's own, and the feature's
// closing. To hold the rest would keep finished work waiting for nothing. The tick
// (`rust/gate/crates/reviews/src/reviews/closing/landing.rs`) and the builders' queue
// (`rust/guard/shared/queue/src/builder_queue/repairs/set_aside.rs`) share this one reading, so the queue offers the work whose tick the
// fix does not refuse.
//
// A fix's task is the open one that its pending row names, or whose line cites its ruling (`checks::arbiter::cited`). An open box is asked
// for because the priority keeps a name long after its task is ticked: a task ticked without settling the fix has lost it, and the whole
// feature is held again.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use karo_check_rounds::checks::arbiter::{cited, ruled_tasks};
use karo_records::features::lookup::{self, At, Feature, Which};
use karo_records::features::moved::{self, resolve_by, Move};
use karo_records::features::tasks::{all_text_at, id_key, line_id, open_text};
use karo_text::names::STANDALONE;

use crate::pool_hold::run;

// A task: its feature's key and its id.
pub type Named = (String, String);

// A fix open in a feature: where the tasks are read (a tick's own tree, or the revision a pick goes by), the feature's number, its rulings'
// rows and the ruling's trigger.
#[derive(Clone, Copy)]
pub struct Fix<'a> {
    pub at: At<'a>,
    pub home: &'a str,
    pub rows: &'a str,
    pub trigger: &'a str,
}

impl Fix<'_> {
    // Whether the task line `line` cites the ruling: its task builds the fix.
    fn cited_by(&self, line: &str) -> bool {
        cited(line).iter().any(|c| c == self.trigger)
    }
}

// Feature `feature`'s open task lines as `at` holds them, by [`id_key`]; none where it names no one feature.
fn open_lines(at: At, feature: &str) -> BTreeMap<String, String> {
    lookup::feature(at, feature).map_or_else(|_| BTreeMap::new(), |f| lines_of(at, &f))
}

// The open task lines of the feature `f`, by [`id_key`].
fn lines_of(at: At, f: &Feature) -> BTreeMap<String, String> {
    let text = match at {
        At::Tree(root) => open_text(&root.join(&f.path)).unwrap_or_default(),
        At::Rev(dir, rev) => all_text_at(dir, rev, &f.name),
    };
    text.lines()
        .filter(|l| l.starts_with("- [ ] "))
        .filter_map(|l| Some((id_key(line_id(l)?), l.to_owned())))
        .collect()
}

// The map of moved tasks that goes with the tasks read at `at`: the tree's own, or beside a revision's tasks the project's newest.
// PROCESS: TASK_TICK_BRANCH.waits_read_develop
fn moves(at: At) -> Arc<Vec<Move>> {
    match at {
        At::Tree(root) => moved::moves(root),
        At::Rev(dir, _) => moved::newest(dir),
    }
}

// A task as `moves` places it now, `feature` its number or its directory's name.
fn now(moves: &[Move], feature: &str, id: &str) -> Named {
    let (f, t) = resolve_by(moves, feature.split('-').next().unwrap_or_default(), id);
    (f, id_key(&t))
}

// The tasks the builders' trees hold and the prioritized ones.
fn in_hand(moves: &[Move], common: &Path) -> Vec<Named> {
    let mut out: Vec<Named> = Vec::new();
    for t in karo_text::builder_pool::read(common) {
        for held in &t.tasks {
            let (f, id) = karo_text::names::own(&t.feature, held);
            out.push(now(moves, f, id));
        }
    }
    let mut first = run::read(common).map(|r| r.priority).unwrap_or_default();
    first.extend(run::standing_priority(common));
    out.extend(
        first
            .iter()
            .filter_map(|n| n.split_once(' '))
            .map(|(f, id)| now(moves, f, id)),
    );
    out
}

// Whether the task of `fix` is being worked, as the file's opening comment says; `pending` is the task its pending row names.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
#[must_use]
pub fn worked(fix: Fix, common: &Path, pending: Option<&Named>) -> bool {
    let moves = moves(fix.at);
    let pending = pending.map(|(f, id)| now(&moves, f, id));
    let mut read: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    in_hand(&moves, common).into_iter().any(|task| {
        let lines = read
            .entry(task.0.clone())
            .or_insert_with(|| open_lines(fix.at, &task.0));
        lines
            .get(&task.1)
            .is_some_and(|line| pending.as_ref() == Some(&task) || fix.cited_by(line))
    })
}

// Whether one of `ticks`, tasks of the fix's feature, is the ruling's own or the fix's. Both are held even while the fix is worked, the
// fix's so that its hand-in carries the fix it was filed to make.
#[must_use]
pub fn concerns(fix: Fix, ticks: &[String]) -> bool {
    let ruled = ruled_tasks(&moves(fix.at), fix.home, fix.rows, fix.trigger);
    let lines = open_lines(fix.at, fix.home);
    ticks
        .iter()
        .map(|t| id_key(t))
        .any(|t| ruled.contains(&t) || lines.get(&t).is_some_and(|line| fix.cited_by(line)))
}

// The citation missing where no open task, a feature's or a standalone one, is the task of `fix`: none cites its ruling, and none is the one its pending row
// names (`pending`). Nothing a builder holds or `make prioritize` names can then count as working the fix ([`worked`]), however its task
// is written. None for a ruling that no line can cite, its trigger being no `ask:` one ([`cited`]).
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
#[must_use]
pub fn uncited(fix: Fix, pending: Option<&Named>) -> Option<String> {
    let citation = format!("({})", fix.trigger);
    if !fix.cited_by(&citation) {
        return None;
    }
    let named = pending.map(|(f, id)| now(&moves(fix.at), f, id));
    if named.is_some_and(|(f, id)| open_lines(fix.at, &f).contains_key(&id)) {
        return None;
    }
    // the standalone tasks' home last, which no listing of the features holds
    let mut homes = lookup::features(fix.at, Which::All).unwrap_or_default();
    homes.extend(lookup::feature(fix.at, STANDALONE));
    let found = homes
        .iter()
        .any(|f| lines_of(fix.at, f).values().any(|line| fix.cited_by(line)));
    (!found).then_some(citation)
}

#[cfg(test)]
mod tests;

// THE BUILDERS' PLACES A SWEEP LEFT EMPTY, SAID ON THE LANE'S LOG WITH WHY: a sweep that stopped short of the count wrote nothing, so a
// place empty for minutes read as one filled (S1815). The line wakes no one, and is written only where the number of empty places
// or the reason is no longer what the last one said, so that a sweep every few seconds writes it once.
//
// Where nothing could start, `held` names each task that overlaps one at work, or the next one of a feature ranked first, with the task and the path it shares, so that a place
// empty for an overlap is told from one empty for want of work. Under `make designate` the designated tasks alone are named. `left` counts
// what each task not begun stands on: `overlaps`, `waits` (on another task), `gm` (his go), `held` (a time, a note, its size), `refused`
// (its start failed, and it is held back for a while) or `offered` (ready, and not picked). `make ttt` tells the empty minutes by these (S3347).
//
// An offered task is not picked where its place or the task itself came free after the pick had looked, or where the walk found it built already.
// Every such task was written as refused, and the report had builders that could not be started, 48 and 54 tasks on 2027-01-01, where no start had
// failed: one place was the count's rise from 5 to 6 nine seconds into the pass, the other a builder's that ended within seconds of it (S3511).
//
// A sweep runs for most of a minute after its last pick, and a builder that hands in meanwhile frees a place no pick has looked at. "No
// task can start" is said of the places that stood open at that pick alone: said of the others too, all 31 stretches read as designated work
// run dry with nobody told, 2026-12-28 to 2026-12-31, were such places (S2725).
//
// The Rust builders' places alone: a light builder's stands empty whenever no light task is open, which is no fault.
// PROCESS: `POOL_TREES_KEPT_BUSY.empty_place_logged`

use std::collections::BTreeSet;
use std::path::Path;

use karo_lane::lane_wake::Reading;
use karo_queue::builder_queue::light::Lights;
use karo_queue::builder_queue::policy;
use karo_queue::builder_queue::policy::awaits::{awaits, Awaits};
use karo_text::builder_pool::Tree;
use serde_json::{json, Value};

use super::places;
use super::several::NO_PICK;
use crate::{log, moves};

// The move: `empty` places of `builders`, and `why`; at 0 every place is filled.
pub const PLACES: &str = "run-places";

// Why a place freed after the last pick stands empty.
pub const FREED: &str = "freed since the sweep's last pick; the next sweep picks for it";

// The move at `now` where it says something new, the sweep having begun no more starts for `why` with `open` places open at its last pick
// and the tasks `back` held back from it; the line written.
pub(super) fn said(
    common: &Path,
    now: &str,
    (why, open, back): (&str, usize, &[String]),
    keyed: bool,
) -> Vec<Value> {
    let trees = karo_text::builder_pool::read(common);
    // a clone with no pool has no builder's place, as `fix_room` reads it
    if karo_queue::builder_queue::poolless(common, &trees) {
        return Vec::new();
    }
    let builders = karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    let filled = places::filled(&Reading::new(common.to_path_buf()), &trees);
    let mut empty = builders.saturating_sub(filled);
    let freed = why == NO_PICK && open == 0;
    if why == NO_PICK && !freed {
        empty = empty.min(open);
    }
    let nothing = empty > 0 && !freed && why == NO_PICK;
    let (held, left) = if nothing {
        (overlapped(common), Some(left(common, back)))
    } else {
        (Vec::new(), None)
    };
    let why = match (empty, why) {
        (0, _) => String::new(),
        _ if freed => FREED.to_owned(),
        (_, NO_PICK) => unpicked(common, &trees, keyed),
        _ => why.trim().to_owned(),
    };
    let lines = log::read(common);
    let last = lines.iter().rev().find(|l| l["move"] == PLACES);
    let same = last.map_or(empty == 0, |l| {
        let named = l["held"].as_array().map_or(0, Vec::len);
        let as_held = named == held.len() && (named == 0 || l["held"] == json!(held));
        let as_left = left
            .as_ref()
            .map_or(l["left"].is_null(), |n| l["left"] == *n);
        l["empty"] == empty && l["why"] == why && as_held && as_left
    });
    if same {
        return Vec::new();
    }
    let mut mv = json!({"move": PLACES, "empty": empty, "builders": builders, "why": why});
    if !held.is_empty() {
        mv["held"] = json!(held);
    }
    if let Some(left) = left {
        mv["left"] = left;
    }
    Vec::from_iter(log::written(common, now, moves::MOVE, &mv))
}

// The tasks that would be handed out but for one at work they overlap, each with that task and the path: `900 T3 overlaps 900 T1's held
// tree at docs/a.md`. Read off the pass's own ranking.
fn overlapped(common: &Path) -> Vec<String> {
    let clone = crate::git::pool_tree(common);
    let ranking = policy::kept::ranked(&clone, &Reading::new(common.to_path_buf()));
    let mut out = ranking.passed;
    out.retain(|p| p.why.starts_with("overlaps "));
    if out.is_empty() {
        return Vec::new();
    }
    if let Some(set) = policy::designated::standing(&clone) {
        out.retain(|p| set.passed(std::slice::from_ref(&p.name)).is_none());
    }
    let said = |p: &policy::Passed| {
        format!(
            "{} {}",
            p.name,
            p.why.trim_end_matches(policy::held::EVIDENCE)
        )
    };
    out.iter().map(said).collect()
}

// How many tasks not begun stand on each thing that keeps them from starting, a light builder's left out: those of the run list or the
// designated work, and with neither all that the ranking offers or passes over. `back` is [`said`]'s.
fn left(common: &Path, back: &[String]) -> Value {
    let clone = crate::git::pool_tree(common);
    let ranking = policy::kept::ranked(&clone, &Reading::new(common.to_path_buf()));
    let lights = Lights::new(&clone, common);
    counted(&ranking, back, &|key, task| lights.takes(key, task))
}

// [`left`] of the ranking `ranking`, `light` saying whether a task is a light builder's.
fn counted(
    ranking: &policy::Ranking,
    back: &[String],
    light: &dyn Fn(&str, &[String]) -> bool,
) -> Value {
    let each = |key: &str, tasks: &str| -> Vec<String> {
        let ids = tasks.split(',').map(|t| format!("{key} {t}"));
        ids.collect()
    };
    let names: BTreeSet<String> = match &ranking.run {
        Some(run) => run.left.iter().cloned().collect(),
        None => {
            let work = ranking.work.iter().map(|w| &w.work);
            let offered = work.flat_map(|w| each(&w.key, &w.tasks.join(",")));
            let passed = ranking.passed.iter();
            let passed = passed.filter_map(|p| p.name.split_once(' '));
            offered
                .chain(passed.flat_map(|(key, tasks)| each(key, tasks)))
                .collect()
        }
    };
    let (mut overlaps, mut waits, mut gm, mut held) = (0, 0, 0, 0);
    let (mut refused, mut offered) = (0, 0);
    for name in names {
        let (key, id) = name.split_once(' ').unwrap_or_default();
        let key = key.to_owned();
        if light(&key, &[id.to_owned()]) {
            continue;
        }
        let Some(why) = policy::run::left_out(ranking, &name) else {
            let of = if back.contains(&name) {
                &mut refused
            } else {
                &mut offered
            };
            *of += 1;
            continue;
        };
        if why.starts_with("in flight") || why.starts_with("handed in") {
            continue;
        }
        let passed = policy::Passed { name, why };
        let of = match awaits(&key, &passed.why) {
            Awaits::Tasks(_) => &mut overlaps,
            Awaits::Landing(_) => &mut waits,
            _ if passed.why == policy::designated::LAST => &mut waits,
            _ if policy::passed::gm_held(std::slice::from_ref(&passed)) > 0 => &mut gm,
            _ => &mut held,
        };
        *of += 1;
    }
    json!({"overlaps": overlaps, "waits": waits, "gm": gm, "held": held, "refused": refused, "offered": offered})
}

// Why the walk picked nothing for an empty place of `trees`.
fn unpicked(common: &Path, trees: &[Tree], keyed: bool) -> String {
    let why = if crate::offer::runner_pause(common, keyed).is_some() {
        "the pool is paused"
    } else if !crate::offer::rust_room(common, trees) {
        "no tree is free and the pool may make none"
    } else if karo_lane::clone_refused::standing(common).is_some() {
        "every handout is refused, whatever the task (make builder-next says why)"
    } else {
        "no task can start: each ranked one waits, overlaps one at work, is at work or was refused (make builder-next names them)"
    };
    why.to_owned()
}

#[cfg(test)]
mod tests;

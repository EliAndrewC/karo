// PROCESS: POOL_TREES_KEPT_BUSY.overlap_by_decision
// THE WAY KEPT CLEAR FOR A FEATURE RANKED FIRST: a task with no rank is given no tree, a light one neither, where it overlaps a task of a
// feature whose form is `first` that can start now or as soon as work under way ends. WHY: a ranking gives a free place to the best task that
// can start, so while a ranked task waited for one tree, tasks far below it took others with the same paths, and it then waited for those.
// On 2027-01-01 two tasks of feature 536 and one of 535 stood so behind standalone ones (S3617).
//
// "AS SOON AS WORK UNDER WAY ENDS" ([`next`]) stands for "within the time the other would take", which nobody knows at the pick: of two tasks at
// work at once the one begun first ended first in half of 3,708 pairs, each holding its tree some 14 minutes. One that waits for a task not begun, a time, a hold or the GM keeps nothing clear. Neither does one
// behind a tree that itself stands still, whose end may need the very task that would be kept back ([`under_way`]).
//
// WHAT HAS A RANK OF ITS OWN goes on ([`ranked_itself`]): an owed repair, detection, blocking, a label that weighs `next`, any task of a feature
// ranked first, and a name of `make prioritize` that the GM's words put there. The other names stand there by their number, most of the designated
// work among them, and they are what was in the way. So does a task that one of a feature ranked first waits on.

use std::collections::BTreeSet;

use super::awaits::{awaits, Awaits};
use super::{
    cover, designated, early, held, passed, run, Class, Form, Ground, Passed, Policy, Ranked,
    Source, Tree, Work,
};
use crate::builder_queue::{called_out, common_of, overlap, readings, Entry};
use karo_lane::pool_hold::named;

// What follows the name of the task the way is kept clear for, by which [`awaits`] reads it back.
pub(super) const KEPT: &str = ", of a feature ranked first";

// How the reason of a task that waits on others opens, as [`super::blocked::Holds::on`] says it.
const ON: &str = "it waits on ";

// Each piece of `work` in the way of a feature that `p` ranks first taken out, and said in `said` with the task it is in the way of; `first` is
// `make prioritize`'s list.
pub(super) fn held_back(
    work: &mut Vec<Ranked>,
    (p, first): (&Policy, &[String]),
    g: &Ground,
    said: &mut Vec<Passed>,
) {
    if !p.features.values().any(|f| *f == Form::First) {
        return;
    }
    let (next, needed) = next(work, p, g, said);
    if next.is_empty() {
        return;
    }
    let mut lines = held::Lines::new(g.clone, g.reads);
    let next: Vec<(String, Option<String>, Entry)> = next
        .into_iter()
        .map(|(w, after)| (w.name(), after, lines.entry(&w)))
        .collect();
    let common = common_of(g.clone);
    let mut his = named::ranked_first(&common);
    his.extend(named::read(&common).into_iter().map(|n| n.name));
    let off = named::filed(&common, named::PUT_OFF);
    let quoted = |n: &String| {
        let line = run::line_of(g.clone, n).unwrap_or_default();
        !off.contains(n) && !called_out::quoted(&line).is_empty()
    };
    work.retain(|r| {
        if ranked_itself(r) || needed.contains(&r.work.name()) {
            return true;
        }
        let mine = lines.entry(&r.work);
        let met = next
            .iter()
            .find_map(|(n, after, e)| Some((n, after, overlap(&mine, e)?)));
        let Some((name, after, at)) = met else {
            return true;
        };
        let own = r.work.name();
        if first.contains(&own) && (his.contains(&own) || quoted(&own)) {
            return true;
        }
        let when = after
            .as_ref()
            .map_or_else(|| "now".to_owned(), |on| format!("once {on} is in"));
        said.push(Passed {
            name: own,
            why: format!("overlaps {name}{KEPT}, at {at}: that one goes first, it can start {when} (ahead of it by the GM's words alone: make prioritize T=<task> F=<feature> NAMED=\"<their words>\")"),
        });
        false
    });
}

// Whether `r` ranks by more than its number or its feature's share (the module's doc).
fn ranked_itself(r: &Ranked) -> bool {
    matches!(r.work.source, Source::Repair(_))
        || matches!(
            r.class,
            Some(Class::Detection | Class::Blocking | Class::Next | Class::First)
        )
}

// Whether a builder takes `w`: a tick-only task is the session's.
fn built(w: &Work) -> bool {
    matches!(w.source, Source::Unlisted(_)) && w.command.starts_with("make builder-brief ")
}

// The next tasks of the features that `p` ranks first, each with the work it starts after, none where it can start now; and every task that
// one of those features' tasks waits on.
fn next(
    work: &[Ranked],
    p: &Policy,
    g: &Ground,
    said: &[Passed],
) -> (Vec<(Work, Option<String>)>, BTreeSet<String>) {
    let first = |key: &str| p.form(key) == Form::First;
    let ready = work.iter().map(|r| &r.work);
    let ready = ready.filter(|w| first(&w.key) && built(w));
    let mut out: Vec<(Work, Option<String>)> = ready.map(|w| (w.clone(), None)).collect();
    let mut needed = BTreeSet::new();
    let (mut soon, mut after) = (Vec::new(), Vec::new());
    let mut lands = readings::Lands::new();
    let under = under_way(g);
    for (key, id, why) in said.iter().filter_map(|p| {
        let (key, id) = p.name.split_once(' ')?;
        first(key).then_some((key, id, p.why.as_str()))
    }) {
        let passed = (key, id, why);
        if let Some((w, on)) = after_under_way(g, passed, &under, &mut needed, &mut lands) {
            soon.push(w);
            after.push((format!("{key} {id}"), on));
        }
    }
    // every tree is asked, since a reason names the first alone: one that stands still keeps its task from starting soon, whatever else ends
    let stands = |t: &&Tree| {
        let mut names = t.tasks.iter().map(|x| format!("{} {x}", t.feature));
        names.any(|n| !under.contains(&n))
    };
    let still: Vec<Tree> = g.held.iter().filter(stands).cloned().collect();
    held::unclash(&mut soon, g.clone, g.reads, &still, &mut Vec::new());
    cover::held_back(&mut soon, g.clone, g.reads, &still, &mut Vec::new());
    // what else would keep one from starting then: a hold, its feature's fix, its size, or not being designated
    super::settled(&mut soon, g, &mut Vec::new());
    passed::unlisted_aside(&mut soon);
    let all = designated::of(g);
    soon.retain(|w| built(w) && all.as_ref().is_none_or(|a| a.passed(&[w.name()]).is_none()));
    out.extend(soon.into_iter().map(|w| {
        let on = after.iter().find(|(n, _)| *n == w.name());
        let on = on.map(|(_, on)| on.clone());
        (w, on)
    }));
    (out, needed)
}

// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// The task `id` of the feature `key`, passed over for `why`, where it starts once work under way ends, with what it starts after; every task
// it waits on to land is written into `needed`.
fn after_under_way(
    g: &Ground,
    (key, id, why): (&str, &str, &str),
    under: &BTreeSet<String>,
    needed: &mut BTreeSet<String>,
    lands: &mut readings::Lands,
) -> Option<(Work, String)> {
    let (on, lands_on) = match awaits(key, why) {
        Awaits::Tasks(on) => (on, None),
        Awaits::Landing(on) => {
            needed.extend(on.iter().cloned());
            let names = why.strip_prefix(ON)?;
            (on, Some(names.split(", ").count()))
        }
        _ => return None,
    };
    // a wait on something that is no task is not among them
    let ends = |t: &String| {
        under.contains(t) || lands_on.is_some() && run::mark(g.clone, t) == run::Mark::Ticked
    };
    if lands_on.is_some_and(|n| n != on.len()) || !on.iter().all(ends) {
        return None;
    }
    let dir = super::dir_of(g.clone, key)?;
    let open = super::open_boxes(&dir, g.reads);
    let (k, (id, title)) = open.iter().enumerate().find(|(_, (i, _))| i == id)?;
    let feature = karo_records::features::spec_dir::name(&dir);
    (lands_on.is_none() || readings::tasks_alone(g.clone, &feature, (id, title), lands)).then(
        || {
            (
                super::unlisted_work(g, key, (k, id, title), false),
                on.join(", "),
            )
        },
    )
}

// The tasks at work in a held tree; not one that is held, or stands till others land or a time comes.
fn under_way(g: &Ground) -> BTreeSet<String> {
    let common = common_of(g.clone);
    let holds = passed::holds(g.clone, &common);
    let still = early::over(g);
    let trees = g.held.iter().filter(|t| !t.free() && !t.reserved());
    trees
        .flat_map(|t| t.tasks.iter().map(|x| format!("{} {x}", t.feature)))
        .filter(|n| karo_lane::pool_hold::holding(&holds, n).is_none())
        .filter(|n| !still.iter().any(|(e, _)| e.name == *n))
        .collect()
}

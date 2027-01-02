// The work a free builder could take now, gathered: the lane's open repairs and the open tasks put forward, and what is passed over with why.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_text::builder_pool::Tree;

use super::super::Unlisted;
use super::passed::{self, Passed};
use super::spec_reads::{boxes, dir_of, open_boxes};
use super::{
    benefit_of, blocked, bugfix, cover, designated, detection, early, fix_wait, half, held,
    labels_of, measurement, on_main, place, ranks_blocking, repaired, run, unpromoted, Form,
    Policy, Source, Work,
};

// The facts [`gather`] reads: the clone, its pool's held trees, its done refs and its lane's ready repairs.
pub struct Ground<'a> {
    pub clone: &'a Path,
    pub held: &'a [Tree],
    // The hand-in refs' names, `<key>-<task>` ([`super::super::Reads::refs`]).
    pub uncarried: BTreeSet<String>,
    pub repairs: Vec<super::super::repairs::Repair>,
    // The open performance tasks ([`super::super::unlisted`]).
    pub unlisted: Vec<Unlisted>,
    // The open process bugfixes of every active feature, `<key> <task>` ([`crate::builder_queue::readings::open_bugfix`]), the
    // blocking, detection and measurement boxes among them: a class ranks across every feature.
    pub bugfixes: BTreeSet<String>,
    // The Makefile's targets, by which an unlisted task's kind is read ([`karo_lane_facts::builder_brief::mechanism`]).
    pub known: BTreeSet<String>,
    // The tasks handed in, `<key> <task>`, their box open ([`on_main`]): owed their tick, their hand-in on origin/main or develop, or
    // their promotion, on staging alone.
    pub on_main: BTreeSet<String>,
    // The tasks, `<key> <task>`, whose last hand-in on a branch leaves them open with their rest filed as a task still open, each
    // by name ([`on_main::left`]): passed over as waiting on that rest, which waits on none of them.
    pub left: BTreeMap<String, on_main::Left>,
    // The keys of the open features their last review passed ([`crate::builder_queue::readings::open_unqueued`]): their boxes are their list.
    pub unqueued: BTreeSet<String>,
    // Why [`Ground::unqueued`] could not be read, where it could not: its features are then named by this, never as set down.
    pub unqueued_err: Option<String>,
    // The ranking's shared reads, its spec files read once ([`super::super::Reads::spec`]).
    pub reads: &'a super::super::Reads,
    // The tasks alone that are gathered, `<key> <task>`, where a kept ranking stands for the rest ([`ranked::anew`]); none for every one.
    pub only: Option<&'a BTreeSet<String>>,
}

// The unlisted open tasks of a feature the policy puts forward (`first`, `all`, a floor not met, or an open one its last review
// passed), a class's and the run list's: open boxes no tree holds and no done ref keeps, each named by the command
// that hands it out.
pub(super) fn unlisted_of(p: &Policy, g: &Ground, passed: &mut Vec<Passed>) -> Vec<Work> {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for t in g.held.iter().filter(|t| !t.free()) {
        *count.entry(t.feature.as_str()).or_default() += 1;
    }
    let forward = |key: &str| {
        g.unqueued.contains(key)
            || match p.form(key) {
                Form::All | Form::First => true,
                Form::Floor(n) => count.get(key).copied().unwrap_or(0) < n,
                Form::Share => false,
            }
    };
    let perf: BTreeSet<String> = g.unlisted.iter().map(|u| u.tasks.clone()).collect();
    let mut keys: BTreeSet<String> = p.features.keys().filter(|k| forward(k)).cloned().collect();
    keys.extend(g.unqueued.iter().cloned());
    // a task the run list names is put forward whatever its feature's form or class
    let run: BTreeSet<String> = run::listed(g).into_iter().collect();
    // an unlisted bugfix of any active feature is named with its class, as performance work is
    let classed = |t: &String| perf.contains(t) || g.bugfixes.contains(t) || run.contains(t);
    keys.extend(
        perf.iter()
            .chain(&g.bugfixes)
            .chain(&run)
            .filter_map(|t| t.split(' ').next().map(str::to_owned)),
    );
    let asked = |name: &String| g.only.is_none_or(|o| o.contains(name));
    if let Some(only) = g.only {
        keys = only
            .iter()
            .filter_map(|t| t.split(' ').next().map(str::to_owned))
            .collect();
    }
    let mut out = Vec::new();
    let mut lands = crate::builder_queue::readings::Lands::new();
    let halves = half::open(g.reads.hand_ins());
    for key in keys {
        let Some(dir) = dir_of(g.clone, &key) else {
            continue;
        };
        let asked_ids = g.only.and_then(|only| own_headings(&dir, &key, only));
        let (open, marked) = if let Some(marked) = asked_ids {
            (open_boxes(&dir, g.reads), marked)
        } else {
            let (open, plan) = boxes(&dir, g.reads);
            (open, crate::builder_queue::perf::headings(&plan))
        };
        // an unlisted task that cannot start is no pick: a feature a ruling holds names none, and a task a ruling holds by name, a
        // parked stage's, or one that waits (the set-down hook's own reading) is passed over
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if crate::builder_queue::readings::holds::held(g.clone, &name).is_some() {
            continue;
        }
        // each hold is said by its own name; where a hand-in left a task open and filed its rest as a new task, the new one does not
        // wait on the one left open
        let holds = blocked::Holds::of(g, &key, &name, &open);
        let boxed = open.iter().enumerate();
        for (k, (id, title)) in boxed.filter(|(_, (id, _))| asked(&format!("{key} {id}"))) {
            let is_perf = perf.contains(&format!("{key} {id}"))
                || crate::builder_queue::perf::performance(id, title, &marked);
            let task = (key.as_str(), id.as_str());
            let closing = halves.contains_key(&task);
            let quiet = g
                .held
                .iter()
                .any(|t| t.feature == key && t.tasks.contains(id))
                || g.uncarried.contains(&format!("{key}-{id}"));
            // an open task dropped here is said, with why; a feature not put forward by the one condition that holds it back
            let why = if quiet {
                None
            } else if !(closing || forward(&key) || classed(&format!("{key} {id}"))) {
                // set down is said only where its log says so, each other cause by its own name
                let held = super::super::unqueued::not_forward(
                    &g.reads.spec(&dir, "spec.md"),
                    crate::builder_queue::readings::set_down_since_start(&holds.common, &name),
                    g.unqueued_err.as_deref(),
                );
                Some(format!(
                    "its feature is not put forward ({held}), only its class work offered"
                ))
            } else {
                holds.on((id, title), &mut lands)
            };
            if let Some(why) = why.clone() {
                passed.push(Passed {
                    name: format!("{key} {id}"),
                    why,
                });
            }
            if quiet || why.is_some() {
                continue;
            }
            let mut work = unlisted_work(g, &key, (k, id, title), is_perf);
            if closing {
                // never a second build half, even where its commit's ref is gone
                work.command = half::command(&key, id);
            }
            out.push(work);
        }
    }
    out
}

// The checklist headings ([`crate::builder_queue::perf::headings`]) of the standalone tasks among `only`, each from its own file, where `dir` is their home,
// of the key `key`: the plan of them all is every open one's text. None for a feature's, or where `staging` does not stand.
pub(super) fn own_headings(dir: &Path, key: &str, only: &BTreeSet<String>) -> Option<String> {
    let clone = karo_records::features::spec_dir::tree_of(dir).0;
    let home = karo_records::features::lookup::is_home_dir(dir);
    (home && karo_os::work_base::tiered(&clone)).then(|| {
        let ours = only.iter().filter_map(|n| n.split_once(' '));
        let ours = ours.filter(|(k, _)| *k == key);
        let own = ours.filter_map(|(_, id)| run::own_file(dir, id));
        own.map(|f| karo_records::features::task_view::section(&f))
            .map(|s| crate::builder_queue::perf::headings(&s))
            .collect()
    })
}

// The NOTE a tick-only task's `make tick` carries.
pub const TICK_NOTE: &str =
    "<the owed ticks it names, each made first by its make tick line make builder-next lists>";

// PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
// THE SESSION'S COMMAND FOR A TICK-ONLY PIECE ([`karo_lane_facts::builder_brief::tick_only`]): `make tick` of each of its `tasks` in feature
// `key`, never a `make builder-brief` - a pool tree may not tick, and the lane's runner takes only a brief (`run::runners`, the lane
// crate's `dispatch::run::listed`), so the session's offer names it, as does the brief's own refusal of one.
#[must_use]
pub fn tick_command(key: &str, tasks: &[String]) -> String {
    tasks
        .iter()
        .map(|t| format!("make tick F={key} T={t} NOTE=\"{TICK_NOTE}\""))
        .collect::<Vec<_>>()
        .join(" && ")
}

// One unlisted open task as work, briefed by the kind its line implies.
pub(super) fn unlisted_work(
    g: &Ground,
    key: &str,
    (k, id, title): (usize, &String, &String),
    is_perf: bool,
) -> Work {
    let line = format!("- [ ] {id} {title}");
    // a line that implies a measurement is offered KIND=measurement with its MEASURES=, ahead of a mechanism: the measurement is
    // split off and comes first
    let measures = karo_lane_facts::builder_brief::measurement(&line);
    let kind = match measures {
        Some(n) => format!("measurement MEASURES={n}"),
        // PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
        None if karo_lane_facts::builder_brief::mechanism(&line, &g.known).is_some() => {
            "build-half".to_owned()
        }
        None => "fix".to_owned(),
    };
    Work {
        key: key.to_owned(),
        tasks: vec![id.clone()],
        source: Source::Unlisted(k),
        // the brief that hands it out; a tick-only task's is the session's make tick, never a brief
        command: if karo_lane_facts::builder_brief::tick_only(&line) {
            tick_command(key, std::slice::from_ref(id))
        } else {
            format!("make builder-brief T={id} F={key} KIND={kind}")
        },
        perf: is_perf,
        bugfix: bugfix(title),
        blocking: ranks_blocking(title),
        detection: detection(title),
        labels: labels_of(g.clone).0.carried(title),
        next: None,
        measurement: measures.is_some(),
        benefit: benefit_of(&mut std::iter::once(title.as_str())),
        worth: run::worth_of(g.clone, key, id, title, is_perf),
    }
}

// The lane's ready repairs as work, each classed by its own tasks' boxes - the class kept beside it, as it ranks first of all (step 0).
pub(super) fn repairs_of(g: &Ground) -> Vec<Work> {
    let mut out = Vec::new();
    for r in &g.repairs {
        let dir = dir_of(g.clone, &r.key);
        let (open, plan) = dir
            .as_deref()
            .map(|d| boxes(d, g.reads))
            .unwrap_or_default();
        let title = |t: &String| {
            open.iter()
                .find(|(id, _)| id == t)
                .map(|(_, title)| title.as_str())
        };
        let ours = |f: &dyn Fn(&String, &str) -> bool| {
            r.tasks.iter().any(|t| title(t).is_some_and(|x| f(t, x)))
        };
        out.push(Work {
            key: r.key.clone(),
            tasks: r.tasks.clone(),
            source: Source::Repair(r.id.clone()),
            command: r.command(),
            perf: ours(&|t, x| crate::builder_queue::perf::performance(t, x, &plan)),
            bugfix: ours(&|_, x| bugfix(x)),
            blocking: ours(&|_, x| ranks_blocking(x)),
            detection: ours(&|_, x| detection(x)),
            labels: Vec::new(), // an owed repair stands before any label
            next: None,
            measurement: ours(&|_, x| measurement(x)),
            benefit: benefit_of(&mut r.tasks.iter().filter_map(title)),
            worth: place::Worth::default(), // an owed repair stands before any number
        });
    }
    out
}

// Every piece of work a free builder could take now, unranked (the module's doc): the ground's repairs, and the open tasks the policy or a class puts forward.
#[must_use]
pub fn gather(p: &Policy, g: &Ground) -> Vec<Work> {
    gather_passed(p, g).0
}

// Whether no piece of `work`, the few tasks a kept ranking takes in ([`Ground::only`]), overlaps any held tree: which of the trees stand with
// no builder, asked of every process, then changes nothing. A whole ranking's hundreds are not gone through twice for it.
pub(super) fn clear_of_all(work: &[Work], g: &Ground) -> bool {
    g.only.is_some() && {
        let mut said = Vec::new();
        held::unclash(&mut work.to_vec(), g.clone, g.reads, g.held, &mut said);
        said.is_empty()
    }
}

// [`gather`], with the open tasks it dropped and why ([`passed`]).
#[must_use]
pub fn gather_passed(p: &Policy, g: &Ground) -> (Vec<Work>, Vec<Passed>) {
    let mut passed = Vec::new();
    let mut out = repairs_of(g);
    out.extend(unlisted_of(p, g, &mut passed));
    // no work whose paths are asked, as where a hand-in closed its task alone: the trees with no builder, every process read, are not either
    if out.iter().any(held::asked) && !clear_of_all(&out, g) {
        // a tree left by work outside the designated set holds back no member of it
        let vacant = crate::handout::idle::outside::vacant(g, designated::of(g).as_ref());
        let met: Vec<Tree> = g
            .held
            .iter()
            .filter(|t| !vacant.contains(&t.tree))
            .cloned()
            .collect();
        held::unclash(&mut out, g.clone, g.reads, &met, &mut passed);
    }
    cover::held_back(&mut out, g.clone, g.reads, g.held, &mut passed);
    settled(&mut out, g, &mut passed);
    (out, passed)
}

// `out` less what cannot start though it overlaps nothing, each said in `passed` with why.
pub(super) fn settled(out: &mut Vec<Work>, g: &Ground, passed: &mut Vec<Passed>) {
    // work whose every task is handed in is owed its tick or its promotion, not a builder; a repair stays: the
    // lane's own entry, answered by its own hand-in
    let done = |w: &Work| {
        w.tasks
            .iter()
            .all(|t| g.on_main.contains(&format!("{} {t}", w.key)))
    };
    out.retain(|w| matches!(w.source, Source::Repair(_)) || !done(w));
    // a piece with a task its landed hand-in left open, its rest filed and open, waits on the rest, said with why; a repair stays, as
    // above
    out.retain(|w| {
        let why = w
            .tasks
            .iter()
            .find_map(|t| g.left.get(&format!("{} {t}", w.key)));
        match why {
            Some(why) if !matches!(w.source, Source::Repair(_)) => {
                passed.push(Passed {
                    name: w.name(),
                    why: why.why(),
                });
                false
            }
            _ => true,
        }
    });
    // the held trees are passed in, so a SCHED_OK pass on an owed repair ends once it holds a tree
    passed::held_over(out, g.clone, g.reads, g.held, passed);
    unpromoted::held_back(out, g, passed); // a line its tree's start lacks
    fix_wait::held_back(out, g, passed); // a task waiting on its feature's tooling fix
    repaired::held_back(out, g, passed); // a task whose repair waits for its promotion
    early::held_back(out, g, passed); // a task its builder found too early
}

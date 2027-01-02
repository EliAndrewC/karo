// PROCESS: BUILDER_SCHEDULING_POLICY.policy_record
// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
// THE BUILDERS' SCHEDULING POLICY AND ITS ONE READER: the order of the work is a record that the tooling follows, so that no session
// has to remember it. The record is [`FILE`] at the clone's top, read by [`read`]; [`ranked`] ranks every piece of work a free builder
// could take now - the lane's open repairs, and the open tasks that a class, their feature's form or its FAITHFUL review puts forward and that
// overlap nothing in flight - and every handout path asks it.
//
// THE RECORD: every line of it carries the GM's words, dated, since only his words set it. The classes are rules and stand in [`FILE`],
// a TOML file, where they differ from the default; each is a table of its name and his words, in the order they rank:
//
// ```text
// [[class]]
// name = "measurement"
// note = "<his words>"
// ```
//
// A feature's line changes with the work and stands in [`forms::FILE`] of the git common directory, written by `make feature-rank`, so
// ranking a feature commits nothing. As lines, which is how a tree from before the TOML file holds its classes too:
//
// ```text
// class measurement note=<his words> a measurement, right after a feature `first` - the first class line or none
// class perf note=<his words>        performance work first, of any feature (its [perf] tag or its PERF=1 checklist)
// class bugfix note=<his words>      a process bugfix - a box tagged [bugfix] (make task-add BUGFIX=), a defect's fix
// <key> first note=<his words>       its every task after the showstoppers, ahead of every class and form
// <key> all note=<his words>         the feature gets every builder it can use; others get what is left
// <key> floor <n> note=<his words>   the feature always holds <n>; past them it fills only uncontended trees
// <key> share note=<his words>       the default form of every feature the record does not name
// ```
//
// A record with no class line orders by the number ([`place`]), whose points are its `[points]` table. Naming a class goes back to classes.
// `class none note=<his words>`, alone among class lines, ranks no class and no number.
//
// THE BLOCKING CLASS, no record's line: a box tagged [`BLOCKING_TAG`] (make task-add BLOCKING=1) - a defect that breaks the lane, a
// runner, a guard's named escape or the tools every session runs - ranks above every class the record names, `class none` too, since
// it holds up all other work. The record cannot name or move it: `class blocking` is refused as a line.
//
// THE DETECTION CLASS, no record's line either: a box tagged [`DETECTION_TAG`] (make task-add DETECTION=1) - a task closing a gap in
// the tools that a session found by hand - ranks above blocking, first after an owed repair; `make prioritize`'s names stand before it, and
// where any stand so does blocking work, which those names stay behind ([`run::prioritized`]).
//
// THE LABELS' WEIGHTS ([`labels`]), set by `make labels` and no record's line: a task's number is multiplied by the weight of its label, and
// one whose label weighs `next` (a bug of the status line) ranks right after blocking, before the names of `make prioritize` too. Where
// the record names classes there is no number, so `next` alone moves a task.
//
// THE MEASUREMENT CLASS, a record line: where the record names `class measurement`, a measurement - a box tagged
// [`karo_text::names::MEASUREMENT_TAG`] or `[measure]`, a line [`karo_lane_facts::builder_brief::measurement`] reads as one
// ([`measurement`]) - ranks right after a feature `first`, ahead of every other class the record names. Its
// place is fixed, so the line must stand first among the class lines.
//
// THE RANK, the first difference decides ([`Ranked::key`]):
// 0. AN OWED REPAIR OR FIX-UP of the lane: first of all, whatever its task's class ([`Ranked::class`] keeps it), since an open batch
//    cannot land without it;
// THE NUMBER ([`place`]): with no class line in the record, all work below a feature `first` ranks by its number, the higher first, then by
//    steps 2 to 5. Steps 1b, 1c and the classes measurement, perf and bugfix below are of a record that names classes.
// 1. THE CLASS: detection work first, then blocking, then a label that weighs `next`, then a feature `first` (1d), then measurement; then a class line's work before
//    any other, in the record's order of class lines, so a class outranks every form but `first`;
//    1b. A PERFORMANCE TASK'S EXPECTED BENEFIT, within the perf class: its line's `[benefit: <n> min/day|turns/day, <source>]`
//    ([`benefit`]), the larger first, an unestimated task after every estimated one, then the steps below;
//    1c. A BUGFIX OVER SMALL PERFORMANCE WORK: a perf estimate under [`benefit::PERF_OVER_BUGFIX_MIN`] ranks just after the bugfix
//    class (where the record puts bugfix after perf), and a `[bugfix]` whose line names a stopped lane, runner or landing
//    ([`stopped`]) ranks as blocking ([`ranks_blocking`]);
//    1d. A FEATURE `first`: its every task ranks after the showstoppers (step 0, detection, blocking) and a label's `next` and ahead of the measurement
//    class, every other class the record names and every other form, in [`Class::First`], its own tasks in class perf's order (benefit,
//    the larger first; PERF_OVER_BUGFIX_MIN unread);
// 2. THE FEATURE'S FORM: a floor not yet met (`floor <n>` holding fewer than `<n>` trees), then `all`, then `share`, then a floor met.
//    A floor below `all` would let an `all` feature starve it, and a floor is a guarantee;
// 3. THE CALLER'S OWN FEATURE (`prefer`: `make builder-done`'s and `make builder-next`'s tree), within one form;
// 4. THE FEATURE'S NAME ORDER, within one form;
// 5. WITHIN ONE FEATURE: its tasks in `tasks.md`'s order; repairs, all at step 0, by steps 1b to 4 as other work is, and within one feature by
//    their number. What goes first is said by `make prioritize`, the run list or [`forms`].
//
// THE DEFAULT, where [`FILE`] is absent: the number at its built-in points, every feature `share`. A
// malformed record reads as the default too, with its errors in [`Read::why`] for every reader to say: a broken record never silently
// hands out by an order nobody wrote.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use karo_text::builder_pool::Tree;

// work already handed in, passed over and named owed its tick or its promotion
pub mod on_main;
// a hand-in message's `Completes:` and `Leaves open:` lines, which `on_main` and the lane share
pub mod completes;
// the benefit field, and the number that work ranks by
pub mod benefit;
pub mod place;
// a closed feature's open boxes, and a bugfix line read for a stopped lane, runner or landing
pub mod closed;
pub mod stopped;
// work checked against every held tree by the paths its line names
pub mod held;
// the work passed over with why, and the sizing's set-aside beside it
pub mod passed;
// what the next tasks of a feature ranked first take, kept clear of work with no rank
mod clear_way;
// a task its run-list builder found too early, and one whose hand-in its feature's open tooling fix would refuse, passed over
pub mod early;
mod fix_wait;
pub use passed::{Passed, Unsized};

mod spec_reads;
pub(super) use spec_reads::dir_of;
#[cfg(test)]
use spec_reads::LISTED;
use spec_reads::{boxes_by, open_boxes, open_by};
mod blocked;
mod half;
mod ranked;
mod repaired;
pub use ranked::{ranked, ranked_in, reweighed, Ranking};
mod departure;
pub use departure::{asked, departs, departs_from, handout};
pub mod ahead;
pub mod awaits;
pub mod count;
// coverage work, handed one tree whose coverage build is kept
pub mod cover;
pub mod designated;
pub mod forms;
mod gather;
#[cfg(test)]
use gather::repairs_of;
pub use gather::{gather, gather_passed, tick_command, Ground, TICK_NOTE};
use gather::{settled, unlisted_work};
pub mod goal;
pub mod kept;
pub mod other_hold;
pub mod queued;
mod record;
pub use record::{labels_of, parse, read, Class, Form, Policy, Read, FILE};
pub mod run;
pub mod sweep;
pub mod unpromoted;
pub mod wishes;
// the class tags' reading, the lane crate's
pub use karo_lane::class_tags::{
    blocking, bugfix, detection, labels, measurement, BLOCKING_TAG, BUGFIX_TAG, DETECTION_TAG,
};

// Does a task RANK as blocking? Its line is tagged [`BLOCKING_TAG`], or it is a [`bugfix`] whose line names a stopped lane, runner or
// landing ([`stopped::names_a_stop`]). The ranking's reading; the direct route and the filing hooks read the tag.
#[must_use]
pub fn ranks_blocking(title: &str) -> bool {
    blocking(title) || (bugfix(title) && stopped::names_a_stop(title))
}

// Where a piece of work comes from, in its rank within one feature (the module's step 5).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Source {
    // The lane's repair entry `r<n>`, ranked by its number - its filing order - and never as text, which would put r10 before r2; an id
    // that is no `r<n>` stands after the numbered ones, by its text.
    Repair(String),
    // An open task, by its place among the feature's boxes.
    Unlisted(usize),
}

impl Source {
    // The rank: the kind, then its number, then a repair's id as written.
    fn order(&self) -> (u8, usize, &str) {
        match self {
            Self::Repair(id) => {
                let n = id.strip_prefix('r').and_then(|n| n.parse().ok());
                (0, n.unwrap_or(usize::MAX), id)
            }
            Self::Unlisted(n) => (1, *n, ""),
        }
    }
}

impl Ord for Source {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order().cmp(&other.order())
    }
}

impl PartialOrd for Source {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

// A piece of work a free builder could take now.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "five independent class marks a task line carries (perf, bugfix, blocking, detection, measurement), each read alone by the policy"
)]
pub struct Work {
    // The feature's key, which orders features as their directories' names do (`45-` before `451-`, `451-` before `9-`).
    pub key: String,
    pub tasks: Vec<String>,
    pub source: Source,
    // The command that hands it out: `make builder-brief ...`, or a tick-only task's `make tick`.
    pub command: String,
    // The classes its tasks are in.
    pub perf: bool,
    pub bugfix: bool,
    // A task among them that ranks as blocking ([`ranks_blocking`]): above every class the record names.
    pub blocking: bool,
    // A `[detection]` task among them: first after an owed repair, above blocking.
    #[serde(default)]
    pub detection: bool,
    // The labels its tasks carry ([`labels::Labels::carried`]).
    #[serde(default)]
    pub labels: Vec<labels::Carried>,
    // The label among them that weighs `next`, by which it ranks right after blocking: [`rank`]'s to say, by the policy's weights.
    #[serde(default)]
    pub next: Option<String>,
    // A measurement among them ([`measurement`]): after a feature `first`, where the record
    // names the class.
    #[serde(default)]
    pub measurement: bool,
    // The expected benefit its tasks' lines carry, the largest ([`benefit::of`]): its rank value ([`benefit::Benefit::milli`]) and
    // as a reader is told it; none where no task carries one.
    pub benefit: Option<(u64, String)>,
    // What its number is made of ([`place`]).
    #[serde(default)]
    pub worth: place::Worth,
}

// The largest benefit of `titles`' lines, as [`Work::benefit`] holds it. Over a `dyn` iterator so it is built once: with a copy for
// each caller's iterator type, the copy of a caller with no estimated line would read as uncovered code.
fn benefit_of(titles: &mut dyn Iterator<Item = &str>) -> Option<(u64, String)> {
    titles
        .filter_map(benefit::of)
        .map(|b| (b.milli(), b.said()))
        .max_by_key(|(m, _)| *m)
}

impl Work {
    // As a reader names it: `461 T81`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.key, self.tasks.join(","))
    }
}

// A piece of work with its rank and why.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ranked {
    pub work: Work,
    // The class that ranks it, if any.
    pub class: Option<Class>,
    pub form: Form,
    // The rank, smallest first (the module's steps 1-5; the second the number, or by classes step 1b's benefit, larger first, none last).
    pub key: (
        usize,
        std::cmp::Reverse<Option<u64>>,
        usize,
        bool,
        String,
        Source,
    ),
    // Why it stands where it does, for a refusal or a list.
    pub why: String,
    // [`Ranked::why`] without its feature, for a reader the work's own name already tells it (`share`, `class perf first, then
    // share`): the pool-idle block.
    pub short: String,
}

// A form's tier within its rank and what it says, with `holds` the trees its feature holds.
fn form_tier(form: Form, holds: usize) -> (usize, String) {
    match form {
        Form::Floor(n) if holds < n => (0, format!("floor {n}, {holds} held: its guarantee")),
        Form::First => (
            1,
            "first: after the showstoppers, ahead of every class and form".to_owned(),
        ),
        Form::All => (1, "all: every builder it can use".to_owned()),
        Form::Share => (2, "share".to_owned()),
        Form::Floor(n) => (
            3,
            format!("floor {n}, {holds} held: only an uncontended tree"),
        ),
    }
}

// The slot of `w` above the number and the class it ranks by there, none where no slot and no class of the record takes it. `first` says its
// feature's form is, and `small` that it is a perf task under the line.
fn slot(p: &Policy, w: &Work, first: bool, small: bool) -> Option<(usize, Class)> {
    let at = |c: Class| p.classes.iter().position(|x| *x == c);
    // the slots: detection 0, blocking 1, a label that weighs `next` 2, a feature `first` 3 (its measurements among its tasks), a measurement 4
    // where the record names the class; the record's classes at 2i + 5 for its i-th, so every other slot stands empty and the one after bugfix's can hold a
    // perf task under the line
    if w.detection {
        Some((0, Class::Detection))
    } else if w.blocking {
        Some((1, Class::Blocking))
    } else if w.next.is_some() {
        Some((2, Class::Next))
    } else if first {
        Some((3, Class::First))
    } else if w.measurement && at(Class::Measurement).is_some() {
        Some((4, Class::Measurement))
    } else {
        p.classes
            .iter()
            // the measurement class has its own branch above, so it is matched by neither
            .position(|c| {
                (*c == Class::Perf && w.perf && !small) || (*c == Class::Bugfix && w.bugfix)
            })
            .map(|i| (2 * i + 5, p.classes[i]))
            .or_else(|| {
                let perf = at(Class::Perf).filter(|_| small)?;
                Some(match at(Class::Bugfix).filter(|b| *b > perf) {
                    Some(b) => (2 * b + 6, Class::Perf),
                    None => (2 * perf + 5, Class::Perf),
                })
            })
    }
}

// Why a work ranks where it does, said long and short: an `owed` repair before all, then its `class`'s slot, its number where that alone
// places it (`ranked_so`), or its feature's form (`said`).
fn reasons(
    w: &Work,
    (owed, class): (Option<&str>, Option<(usize, Class)>),
    (worth, said): (&str, String),
    ranked_so: bool,
) -> (String, String) {
    let class_word = |c: Class| match &w.next {
        Some(label) if c == Class::Next => format!("label {label}, its weight next,"),
        _ => format!("class {}{worth}", c.word()),
    };
    match (owed, class) {
        (Some(id), _) => (
            format!(
                "an owed repair ({id}) of the lane, its batch's critical path, first of all, then feature {} ({said})",
                w.key
            ),
            format!("an owed repair ({id}) first of all, then {said}"),
        ),
        (None, Some((_, Class::First))) => (
            format!("feature {} {said}{worth}", w.key),
            format!("first: ahead of every class{worth}"),
        ),
        (None, Some((_, c))) => (
            format!(
                "{} first, then feature {} ({said})",
                class_word(c),
                w.key
            ),
            format!("{} first, then {said}", class_word(c)),
        ),
        (None, None) if ranked_so => {
            let number = worth.trim_start_matches(", ");
            (
                format!("{number}, then feature {} ({said})", w.key),
                format!("{number}, then {said}"),
            )
        }
        (None, None) => (format!("feature {} ({said})", w.key), said),
    }
}

// The number of `w` and how it is said, where the record names no class: of all work that no slot above the classes takes, and of a
// feature `first`'s own, by the form's `tier`, its age behind `newest` and its `label`'s weight.
fn numbered(
    p: &Policy,
    w: &Work,
    (class, tier, newest): (Option<(usize, Class)>, usize, usize),
    label: Option<&(String, labels::Weight)>,
) -> Option<(u64, String)> {
    p.points
        .as_ref()
        .filter(|_| matches!(class, None | Some((_, Class::First))))
        .map(|points| {
            let behind = w.tasks.iter().filter_map(|t| place::filed(t));
            let number = w
                .worth
                .of_form(tier)
                .number(points, behind.min().map_or(0, |n| newest - n));
            match label {
                Some((name, labels::Weight::Times(by))) => place::weighed(number, name, *by),
                _ => number,
            }
        })
}

// The rank of `w` under `p`, with `held` the trees each feature holds and `prefer` the caller's feature key.
fn rank_of(
    p: &Policy,
    mut w: Work,
    (held, newest): (&BTreeMap<String, usize>, usize),
    prefer: &str,
) -> Ranked {
    let label = p.labels.heaviest(&w.labels);
    let next = label.as_ref().filter(|(_, w)| *w == labels::Weight::Next);
    w.next = next.map(|(l, _)| l.clone());
    // a feature's own perf tasks are never under the line where its form is `first`: the form outranks both classes
    let first = p.form(&w.key) == Form::First;
    let small = w.perf
        && !first
        && w.benefit
            .as_ref()
            .is_some_and(|(m, _)| benefit::under_line(*m));
    let at = |c: Class| p.classes.iter().position(|x| *x == c);
    let class = slot(p, &w, first, small);
    let form = p.form(&w.key);
    let (tier, said) = form_tier(form, held.get(&w.key).copied().unwrap_or(0));
    let number = numbered(p, &w, (class, tier, newest), label.as_ref());
    // whether the number alone places it, no slot above; its class is then a label for the readers that ask what the work is
    let ranked_so = number.is_some() && class.is_none();
    let kind = if w.perf || w.worth.kind == place::Kind::Saving {
        Some(Class::Perf)
    } else if w.bugfix {
        Some(Class::Bugfix)
    } else if w.measurement || w.worth.kind == place::Kind::Measurement {
        Some(Class::Measurement)
    } else {
        None
    };
    let demoted = small
        && matches!(class, Some((_, Class::Perf)))
        && at(Class::Bugfix)
            .zip(at(Class::Perf))
            .is_some_and(|(b, f)| b > f);
    let benefit = w
        .benefit
        .as_ref()
        .filter(|_| matches!(class, Some((_, Class::Perf | Class::First))));
    let line = if demoted {
        format!(
            " under the {} min/day line, after class bugfix",
            benefit::PERF_OVER_BUGFIX_MIN
        )
    } else {
        String::new()
    };
    let worth = match (&number, benefit) {
        (Some((_, said)), _) => format!(", {said}"),
        (None, Some((_, b))) => format!(", benefit {b}{line}"),
        (None, None) => String::new(),
    };
    // an owed repair or fix-up of the lane ranks first of all, its task's class kept beside it
    let owed = match &w.source {
        Source::Repair(id) => Some(id.as_str()),
        Source::Unlisted(_) => None,
    };
    let (why, short) = reasons(&w, (owed, class), (&worth, said), ranked_so);
    Ranked {
        class: class.map(|(_, c)| c).or(kind.filter(|_| ranked_so)),
        form,
        key: (
            // 0 an owed repair, then the class's slot plus one, then no class
            if owed.is_some() {
                0
            } else {
                class.map_or(2 * p.classes.len() + 5, |(i, _)| i) + 1
            },
            std::cmp::Reverse(number.map(|(n, _)| n).or(benefit.map(|(m, _)| *m))),
            tier,
            prefer.is_empty() || w.key != prefer,
            w.key.clone(),
            w.source.clone(),
        ),
        why,
        short,
        work: w,
    }
}

// THE RANKING, pure: `work` under `p`, the trees `held` counted for each feature, `prefer` the caller's feature key - best first.
#[must_use]
pub fn rank(p: &Policy, work: Vec<Work>, held: &[Tree], prefer: &str) -> Vec<Ranked> {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for t in held.iter().filter(|t| !t.free()) {
        *count.entry(t.feature.clone()).or_default() += 1;
    }
    let ids = work.iter().flat_map(|w| &w.tasks);
    let newest = ids.filter_map(|t| place::filed(t)).max().unwrap_or(0);
    let mut out: Vec<Ranked> = work
        .into_iter()
        .map(|w| rank_of(p, w, (&count, newest), prefer))
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

#[cfg(test)]
mod tests;

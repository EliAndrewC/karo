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

use super::Unlisted;
use karo_text::builder_pool::Tree;
use karo_text::settings_file::{entries, POLICY};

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
use spec_reads::{boxes, boxes_by, open_boxes, open_by};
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
pub mod goal;
pub mod kept;
pub mod other_hold;
pub mod queued;
pub mod run;
pub mod sweep;
pub mod unpromoted;
pub mod wishes;
// the class tags' reading, the lane crate's
pub use karo_lane::class_tags::{
    blocking, bugfix, detection, labels, measurement, BLOCKING_TAG, BUGFIX_TAG, DETECTION_TAG,
};

// The record, relative to the clone's top.
pub const FILE: &str = POLICY;
// A class of task ranked before every feature's other work.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Class {
    Perf,
    Bugfix,
    // A task that ranks as blocking ([`ranks_blocking`]): above every class the record names, never a record line.
    Blocking,
    // A `[detection]` box: above blocking, first after an owed repair, never a record line.
    Detection,
    // A task whose label weighs `next` ([`labels::Weight::Next`]): right after blocking, never a record line.
    Next,
    // A task of a feature whose form is `first`: after those, above every class the record names; a form, no class line.
    First,
    // A measurement, where the record names the class: after a feature `first`, ahead of perf.
    Measurement,
}

impl Class {
    fn word(self) -> &'static str {
        match self {
            Self::Measurement => "measurement",
            Self::Perf => "perf",
            Self::Bugfix => "bugfix",
            Self::Blocking => "blocking",
            Self::Detection => "detection",
            Self::Next => "next by its label",
            Self::First => "first",
        }
    }
}

// A feature's form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Form {
    // Every task after the showstoppers, ahead of every class and form.
    First,
    All,
    Floor(usize),
    Share,
}

// The policy as read.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Policy {
    // The class lines, in the record's order.
    pub classes: Vec<Class>,
    // Each named feature's form, by its key.
    pub features: BTreeMap<String, Form>,
    // The points of the number, by which work ranks where the record names no class; none where it names one, or `none`.
    #[serde(default)]
    pub points: Option<place::Points>,
    // The labels a task may carry, with their weights.
    #[serde(default)]
    pub labels: labels::Labels,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            classes: Vec::new(),
            features: BTreeMap::new(),
            points: Some(place::Points::default()),
            labels: labels::Labels::default(),
        }
    }
}

impl Policy {
    // The form of the feature keyed `key`.
    #[must_use]
    pub fn form(&self, key: &str) -> Form {
        self.features.get(key).copied().unwrap_or(Form::Share)
    }
}

// One line as a class or a feature's form, or why it is neither; `classed` says a class line came before (`class none` one too).
fn line(p: &mut Policy, raw: &str, classed: &mut bool) -> Result<(), String> {
    let (head, note) = raw.split_once(" note=").unwrap_or((raw, ""));
    if note.trim().is_empty() {
        return Err(
            "it carries no note=<the GM's words, dated>: only his words set the policy".to_owned(),
        );
    }
    let words: Vec<&str> = head.split_whitespace().collect();
    match words[..] {
        ["class", c] => {
            let class = match c {
                "perf" => Some(Class::Perf),
                "bugfix" => Some(Class::Bugfix),
                "measurement" if *classed => return Err("class measurement is the first class line: it ranks right after a feature `first`, ahead of every other class (477 T649, 501 T23)".to_owned()),
                "measurement" => Some(Class::Measurement),
                "none" => None,
                "blocking" => return Err("class blocking is no record line: a [blocking] task ranks above every class by the GM's standing rule (461 T228), whatever the record says".to_owned()),
                "detection" => return Err("class detection is no record line: a [detection] task ranks first after an owed repair by the GM's rule of 2026-12-16 (477 T626), whatever the record says".to_owned()),
                _ => return Err(format!("`{c}` is no class (measurement, perf, bugfix, none)")),
            };
            if *classed && (class.is_none() || p.classes.is_empty()) {
                return Err("class none stands alone: no other class line beside it".to_owned());
            }
            if class.is_some_and(|k| p.classes.contains(&k)) {
                return Err(format!("class {c} is given twice"));
            }
            *classed = true;
            p.classes.extend(class);
        }
        [key, ..] if karo_text::names::is_key(key) => {
            return Err(format!(
                "a feature's form is not kept in git: make feature-rank F={key} FORM=<first|all|floor <n>|share> WORDS=\"<the GM's words, dated>\", and drop the line"
            ))
        }
        _ => {
            return Err("no line of the policy (class <measurement|perf|bugfix|none>)".to_owned())
        }
    }
    Ok(())
}

// The TOML record's text as a policy: its `class` tables in their order, each judged as the line it stands for.
//
// # Errors
// Why the text does not parse; else every malformed entry, one each: `<file> entry <n>: <why>: <the entry>`.
pub fn parse(text: &str) -> Result<Policy, String> {
    let all = entries(text).map_err(|why| format!("{FILE} does not parse: {why}"))?;
    let mut lines = Vec::new();
    let (mut errors, mut points) = (Vec::new(), place::Points::default());
    for (key, held) in &all {
        if key == "points" {
            match place::Points::of(held) {
                Ok(p) => points = p,
                Err(why) => errors.push(format!("{FILE} [points]: {why}")),
            }
            continue;
        }
        let Some(classes) = held.as_array().filter(|_| key == "class") else {
            lines.push(format!("{key} note={held}"));
            continue;
        };
        lines.extend(classes.iter().map(|c| {
            let said = |k: &str| c[k].as_str().unwrap_or_default();
            format!("class {} note={}", said("name"), said("note"))
        }));
    }
    let mut p = Policy {
        classes: Vec::new(),
        points: None,
        ..Policy::default()
    };
    let mut classed = false;
    for (i, l) in lines.iter().enumerate() {
        if let Err(why) = line(&mut p, l, &mut classed) {
            errors.push(format!("{FILE} entry {}: {why}: {l}", i + 1));
        }
    }
    if !classed {
        p.points = Some(points);
    }
    if errors.is_empty() {
        Ok(p)
    } else {
        Err(errors.join("\n"))
    }
}

// The policy a reader ranks by, and why it is the default where it is.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Read {
    pub policy: Policy,
    // Empty where the record was read; else the record's errors (the default ranks meanwhile).
    pub why: String,
    // The record is absent: the default ranks.
    pub absent: bool,
}

// The record of the clone at `clone` ([`FILE`]) with the features' forms kept beside the pool ([`forms`]), the default where it is absent or malformed (the module's doc).
#[must_use]
pub fn read(clone: &Path) -> Read {
    let mut r = read_classes(clone);
    let (features, why) = forms::read(&super::common_of(clone));
    r.policy.features = features;
    let (labels, wrong) = labels_of(clone);
    r.policy.labels = labels;
    r.why = [r.why, why, wrong].join("\n").trim().to_owned();
    r
}

// The labels of the clone at `clone` with their weights, and each entry that does not read ([`labels::read`]), read once a ranking.
#[must_use]
pub fn labels_of(clone: &Path) -> (labels::Labels, String) {
    crate::builder_queue::memo::kept("task labels", clone, || {
        labels::read(clone, &super::common_of(clone))
    })
}

// [`FILE`]'s class lines alone, the default where it is absent or malformed.
fn read_classes(clone: &Path) -> Read {
    // PROCESS: TASK_TICK_BRANCH.waits_read_develop
    let Some(text) = karo_os::newest::text(clone, FILE) else {
        return Read {
            absent: true,
            ..Read::default()
        };
    };
    match parse(&text) {
        Ok(policy) => Read {
            policy,
            ..Read::default()
        },
        Err(why) => Read {
            why: format!("{why}\nthe default policy ranks until it is mended (the number at its built-in points, every feature share)"),
            ..Read::default()
        },
    }
}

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

// The facts [`gather`] reads: the clone, its pool's held trees, its done refs and its lane's ready repairs.
pub struct Ground<'a> {
    pub clone: &'a Path,
    pub held: &'a [Tree],
    // The hand-in refs' names, `<key>-<task>` ([`super::Reads::refs`]).
    pub uncarried: BTreeSet<String>,
    pub repairs: Vec<super::repairs::Repair>,
    // The open performance tasks ([`super::unlisted`]).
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
    // The ranking's shared reads, its spec files read once ([`super::Reads::spec`]).
    pub reads: &'a super::Reads,
    // The tasks alone that are gathered, `<key> <task>`, where a kept ranking stands for the rest ([`ranked::anew`]); none for every one.
    pub only: Option<&'a BTreeSet<String>>,
}

// The unlisted open tasks of a feature the policy puts forward (`first`, `all`, a floor not met, or an open one its last review
// passed), a class's and the run list's: open boxes no tree holds and no done ref keeps, each named by the command
// that hands it out.
fn unlisted_of(p: &Policy, g: &Ground, passed: &mut Vec<Passed>) -> Vec<Work> {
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
                let held = super::unqueued::not_forward(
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
fn own_headings(dir: &Path, key: &str, only: &BTreeSet<String>) -> Option<String> {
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
fn unlisted_work(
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
fn repairs_of(g: &Ground) -> Vec<Work> {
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
fn clear_of_all(work: &[Work], g: &Ground) -> bool {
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
fn settled(out: &mut Vec<Work>, g: &Ground, passed: &mut Vec<Passed>) {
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

#[cfg(test)]
mod tests;

// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// Whether a waiting task could have started at a moment, and what kept it where it could not: a wait on another task or on its
// overhaul's trials, its files in a builder's tree, or the GM's word. Nothing that the session writes by itself excuses one (S2683), or it would
// make the figure good with the same tasks never worked:
//
// - a hold excuses only where a message the GM typed asks to put that task off ([`theirs`]), whatever its reason says of them;
// - a kind of work that they put off is excused while its switch is off, for a task filed as of that kind;
// - a wait on a task, a file named and an overhaul's piece excuse only where the task said so as it was filed, and says so still;
// - a wait until a date excuses nothing: a date is a hold by another name.
//
// What excused nothing is told beside the figure ([`Ground::told`]).
//
// The pool's holds are kept as they stand and not as they stood, so one lifted since is not seen: its task counts as free.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_lane::pool_hold::{category, Held};
use karo_os::iso;
use karo_queue::builder_queue::policy::held::{named_in, Crates};
use karo_queue::builder_queue::readings::rollout_waits;
use karo_queue::builder_queue::{overlap, Entry};
use karo_records::features::{line_tags, lookup, open_work, task_view, waits};

use super::past::name_of;
use crate::turns::said::Theirs;
use theirs::Asked;

pub mod theirs;

// What kept a waiting task from starting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kept {
    Waits,
    Files,
    PutOff,
}

impl Kept {
    pub fn said(self) -> &'static str {
        match self {
            Self::Waits => "it waited on another task, or on its overhaul's trials",
            Self::Files => "a builder held its files",
            Self::PutOff => "the GM had put it off",
        }
    }
}

// What is told of a waiting task beside the figure: a hold the GM asked for, one they did not, or another thing that excuses nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Told {
    Asked,
    Own,
    Nothing,
}

// The open tasks and the trees at one moment.
pub struct Moment<'a> {
    pub at: f64,
    pub open: &'a BTreeSet<&'a str>,
    // the paths of the tasks in builders' trees
    pub held: &'a Entry,
}

// Whether the line `line` of the task `name` waits on a task still open at `m`.
fn waits(name: &str, line: &str, m: &Moment) -> bool {
    let title = line.lines().next().unwrap_or_default();
    let key = name.split(' ').next().unwrap_or_default();
    let is_open = |test: &dyn Fn(&str, &str) -> bool| {
        m.open
            .iter()
            .filter_map(|o| o.split_once(' '))
            .any(|(k, id)| test(k, id))
    };
    let own =
        waits::landing(title).is_some_and(|(_, names)| is_open(&|k, id| k == key && names(id)));
    let outside = task_view::waits_outside(title).iter().any(|word| {
        if lookup::is_feature_id(word) {
            is_open(&|k, _| word.strip_prefix('F') == Some(k))
        } else {
            m.open.contains(name_of(word).as_str())
        }
    });
    own || outside
}

// Whether `line` waits for a time after `at`.
fn dated(line: &str, at: f64) -> bool {
    let title = line.lines().next().unwrap_or_default();
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    let till = waits::until(title).is_some_and(|t| t as f64 > at);
    till
}

// Whether the task's own `research:` field says that its work searches the web, which no builder is given to do.
fn searches(line: &str) -> bool {
    let field = format!("{}:", open_work::RESEARCH);
    line.lines()
        .filter_map(|l| l.trim().strip_prefix(&field))
        .any(|said| said.split(',').any(|w| w.trim() == open_work::SOURCES))
}

// Whether `line` is of the kind of work that the switch `name` puts off. One with no `kind:` is of none.
fn of_kind(name: &str, line: &str) -> bool {
    let title = line.lines().next().unwrap_or_default();
    let drawn = |k: &str| k.ends_with("/map") && k != "docs/map";
    match name {
        category::RESEARCH => searches(line),
        category::MAP => line_tags::value(title, "kind").is_some_and(drawn),
        _ => false,
    }
}

// Whether `hold` covers the task `name`.
pub fn covers(hold: &Held, name: &str) -> bool {
    let (key, id) = name.split_once(' ').unwrap_or_default();
    match &hold.covers {
        Some(c) => c.tasks.iter().any(|t| same(t, name)),
        None => hold.name == key || same(&hold.name, name) || (hold.name == id && !id.is_empty()),
    }
}

// Whether `written`, `502 T08`, names the task `name`, `502 T8`.
fn same(written: &str, name: &str) -> bool {
    written
        .split_once(' ')
        .is_some_and(|(key, id)| super::past::name(key, id) == name)
}

// The holds on one task, each by its place among them all, with what each of the GM's messages says of it.
type Heard = Vec<(usize, Option<Vec<Asked>>)>;

// The holds that stand, and the crates by which a line's paths are told.
pub struct Ground {
    pub holds: Vec<Held>,
    pub crates: Crates,
    // the paths of each line asked before: the same few tasks are asked at every start
    pub named: RefCell<BTreeMap<String, Vec<String>>>,
    // the pieces of an overhaul that wait for its trials ([`pieces`]), as its phase stands now and not as it stood
    pub pieces: BTreeSet<String>,
    // each task's line as it was filed
    pub filed: BTreeMap<String, String>,
    // what the GM wrote on the days that the holds cite
    pub messages: Vec<Theirs>,
    // the holds on each task asked before, each by its place, with what the messages say of it
    pub heard: RefCell<BTreeMap<String, Heard>>,
}

// The tasks of `lines` that an overhaul's trials keep from starting (`rollout_waits`, the ranking's own reading in the tree `clone`).
// PROCESS: BUILDER_SCHEDULING_POLICY.wait_never_passed
pub fn pieces(clone: &Path, lines: &BTreeMap<String, String>) -> BTreeSet<String> {
    let waits = |name: &str, line: &str| {
        let (key, id) = name.split_once(' ')?;
        rollout_waits(clone, key, (id, line.lines().next()?))
    };
    let held = lines.iter().filter(|(n, l)| waits(n, l).is_some());
    held.map(|(n, _)| n.clone()).collect()
}

impl Ground {
    // The paths that `lines` name together.
    pub fn paths<'l>(&self, lines: impl Iterator<Item = &'l String>) -> Entry {
        let mut named = self.named.borrow_mut();
        let mut paths = Vec::new();
        for line in lines {
            let of = || named_in(line, &self.crates);
            paths.extend(named.entry(line.clone()).or_insert_with(of).clone());
        }
        Entry {
            paths,
            ..Entry::default()
        }
    }

    // The holds of a task by name that stand on `name` at `at`, each with what the GM's messages say of it.
    fn holds_on(&self, name: &str, at: f64) -> Vec<(&Held, Asked)> {
        let switch = |h: &Held| [category::RESEARCH, category::MAP].contains(&h.name.as_str());
        let read = |h: &Held| {
            let on = !switch(h) && covers(h, name);
            on.then(|| theirs::heard(h, name, &self.messages))
        };
        let mut known = self.heard.borrow_mut();
        let all = known.entry(name.to_owned()).or_insert_with(|| {
            let each = self.holds.iter().enumerate();
            each.filter_map(|(n, h)| Some((n, read(h)?))).collect()
        });
        all.iter()
            .map(|(n, heard)| (&self.holds[*n], heard))
            .filter(|(h, _)| iso::epoch(&h.utc) <= at)
            .map(|(h, heard)| (h, theirs::best(heard.as_ref(), at)))
            .collect()
    }

    // Whether a switch that is off puts off the task `name`, by its line `line` and as it was filed.
    fn kind_off(&self, name: &str, line: &str, at: f64) -> bool {
        let filed = self.filed.get(name);
        self.holds.iter().any(|h| {
            let of = |l: &str| of_kind(&h.name, l);
            iso::epoch(&h.utc) <= at && of(line) && filed.is_some_and(|f| of(f))
        })
    }

    // Whether a hold of the session's own, and none of the GM's, stands on `name` at `at`.
    pub fn session_holds(&self, name: &str, at: f64) -> bool {
        let on = self.holds_on(name, at);
        !on.is_empty() && !on.iter().any(|(_, a)| matches!(a, Asked::Yes(_)))
    }

    // Whether a builder holds a file that `line` names.
    fn files_held(&self, line: &String, m: &Moment) -> bool {
        overlap(&self.paths(std::iter::once(line)), m.held).is_some()
    }

    // What kept the task `name` from starting at `m`; none where it stood free. `urgent` work is never kept back by its files.
    pub fn kept(
        &self,
        name: &str,
        lines: &BTreeMap<String, String>,
        m: &Moment,
        urgent: bool,
    ) -> Option<Kept> {
        let line = lines.get(name)?;
        let asked = |(_, a): &(&Held, Asked)| matches!(a, Asked::Yes(_));
        if self.kind_off(name, line, m.at) || self.holds_on(name, m.at).iter().any(asked) {
            return Some(Kept::PutOff);
        }
        let filed = self.filed.get(name)?;
        if self.pieces.contains(name) || [line, filed].iter().all(|l| waits(name, l, m)) {
            return Some(Kept::Waits);
        }
        let held = || [line, filed].iter().all(|l| self.files_held(l, m));
        (!urgent && held()).then_some(Kept::Files)
    }

    // Each hold on the task `name` at `m` with its reason and whether the GM asked for it, and each other thing said of it that would have kept
    // it from starting and excuses nothing.
    pub fn told(
        &self,
        name: &str,
        lines: &BTreeMap<String, String>,
        m: &Moment,
        urgent: bool,
    ) -> Vec<(Told, String)> {
        let hold = |(h, a): (&Held, Asked)| {
            let by = if matches!(a, Asked::Yes(_)) {
                Told::Asked
            } else {
                Told::Own
            };
            let said = format!("held {} for \"{}\": {}", h.utc, h.reason, a.said());
            (by, said)
        };
        let mut out: Vec<(Told, String)> =
            self.holds_on(name, m.at).into_iter().map(hold).collect();
        let Some(line) = lines.get(name) else {
            return out;
        };
        let filed = self.filed.get(name);
        let as_filed = |test: &dyn Fn(&String) -> bool| filed.is_some_and(test);
        let mut add =
            |is: bool, said: &str| out.extend(is.then(|| (Told::Nothing, said.to_owned())));
        add(dated(line, m.at), "its wait until a date excuses nothing");
        add(
            waits(name, line, m) && !as_filed(&|l| waits(name, l, m)),
            "its wait on a task was written after its filing and excuses nothing",
        );
        add(
            searches(line) && !self.kind_off(name, line, m.at),
            "its `research: sources` excuses nothing: written after its filing, or the switch is on",
        );
        add(
            !urgent && self.files_held(line, m) && !as_filed(&|l| self.files_held(l, m)),
            "the file that a builder held was named after its filing and excuses nothing",
        );
        out
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod kept_tests {
    use super::Kept;

    // Catches two causes of a task kept back told in the same words.
    // Asserts BUILDER_SCHEDULING_POLICY.wait_never_passed.
    #[test]
    fn each_cause_has_words_of_its_own() {
        assert_ne!(Kept::Waits.said(), Kept::Files.said());
        assert_ne!(Kept::Waits.said(), Kept::PutOff.said());
    }
}

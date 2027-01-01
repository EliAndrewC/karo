// HOW MANY CRATES OR HOOK SUITES A COMMAND WORKED ON, where the line of the whole command does not say: told by the lines of its steps that work on one each,
// its tests, its lints and its suites. Such a run held to the time of one crate is called slow for being large. A crate whose kept result was read again was not worked on.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use super::line::Line;
use super::settings::{fits, Built};

// By what a run finds the lines of its command.
#[derive(Debug, Clone)]
pub enum By {
    // its own line says what it was of, or nothing does
    Own,
    // the command, tree and run that its line names
    Line(Rc<str>),
    // the command and the session: a call names no run, and may have sat through a part of one
    Call(Rc<str>, Rc<str>),
    // the command alone: a tier's line names neither tree nor run
    Stage(Rc<str>),
}

// What one line worked on: of what, as the settings call it, when, how many, and as many of their names as were kept.
pub struct Part {
    pub of: Rc<str>,
    pub span: (f64, f64),
    pub n: usize,
    pub names: Vec<Rc<str>>,
}

// What the lines of one command, tree and run number say. A number comes again within days, so this may be several runs, told apart by their times.
pub struct Command {
    pub make: Rc<str>,
    pub clone: Rc<str>,
    pub sid: Rc<str>,
    // from when to when each whole command of them went
    pub wholes: Vec<(f64, f64)>,
    pub parts: Vec<Part>,
}

impl Command {
    fn within(&self, (from, to): (f64, f64)) -> impl Iterator<Item = &Part> {
        let parts = self.parts.iter();
        parts.filter(move |p| p.span.0 >= from && p.span.1 <= to)
    }
}

#[derive(Default)]
pub struct Worked {
    runs: HashMap<Rc<str>, Command>,
    // the runs of each command, so that a call looks through those of its own alone
    of: HashMap<Rc<str>, Vec<Rc<str>>>,
}

impl Worked {
    // A line of the run `key`.
    pub fn add(&mut self, key: Rc<str>, mut line: Command) {
        if let Some(had) = self.runs.get_mut(&key) {
            had.wholes.append(&mut line.wholes);
            had.parts.append(&mut line.parts);
        } else {
            self.runs.insert(key, line);
        }
    }

    // All lines being read: the runs that worked on something are kept, by their command.
    pub fn told(&mut self) {
        self.runs.retain(|_, c| !c.parts.is_empty());
        for (key, c) in &self.runs {
            let of = self.of.entry(Rc::clone(&c.make)).or_default();
            of.push(Rc::clone(key));
        }
    }

    fn of(&self, make: &str) -> impl Iterator<Item = &Command> {
        let keys = self.of.get(make).into_iter().flatten();
        keys.filter_map(|k| self.runs.get(k))
    }

    // How many of `what` the run of `span` worked on; none where no line tells.
    #[must_use]
    pub fn count(&self, by: &By, (from, to): (f64, f64), what: &str) -> Option<usize> {
        let many = |parts: Vec<&Part>| many(parts.into_iter().filter(|p| *p.of == *what));
        match by {
            By::Own => None,
            By::Line(key) => many(self.runs.get(key)?.within((from, to)).collect()),
            By::Call(make, sid) => {
                let own = self.of(make).filter(|c| c.sid == *sid);
                let parts = own.flat_map(|c| {
                    let met = c.wholes.iter().copied();
                    let met = met.filter(|w| w.0 <= to && w.1 >= from);
                    // the program that did the work may write no line of a whole command, as the formatter does
                    met.chain([(from, to)]).flat_map(|w| c.within(w))
                });
                many(parts.collect())
            }
            By::Stage(make) => {
                // two trees may run the command at once, and the larger is taken
                let mut trees: BTreeMap<&str, Vec<&Part>> = BTreeMap::new();
                for c in self.of(make) {
                    // the stage's line is written to the whole second
                    let parts = c.within((from, to + 1.0));
                    trees.entry(&c.clone).or_default().extend(parts);
                }
                trees.into_values().filter_map(many).max()
            }
        }
    }
}

// How many a build's line says were made for a reason of their own; none where it says so of none. A change to one crate has all that stand on it
// made too, and the time estimated for a changed crate holds those.
#[must_use]
pub fn built(by: &Built, v: &Line) -> Option<usize> {
    let own = v.items(&by.field).iter().filter_map(|made| {
        let why = made.get(&by.why)?;
        let only = by.only.iter().any(|f| fits(f, why));
        made.get(&by.name).filter(|_| !only)
    });
    // a library and its program are of one name
    Some(own.collect::<BTreeSet<_>>().len()).filter(|n| *n > 0)
}

// The things of `parts`, each counted once. A long list keeps only some of its names, so there are at least as many as the longest holds.
fn many<'a>(parts: impl IntoIterator<Item = &'a Part>) -> Option<usize> {
    let (mut names, mut longest) = (BTreeSet::new(), 0);
    for p in parts {
        names.extend(&p.names);
        longest = longest.max(p.n);
    }
    Some(names.len().max(longest)).filter(|n| *n > 0)
}

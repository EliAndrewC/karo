// HOW MANY CRATES OR HOOK SUITES A COMMAND WORKED ON, where the line of the whole command does not say: told by the lines of its steps that work on one each,
// its tests, its lints and its suites. Such a run held to the time of one crate is called slow for being large. A crate whose kept result was read again was not worked on.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use super::line::Line;
use super::settings::{fits, Built};

// By what a run finds the lines of its command.
#[derive(Debug, Clone)]
pub enum By {
    // its own line says what it was of, or nothing does
    Own,
    // the command, tree and run that its line names
    Line(Arc<str>),
    // the command and the session: a call names no run, and may have sat through a part of one
    Call(Arc<str>, Arc<str>),
    // the command alone: a tier's line names neither tree nor run
    Stage(Arc<str>),
}

// What one line worked on: of what, as the settings call it, when, how many, and as many of their names as were kept.
pub struct Part {
    pub of: Arc<str>,
    pub span: (f64, f64),
    pub n: usize,
    pub names: Vec<Arc<str>>,
}

// What the lines of one command, tree and run number say. A number comes again within days, so this may be several runs, told apart by their times.
pub struct Command {
    pub make: Arc<str>,
    pub clone: Arc<str>,
    pub sid: Arc<str>,
    // from when to when each whole command of them went
    pub wholes: Vec<(f64, f64)>,
    pub parts: Vec<Arc<Part>>,
}

impl Command {
    fn within(&self, (from, to): (f64, f64)) -> impl Iterator<Item = &Part> {
        let parts = self.parts.iter().map(Arc::as_ref);
        parts.filter(move |p| p.span.0 >= from && p.span.1 <= to)
    }
}

#[derive(Default)]
pub struct Worked {
    runs: HashMap<Arc<str>, Command>,
    // the runs of each command and session, and the work of each command from the first begun to the last with its tree: a call or a stage that
    // looked through every run of its command took 14 s of a reading's 53 (S3564)
    of: HashMap<(Arc<str>, Arc<str>), Vec<Arc<str>>>,
    begun: HashMap<Arc<str>, Vec<(Arc<str>, Arc<Part>)>>,
}

impl Worked {
    // A line of the run `key`.
    pub fn add(&mut self, key: Arc<str>, mut line: Command) {
        if let Some(had) = self.runs.get_mut(&key) {
            had.wholes.append(&mut line.wholes);
            had.parts.append(&mut line.parts);
        } else {
            self.runs.insert(key, line);
        }
    }

    // What the next piece of a log told.
    pub fn join(&mut self, next: Self) {
        for (key, line) in next.runs {
            self.add(key, line);
        }
    }

    // All lines being read: the runs that worked on something are kept, by their command.
    pub fn told(&mut self) {
        self.runs.retain(|_, c| !c.parts.is_empty());
        for (key, c) in &self.runs {
            let of = (Arc::clone(&c.make), Arc::clone(&c.sid));
            self.of.entry(of).or_default().push(Arc::clone(key));
            let begun = self.begun.entry(Arc::clone(&c.make)).or_default();
            begun.extend(
                c.parts
                    .iter()
                    .map(|p| (Arc::clone(&c.clone), Arc::clone(p))),
            );
        }
        for begun in self.begun.values_mut() {
            begun.sort_by(|a, b| a.1.span.0.total_cmp(&b.1.span.0));
        }
    }

    fn of(&self, make: &Arc<str>, sid: &Arc<str>) -> impl Iterator<Item = &Command> {
        let keys = self.of.get(&(Arc::clone(make), Arc::clone(sid)));
        let keys = keys.into_iter().flatten();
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
                let parts = self.of(make, sid).flat_map(|c| {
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
                // the stage's line is written to the whole second
                let to = to + 1.0;
                let begun = self.begun.get(make).map_or(&[][..], Vec::as_slice);
                let first = begun.partition_point(|(_, p)| p.span.0 < from);
                let met = begun[first..].iter().take_while(|(_, p)| p.span.0 <= to);
                for (tree, part) in met.filter(|(_, p)| p.span.1 <= to) {
                    trees.entry(tree).or_default().push(part);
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
    let own = v.items(&by.field).filter_map(|made| {
        let why = made.get(&by.why)?.as_str()?;
        let only = by.only.iter().any(|f| fits(f, why));
        made.get(&by.name)?.as_str().filter(|_| !only)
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

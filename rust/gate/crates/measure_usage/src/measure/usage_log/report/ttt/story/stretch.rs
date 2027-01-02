// A STRETCH and what it holds: its rows, what ran beside it, why each command ran, and how two are joined or shown.

use std::collections::{BTreeMap, BTreeSet};

use super::super::super::super::read::{Agent, Call};
use super::super::calls::{earlier, Kind};
use super::super::names::Waits;
use super::super::sides::{add, clocked, Side};
use super::super::steps::{Made, Step};
use super::super::words::{put, said as word, several};
use super::super::{script, whole, REST};
use super::{clock, within};

// What stands after the word for a second that nothing tells (`unknown` of the commands), which has no word of the steps beside it: some 40 lines that quoted both were the hardest on the page to
// read (the GM, 2026-12-30, S3124: "can you make the long lines easier to read"). Its row is that word and, past this, when it began, so that each
// gap can be counted; [`Stretch::shown`] drops that.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
pub(super) const AT: char = '@';

// Whether `row` is a gap that nothing tells.
pub fn is_gap(row: &str) -> bool {
    row.strip_prefix(word("commands", "unknown"))
        .is_some_and(|rest| rest.starts_with(AT))
}

pub type Rows = BTreeMap<String, f64>;

// One command of a stretch, or the thinking before it: what it was for, none of a wait's or of the thinking before one, its call, and what
// it was made of and ran beside.
#[derive(Debug, Clone)]
pub struct Why {
    pub said: Option<String>,
    pub call: Option<Call>,
    pub span: (f64, f64),
    pub rows: Rows,
    pub beside: Rows,
    pub turns: usize,
    pub made: Made,
}

impl Why {
    pub(super) fn of(s: &Stretch, said: Option<String>, call: Option<Call>) -> Self {
        Self {
            said,
            call,
            span: s.span,
            rows: s.rows.clone(),
            beside: s.beside.clone(),
            turns: 0,
            made: Made::default(),
        }
    }

    pub fn secs(&self) -> f64 {
        self.span.1 - self.span.0
    }
}

// What the checks of a stretch did, by their logged steps.
#[derive(Debug, Clone, Default)]
pub struct Did {
    pub compiled: u64,
    pub fetched: u64,
    // The crates whose tests ran.
    pub crates: BTreeSet<String>,
    pub form: bool,
    // Whether a build stopped on an error, and whether a test failed.
    pub broke: bool,
    pub failed: bool,
    // Whether a build that stopped left a crate's tests unfinished, and whether it left anything else.
    pub tests_broke: bool,
    pub code_broke: bool,
}

#[derive(Debug, Clone)]
pub struct Stretch {
    pub kind: Kind,
    pub span: (f64, f64),
    pub rows: Rows,
    // What the short report calls a row whose own words do not say what it was for, by the row.
    pub plain: BTreeMap<String, String>,
    // The whole commands behind a row that says one by its purpose, by the row.
    pub wholes: BTreeMap<String, Vec<String>>,
    // What ran at the same time, never added to the rows.
    pub beside: Rows,
    // Of that, what no command of its own ran as its step, by the clock and added up.
    outside: Rows,
    added: Rows,
    pub sides: Vec<Side>,
    // The calls it holds, by their id.
    pub calls: Vec<Call>,
    // The seconds known only by the steps beside them.
    pub unnamed: f64,
    // Those of them that are unaccounted for.
    pub unknown: f64,
    // The steps that ran alone in a run, with what each waits for.
    pub alone: BTreeMap<String, (f64, Waits)>,
    pub whys: Vec<Why>,
    // The calls that its writing wrote, one that ran on past its edit among them.
    pub edits: Vec<Call>,
    // What a check's command ran before its `make` or after it, the seconds of that, and whether it was before.
    pub apart: Vec<(String, f64, bool)>,
    pub did: Did,
    // The model's turns that began in it ([`count_turns`]).
    pub turns: usize,
    pub made: Made,
    // What it waited for, in its title's words, for its row [`EARLIER`].
    pub waited: Option<String>,
    pub(super) ran: bool,
}

impl Stretch {
    pub fn new(kind: Kind, span: (f64, f64)) -> Self {
        Self {
            kind,
            span,
            rows: Rows::new(),
            plain: BTreeMap::new(),
            wholes: BTreeMap::new(),
            beside: Rows::new(),
            outside: Rows::new(),
            added: Rows::new(),
            sides: Vec::new(),
            calls: Vec::new(),
            unnamed: 0.0,
            unknown: 0.0,
            alone: BTreeMap::new(),
            whys: Vec::new(),
            edits: Vec::new(),
            apart: Vec::new(),
            did: Did::default(),
            turns: 0,
            made: Made::default(),
            waited: None,
            ran: false,
        }
    }

    pub fn secs(&self) -> f64 {
        self.span.1 - self.span.0
    }

    // The steps that went on past their call, beside this thinking.
    pub(super) fn went_on(&mut self, steps: &[&Step]) {
        let span = self.span;
        self.ran_beside(within(steps.iter().copied(), span));
    }

    // Keeps the whole `command` behind `row`.
    pub(super) fn hold(&mut self, row: &str, command: &str) {
        let held = self.wholes.entry(row.to_owned()).or_default();
        if !held.iter().any(|c| c == command) {
            held.push(command.to_owned());
        }
    }

    // `row` as the report writes it, with the whole commands behind it: at the name of the program, else at all of it. A row of several
    // commands at once has each one's.
    // PROCESS: TASK_USAGE_LOGGED.ttt_shows_where_time_goes
    pub fn shown(&self, row: &str) -> String {
        if let Some(waited) = self.waited.as_ref().filter(|_| row == earlier()) {
            return waited.clone();
        }
        if is_gap(row) {
            return word("commands", "unknown").to_owned();
        }
        let Some(all) = self.wholes.get(row) else {
            let beside = word("joins", "beside");
            let mut each: Vec<String> = row.split(beside).map(str::to_owned).collect();
            if each.len() > 1 {
                each = each.iter().map(|r| self.shown(r)).collect();
            }
            return each.join(beside);
        };
        let all = all.join("\n\n");
        match row
            .rsplit_once(" (`")
            .filter(|(_, name)| name.ends_with("`)"))
        {
            Some((why, name)) => {
                let name = whole::kept(&format!("`{}", name.trim_end_matches(')')), &all);
                format!("{why} ({name})")
            }
            None => {
                // a script's name stands in the words, not after them
                let name = script::name_in(row).map(|name| format!("`{name}`"));
                let of = name.filter(|name| row.contains(name.as_str()));
                match of {
                    Some(name) => row.replacen(&name, &whole::kept(&name, &all), 1),
                    None => whole::kept(row, &all),
                }
            }
        }
    }

    pub(super) fn ran_beside(&mut self, each: impl IntoIterator<Item = (String, (f64, f64))>) {
        let [clock, added] = clocked(each);
        add(&mut self.beside, clock.clone());
        add(&mut self.outside, clock);
        add(&mut self.added, added);
    }

    // The agents `others` that stood while this piece ran.
    pub(super) fn stood_by(&mut self, others: &[&Agent]) {
        let mut each = Vec::new();
        for other in others {
            let (a, b) = clock(other);
            let (a, b) = (a.max(self.span.0), b.min(self.span.1));
            if b > a {
                let turns = several(other.turns.len(), "turn");
                let row = put(
                    "commands",
                    "agent",
                    &[("agent", &other.kind), ("turns", &turns)],
                );
                each.push((row, (a, b)));
            }
        }
        for why in &mut self.whys {
            let [clock, _] = clocked(each.clone());
            add(&mut why.beside, clock);
        }
        self.ran_beside(each);
    }

    // Lays the whole of this piece in one group with what ran beside it.
    pub(super) fn grouped(&mut self) {
        self.outside.retain(|_, secs| *secs >= REST);
        if !self.outside.is_empty() {
            self.sides = vec![Side {
                secs: self.secs(),
                each: std::mem::take(&mut self.outside),
                added: std::mem::take(&mut self.added),
                rows: self.rows.clone(),
                outside: true,
                sides: std::mem::take(&mut self.sides),
            }];
        }
    }

    pub(super) fn take(&mut self, other: Self) {
        self.turns += other.turns;
        self.made += other.made;
        self.whys.extend(other.whys);
        self.edits.extend(other.edits);
        self.apart.extend(other.apart);
        self.did.compiled += other.did.compiled;
        self.did.fetched += other.did.fetched;
        self.did.crates.extend(other.did.crates);
        self.did.form |= other.did.form;
        self.did.broke |= other.did.broke;
        self.did.failed |= other.did.failed;
        self.did.tests_broke |= other.did.tests_broke;
        self.did.code_broke |= other.did.code_broke;
        self.span.1 = other.span.1;
        for (into, from) in [
            (&mut self.rows, other.rows),
            (&mut self.beside, other.beside),
        ] {
            add(into, from);
        }
        for side in other.sides {
            side.join(&mut self.sides);
        }
        for (step, (secs, waits)) in other.alone {
            self.alone.entry(step).or_insert((0.0, waits)).0 += secs;
        }
        self.plain.extend(other.plain);
        for (row, all) in other.wholes {
            for command in all {
                self.hold(&row, &command);
            }
        }
        self.calls.extend(other.calls);
        self.unnamed += other.unnamed;
        self.unknown += other.unknown;
        self.ran |= other.ran;
    }
}

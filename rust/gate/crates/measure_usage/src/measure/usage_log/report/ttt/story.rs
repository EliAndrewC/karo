// ONE BUILDER'S WORK TOLD FROM START TO END: stretches in the order they happened, lying end to end from its first row to its last, so that
// they add up to its clock.
//
// A STRETCH is what one command, or the thinking before it, was for ([`super::calls::kind`]); each check run is one of its own. Thinking
// before a command that both edits and runs something is of the edit; its seconds are of what it ran. Reading on the way to an edit or a check is told inside that; before a wait it stands alone.
//
// INSIDE A COMMAND each second goes to the innermost logged step of its own `make` ([`super::names`]). A second that no step covers is told
// by what the command ran beside its `make`: before the first step, after the last, and between two commands. Where it ran nothing else, a
// `make` that writes no step is told as itself. What is left is a gap, told by what the program does between those two steps
// ([`super::names::gap`]), else as unaccounted for ([`is_gap`]); the end of the report counts both. A step of another run, one that went on without its call, ran beside and is never added.
// What ran side by side is a group of its own ([`Side`]).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::super::super::super::events::fixed;
use super::super::super::read::{Agent, Call};
use super::calls::{
    after_make, beside_make, by_program, changes_files, edits, hands, kind, main_ones, on_page,
    targets, waits_beside, writes, Asked, Kind, Scripts, CHANGING, EARLIER,
};
use super::given::gave_lines;
use super::names::{self, name, waits, Helps, Waits};
use super::steps::{made, Made, Step};
use super::{several, short, whole, why, REST};

// What a second that nothing tells is called, with no word of the steps beside it: some 40 lines that quoted both were the hardest on the page to
// read (the GM, 2026-12-30, S3124: "can you make the long lines easier to read"). Its row is this and, past [`AT`], when it began, so that each
// gap can be counted; [`Stretch::shown`] drops that.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
pub const UNKNOWN: &str = "unaccounted for";
const AT: char = '@';

// What stands between the names of two commands that one call ran at once.
const BESIDE: &str = " beside ";

// Whether `row` is a gap that nothing tells.
pub fn is_gap(row: &str) -> bool {
    row.strip_prefix(UNKNOWN)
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
    fn of(s: &Stretch, said: Option<String>, call: Option<Call>) -> Self {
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

// WHAT RAN SIDE BY SIDE (S3105): a group whose seconds by the clock are `secs`, laid to the stretch's own `rows` as they are told there,
// and what ran in them, each with the time that it took.
#[derive(Debug, Clone, Default)]
pub struct Side {
    pub secs: f64,
    pub each: Rows,
    pub rows: Rows,
    // Whether `each` ran beside the stretch's work, and is another run's or another agent's: its own is then `rows` alone, and the groups in it.
    pub outside: bool,
    pub sides: Vec<Side>,
}

fn add(into: &mut Rows, from: Rows) {
    for (row, secs) in from {
        *into.entry(row).or_default() += secs;
    }
}

impl Side {
    // Lays this one to that of `all` of its kind, the same things side by side, else after them.
    fn join(self, all: &mut Vec<Self>) {
        let same = |s: &&mut Self| {
            s.outside == self.outside && (s.outside || s.each.keys().eq(self.each.keys()))
        };
        let Some(one) = all.iter_mut().find(same) else {
            all.push(self);
            return;
        };
        one.secs += self.secs;
        add(&mut one.each, self.each);
        add(&mut one.rows, self.rows);
        for side in self.sides {
            side.join(&mut one.sides);
        }
    }
}

// The groups of the steps that overlapped, of `moments`: each its seconds, and the steps on in it, the one that it is booked to first.
fn side_by_side(moments: &[(f64, Vec<&Step>)]) -> Vec<Side> {
    let of = |on: &[&Step]| -> BTreeSet<*const Step> { on.iter().map(|s| at(s)).collect() };
    let mut sets: Vec<BTreeSet<*const Step>> = Vec::new();
    for (_, on) in moments.iter().filter(|m| m.1.len() > 1) {
        let mut one = of(on);
        sets.retain(|set| {
            let apart = set.is_disjoint(&one);
            if !apart {
                one.extend(set);
            }
            apart
        });
        sets.push(one);
    }
    let mut out = Vec::new();
    for set in sets {
        let own = moments.iter().filter(|m| !set.is_disjoint(&of(&m.1[..1])));
        let own: Vec<&(f64, Vec<&Step>)> = own.collect();
        let labels = labels(&own);
        let mut side = Side::default();
        for (secs, on) in own {
            side.secs += secs;
            *side.rows.entry(name(&on[0].step, &on[0].make)).or_default() += secs;
            let each: BTreeSet<String> = on.iter().map(|s| labels[&at(s)].clone()).collect();
            add(
                &mut side.each,
                each.into_iter().map(|n| (n, *secs)).collect(),
            );
        }
        if side.secs >= REST {
            side.join(&mut out);
        }
    }
    out
}

fn at(step: &Step) -> *const Step {
    std::ptr::from_ref(step)
}

// What each step of the group `moments` is called in it: by its name; two of one name that overlapped, by their crates too, and by their number
// where that does not tell them apart.
fn labels(moments: &[&(f64, Vec<&Step>)]) -> BTreeMap<*const Step, String> {
    let named = |s: &Step| name(&s.step, &s.make);
    let mut steps: Vec<&Step> = Vec::new();
    let mut twice: BTreeSet<String> = BTreeSet::new();
    for (_, on) in moments {
        let mut now = BTreeSet::new();
        for s in on {
            if !now.insert(named(s)) {
                twice.insert(named(s));
            }
            if !steps.iter().any(|k| std::ptr::eq(*k, *s)) {
                steps.push(s);
            }
        }
    }
    let label = |s: &Step| {
        let crates: Vec<&str> = s.crates.iter().map(|c| why::file(c)).collect();
        if twice.contains(&named(s)) && !crates.is_empty() {
            format!("{} of {}", named(s), crates.join(", "))
        } else {
            named(s)
        }
    };
    let mut of: BTreeMap<String, Vec<&Step>> = BTreeMap::new();
    for s in &steps {
        of.entry(label(s)).or_default().push(s);
    }
    let mut out = BTreeMap::new();
    for (label, each) in of {
        let apart = each.len() > 1 && twice.contains(&named(each[0]));
        for (n, s) in (1..).zip(&each) {
            let said = if apart {
                format!("{label} ({n} of {})", each.len())
            } else {
                label.clone()
            };
            out.insert(at(s), said);
        }
    }
    out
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
    // Of that, what no command of its own ran as its step.
    outside: Rows,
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
    ran: bool,
}

impl Stretch {
    fn new(kind: Kind, span: (f64, f64)) -> Self {
        Self {
            kind,
            span,
            rows: Rows::new(),
            plain: BTreeMap::new(),
            wholes: BTreeMap::new(),
            beside: Rows::new(),
            outside: Rows::new(),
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
    fn went_on(&mut self, steps: &[&Step]) {
        let span = self.span;
        for s in steps.iter().filter(|s| overlap(s, span) > 0.0) {
            self.ran_beside(name(&s.step, &s.make), overlap(s, span));
        }
    }

    // Keeps the whole `command` behind `row`.
    fn hold(&mut self, row: &str, command: &str) {
        let held = self.wholes.entry(row.to_owned()).or_default();
        if !held.iter().any(|c| c == command) {
            held.push(command.to_owned());
        }
    }

    // `row` as the report writes it, with the whole commands behind it: at the name of the program, else at all of it. A row of several
    // commands at once has each one's.
    // PROCESS: TASK_USAGE_LOGGED.ttt_shows_where_time_goes
    pub fn shown(&self, row: &str) -> String {
        if let Some(waited) = self.waited.as_ref().filter(|_| row == EARLIER) {
            return waited.clone();
        }
        if is_gap(row) {
            return UNKNOWN.to_owned();
        }
        let Some(all) = self.wholes.get(row) else {
            let mut each: Vec<String> = row.split(BESIDE).map(str::to_owned).collect();
            if each.len() > 1 {
                each = each.iter().map(|r| self.shown(r)).collect();
            }
            return each.join(BESIDE);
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
                let of = row.split_once(" script `");
                match of.and_then(|(on, rest)| Some((on, rest.split_once('`')?))) {
                    Some((on, (name, rest))) => {
                        let name = whole::kept(&format!("`{name}`"), &all);
                        format!("{on} script {name}{rest}")
                    }
                    None => whole::kept(row, &all),
                }
            }
        }
    }

    fn ran_beside(&mut self, row: String, secs: f64) {
        *self.beside.entry(row.clone()).or_default() += secs;
        *self.outside.entry(row).or_default() += secs;
    }

    // The agents `others` that stood while this piece ran.
    fn stood_by(&mut self, others: &[&Agent]) {
        for other in others {
            let (a, b) = clock(other);
            let secs = b.min(self.span.1) - a.max(self.span.0);
            if secs > 0.0 {
                let turns = several(other.turns.len(), "turn");
                let row = format!("the agent `{}`, {turns} in all", other.kind);
                for why in &mut self.whys {
                    *why.beside.entry(row.clone()).or_default() += secs;
                }
                self.ran_beside(row, secs);
            }
        }
    }

    // Lays the whole of this piece in one group with what ran beside it.
    fn grouped(&mut self) {
        self.outside.retain(|_, secs| *secs >= REST);
        if !self.outside.is_empty() {
            self.sides = vec![Side {
                secs: self.secs(),
                each: std::mem::take(&mut self.outside),
                rows: self.rows.clone(),
                outside: true,
                sides: std::mem::take(&mut self.sides),
            }];
        }
    }

    fn take(&mut self, other: Self) {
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

// From a builder's first row to its last.
pub fn clock(agent: &Agent) -> (f64, f64) {
    let from = agent.turns.iter().map(|t| t.from);
    let to = agent.turns.iter().map(|t| t.to);
    let ends = agent.calls.iter().filter_map(|c| c.t1);
    let lo = from.fold(f64::MAX, f64::min);
    (lo.min(f64::MAX), to.chain(ends).fold(0.0, f64::max))
}

// Calls that overlap, as one.
struct Window {
    span: (f64, f64),
    calls: Vec<Call>,
}

impl Window {
    fn kind(&self) -> Kind {
        let least = main_ones(&self.calls).into_iter().map(kind).min();
        least.unwrap_or(Kind::Read)
    }
}

fn windows(agent: &Agent) -> Vec<Window> {
    let mut calls: Vec<&Call> = agent.calls.iter().collect();
    calls.sort_by(|a, b| a.t0.total_cmp(&b.t0));
    let mut out: Vec<Window> = Vec::new();
    for call in calls {
        let end = call.t1.unwrap_or(call.t0).max(call.t0);
        match out.last_mut().filter(|w| call.t0 < w.span.1) {
            Some(w) => {
                w.span.1 = w.span.1.max(end);
                w.calls.push(call.clone());
            }
            None => out.push(Window {
                span: (call.t0, end),
                calls: vec![call.clone()],
            }),
        }
    }
    out
}

const HANDED_ON: &str = "the notes for the next builder";

// The files that `calls` write, by their names alone.
fn files(calls: &[Call]) -> String {
    let edited = calls.iter().filter(|c| c.tool != "Bash");
    let edited = edited.filter(|c| ["Edit", "Write"].contains(&c.tool.as_str()));
    let mut names: Vec<&str> = edited
        .filter_map(|c| match c.command.rsplit('/').next() {
            // named by a session's id, which tells a reader nothing
            Some(_) if c.command.contains("karo-handoffs/") => Some(HANDED_ON),
            name => name,
        })
        .collect();
    names.dedup();
    if names.is_empty() {
        "the edits".to_owned()
    } else {
        names.join(", ")
    }
}

// The model's own time before it reads: `choosing which files to read` was taken for a step of Claude Code's (the GM, 2026-12-31, S3222).
pub const LOOKING: &str = "the model working out what to read, and writing the commands";

pub const COMMITS: &str = "the model writing the commit message and the command that hands in";
pub const HANDS_IN: &str = "the model writing the command that hands in";
pub const BRINGS: &str =
    "the model writing the command that brings the work onto the newest staging code";

// What the thinking before a command wrote, said to be the model's: no command ran then.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
fn wrote(kind: Kind, calls: &[Call]) -> String {
    match kind {
        Kind::Read => LOOKING.to_owned(),
        Kind::Write | Kind::Plan => format!("the model writing {}", files(calls)),
        Kind::Check => "the model writing the command that starts the tests or checks".to_owned(),
        Kind::HandIn if calls.iter().any(|c| c.command.contains("karo-reports")) => {
            "the model writing how it went, for the scheduler and the session, and the command that hands in".to_owned()
        }
        Kind::HandIn if calls.iter().any(|c| c.command.contains("MSG=")) => COMMITS.to_owned(),
        Kind::HandIn => HANDS_IN.to_owned(),
        Kind::Onto => BRINGS.to_owned(),
        Kind::File => "the model writing the titles of the tasks it files".to_owned(),
        Kind::Report => "the model telling the scheduler and the session how it went".to_owned(),
        Kind::Review => "the model writing to the reviewer, and reading its answer".to_owned(),
        Kind::Own => "the model writing its own commands and scripts".to_owned(),
        Kind::Wait => "the model writing a command that waits for an earlier one to end".to_owned(),
    }
}

fn overlap(s: &Step, (a, b): (f64, f64)) -> f64 {
    s.span.1.min(b) - s.span.0.max(a)
}

// The makes whose steps come one after another, so that one inside another's time is its part.
const IN_ORDER: [&str; 2] = ["builder-done", "task-add"];

// How far apart the starts of two steps that both reach back to the start of their one `make` can lie: each program reads that start for itself,
// from a clock of hundredths of a second (up to 0.010 s apart in the logs of 2026-12-28 to 30, S3129), and the log's times are of whole
// milliseconds.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together
const REREAD: f64 = 0.015;

// Whether `s` tells its run from the start of the `make` that asked it: the one line of a command that has no steps of its own, and what came
// before a command's own program.
fn from_make(s: &Step) -> bool {
    s.step == names::RUN || s.step.ends_with(":start")
}

// Whether `inner` is a part of `outer`, not a step that ran beside it. The log names no parent, and a step that ran beside a longer one mostly
// lies wholly inside its time, so the time alone does not say it: these are the pairs that never overlapped only partly in the logs of
// 2026-12-28 to 30 (S3105), where 21,745 test runs stood inside another's time, each of another crate.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together
fn part_of(outer: &Step, inner: &Step) -> bool {
    // the build of the tool that a command asked, and the other programs of its `make` (S3129); the launcher's own lines name no run
    let one = match inner.run {
        Some(_) => outer.run == inner.run,
        None => outer.make == inner.make,
    };
    let whole = from_make(outer) && outer.run.is_some() && one;
    let early = if whole { REREAD } else { 0.0 };
    let held = outer.span.0 - early <= inner.span.0 && outer.span.1 >= inner.span.1;
    let named = inner.step.strip_prefix(outer.step.as_str());
    let asks = inner.step.starts_with("slot-") || inner.step == "tool-start";
    held && (whole
        || IN_ORDER.contains(&outer.make.as_str())
        || named.is_some_and(|rest| rest.starts_with(':'))
        || (asks && inner.step != outer.step))
}

// The least seconds that two steps overlap to have run side by side: the log's times are of whole milliseconds, and a step's start is often
// one before the end of the step it came after.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const OVERLAP: f64 = 0.005;

// Whether the two ran side by side.
fn beside(a: &Step, b: &Step) -> bool {
    let two = !std::ptr::eq(a, b) && !a.is_cache() && !b.is_cache();
    let least = if from_make(a) || from_make(b) {
        REREAD
    } else {
        OVERLAP
    };
    two && overlap(a, b.span) >= least && !part_of(a, b) && !part_of(b, a)
}

// The step that a moment is booked to of those `on`: a wait for a slot, for nothing is done in it, else the shortest.
fn innermost<'a>(on: &[&'a Step]) -> Option<&'a Step> {
    let waits = on.iter().find(|s| s.step == "slot-wait");
    // the cache's span stands around a compile, and is told where nothing else is
    let least = || {
        on.iter().min_by(|a, b| {
            (a.is_cache(), a.secs())
                .partial_cmp(&(b.is_cache(), b.secs()))
                .unwrap_or(Ordering::Equal)
        })
    };
    waits.or_else(least).copied()
}

// The window `w` run, `steps` those of the builder.
fn run(w: &Window, steps: &[&Step], words: (&Scripts, &Helps), out: &mut Stretch) {
    let of = |c: &Call| Asked::of(&c.command, words.0);
    let asked: Vec<Asked> = w.calls.iter().map(of).collect();
    // when each run began, by the first of its steps
    let mut first: HashMap<u64, f64> = HashMap::new();
    for s in steps {
        if let Some(run) = s.run {
            let at = first.entry(run).or_insert(s.span.0);
            *at = at.min(s.span.0);
        }
    }
    let ours = |s: &&Step| {
        let from = s.run.map_or(s.span.0, |run| first[&run]);
        asked.iter().any(|a| a.started(&s.make, from >= w.span.0))
    };
    let on = steps.iter().copied().filter(|s| overlap(s, w.span) > 0.0);
    let (own, others): (Vec<&Step>, Vec<&Step>) = on.partition(ours);
    for s in others {
        out.ran_beside(name(&s.step, &s.make), overlap(s, w.span));
    }
    // each step is counted where it ended
    for s in own.iter().filter(|s| s.span.1 <= w.span.1) {
        let test = s.step.starts_with("test");
        out.did.compiled += s.compiled;
        out.did.fetched += s.hits;
        out.did.form |= s.step.starts_with("check:");
        out.did.broke |= s.is_broken();
        let of_tests = |u: &String| u.ends_with(" test");
        if s.is_broken() {
            out.did.tests_broke |= s.unfinished.iter().any(of_tests);
            out.did.code_broke |= !s.unfinished.iter().all(of_tests);
        }
        out.did.failed |= test && s.code != 0;
        if test {
            let names = s.crates.iter().map(|c| why::file(c).to_owned());
            out.did.crates.extend(names);
        }
    }
    let mut cuts = vec![w.span.0, w.span.1];
    let edges = own.iter().flat_map(|s| [s.span.0, s.span.1]);
    cuts.extend(edges.filter(|t| *t > w.span.0 && *t < w.span.1));
    cuts.sort_by(f64::total_cmp);
    // each piece by its row, none for a gap, with the make it is of and its first and last step
    let mut told_as: Vec<(Option<String>, f64, &str, [&str; 2])> = Vec::new();
    let mut moments: Vec<(f64, Vec<&Step>)> = Vec::new();
    for at in cuts.windows(2).filter(|c| c[1] > c[0]) {
        let secs = at[1] - at[0];
        let now: Vec<&Step> = own
            .iter()
            .copied()
            .filter(|s| overlap(s, (at[0], at[1])) > 0.0)
            .collect();
        let main = innermost(&now);
        if let Some(m) = main {
            let apart: Vec<&&Step> = now.iter().filter(|s| beside(s, m)).collect();
            for s in &apart {
                *out.beside.entry(name(&s.step, &s.make)).or_default() += secs;
            }
            if apart.is_empty() {
                let one = out.alone.entry(name(&m.step, &m.make));
                one.or_insert((0.0, waits(&m.step, &m.make))).0 += secs;
            }
            let on = std::iter::once(m).chain(apart.into_iter().copied());
            moments.push((secs, on.collect()));
        }
        let row = main.map(|m| name(&m.step, &m.make));
        if let Some(last) = told_as.last_mut().filter(|l| l.0 == row) {
            last.1 += secs;
            last.3[1] = main.map_or("", |m| m.step.as_str());
        } else {
            let (make, step) = main.map_or(("", ""), |m| (&m.make, &m.step));
            told_as.push((row, secs, make, [step; 2]));
        }
    }
    out.sides = side_by_side(&moments);
    let edited = w.calls.iter().any(|c| writes(&c.command));
    let main = main_ones(&w.calls);
    // what a command ran before its `make` or after it, and the words for it
    let script = |c: &Call| !own.is_empty() && (of(c).any() || of(c).unread);
    let beside = main
        .iter()
        .filter(|c| !targets(&c.command).is_empty() || script(c));
    let beside = beside.filter_map(|c| {
        // the row is of what stood beside alone, and not of the `make`
        let own = Call {
            command: beside_make(&c.command)?,
            ..(*c).clone()
        };
        let edits = changes_files(&own.command);
        let why = if edits {
            CHANGING.to_owned()
        } else {
            why::why(&own, words)
        };
        let command = by_program(&own).then_some(c.command.as_str());
        Some((on_page(&own, &why), why::why(c, words), command))
    });
    let beside = beside.last().map(|(row, ran, command)| {
        if let Some(command) = command {
            out.hold(&row, command);
        }
        (row, ran)
    });
    // a command that no step tells has its row by its purpose, and its own line behind that
    for c in main.iter().filter(|c| by_program(c)) {
        out.hold(&on_page(c, &why::why(c, words)), &c.command);
    }
    // a wait that stands beside a `make` ran as long as what it waited for
    let waited = main
        .iter()
        .any(|c| !targets(&c.command).is_empty() && waits_beside(&c.command));
    let beside = beside.or_else(|| {
        let words = "waiting for something else to end".to_owned();
        waited.then(|| (words.clone(), words))
    });
    // what the commands of a call that stand after its last `make` are called, of a gap from `from` to `to` that they filled
    let after = |from: f64, to: f64| {
        let filled = main.iter().filter(|c| {
            let asked = targets(&c.command);
            let mut its = own.iter().filter(|s| asked.contains(&s.make)).peekable();
            let ended = its.peek().is_some() && its.all(|s| s.span.1 <= from + OVERLAP);
            ended && c.t1.is_some_and(|end| end >= f64::midpoint(from, to))
        });
        let mut each: Vec<String> = filled.flat_map(|c| after_make(&c.command)).collect();
        each.dedup();
        let named: Vec<String> = each.iter().take(3).map(|p| format!("`{p}`")).collect();
        let more = match each.len() {
            0 => return None,
            n if n > 3 => format!(" and {} more", n - 3),
            _ => String::new(),
        };
        let named = named.join(", ");
        Some(format!(
            "the commands that follow the `make`: {named}{more}"
        ))
    };
    let mut began = w.span.0;
    for (i, (row, secs, ..)) in told_as.iter().enumerate() {
        let from = began;
        began += secs;
        let mut gap = None;
        let side = |at: Option<usize>| at.and_then(|n| told_as.get(n)).and_then(|t| t.0.clone());
        let make = |at: Option<usize>| at.and_then(|n| told_as.get(n)).map(|t| t.2);
        // nothing of one run stands between two others' steps, nor between two runs of one `make`
        let apart = make(i.checked_sub(1)) != make(Some(i + 1))
            || i > 0
                && told_as
                    .get(i + 1)
                    .is_some_and(|next| names::two_runs(told_as[i - 1].3[1], next.3[0]));
        let mut said = None;
        let row = row.clone().unwrap_or_else(|| {
            let mut each: Vec<String> = main.iter().map(|c| short::called(c, words)).collect();
            each.sort();
            each.dedup();
            said = Some(each.join(", and "));
            let saved = if edited {
                "saving the edits and starting the `make` command"
            } else {
                names::STARTING
            };
            let last = side(i.checked_sub(1));
            let follow = || after(from, from + secs);
            if let Some(row) = last.filter(|_| beside.is_none()).and_then(|_| follow()) {
                said = None;
                return row;
            }
            match (side(i.checked_sub(1)), side(Some(i + 1))) {
                (None, None) if beside.is_some() => {
                    let (row, ran) = beside.clone().unwrap_or_default();
                    said = Some(ran);
                    row
                }
                (None, None) => {
                    let mut each: Vec<String> = main
                        .iter()
                        .map(|c| on_page(c, &why::why(c, words)))
                        .collect();
                    each.sort();
                    each.dedup();
                    let row = each.join(BESIDE);
                    if each.len() > 1 {
                        let mut side = Side {
                            secs: *secs,
                            rows: Rows::from([(row.clone(), *secs)]),
                            ..Side::default()
                        };
                        for c in &main {
                            *side
                                .each
                                .entry(on_page(c, &why::why(c, words)))
                                .or_default() += c.t1.unwrap_or(c.t0) - c.t0;
                        }
                        out.sides.push(side);
                    }
                    row
                }
                (None, _) | (_, None) if beside.is_some() => {
                    let (row, ran) = beside.clone().unwrap_or_default();
                    out.apart.push((ran.clone(), *secs, i == 0));
                    said = Some(ran);
                    row
                }
                (Some(_), Some(_)) if apart && beside.is_some() => {
                    let (row, ran) = beside.clone().unwrap_or_default();
                    said = Some(ran);
                    row
                }
                (last, next) => {
                    let what = match (last, next) {
                        (None, _) => Some(saved),
                        (_, None) => Some("the command's output going back to the model"),
                        // no step of one run leads to another's
                        _ if apart => None,
                        _ => names::gap(told_as[i - 1].3[1], told_as[i + 1].3[0]),
                    };
                    let what = what.filter(|_| *secs <= names::GAP_S);
                    gap = Some(what.is_none());
                    // to the thousandth of a second, as the log's own times are
                    let unknown = || format!("{UNKNOWN}{AT}{}", fixed(from, 3));
                    what.map_or_else(unknown, str::to_owned)
                }
            }
        });
        if let Some(unknown) = gap {
            out.unnamed += secs;
            out.unknown += if unknown { *secs } else { 0.0 };
        }
        if let Some(said) = said {
            out.plain.insert(row.clone(), said);
        }
        *out.rows.entry(row).or_default() += secs;
    }
}

// Lays each turn of `agent` to the one piece that it began in: its first row stands after the answer before it and no later than its own
// calls, so that is the thinking before them. The pieces lie end to end, so none is counted twice or lost.
fn count_turns(agent: &Agent, pieces: &mut [(Option<Kind>, Stretch)]) {
    for turn in &agent.turns {
        let mut each = pieces.iter_mut().map(|p| &mut p.1);
        if let Some(s) = each.find(|s| s.secs() > 0.0 && s.span.1 >= turn.at) {
            s.turns += 1;
            if let Some(why) = s.whys.first_mut() {
                why.turns += 1;
            }
        }
    }
}

// Lays each compile and test run of `steps` to the one piece that it began in, as [`count_turns`] does a turn.
fn count_made(steps: &[&Step], pieces: &mut [(Option<Kind>, Stretch)]) {
    for (at, made) in made(steps) {
        let mut each = pieces.iter_mut().map(|p| &mut p.1);
        if let Some(s) = each.find(|s| s.secs() > 0.0 && s.span.1 > at) {
            s.made += made;
            if let Some(why) = s.whys.first_mut() {
                why.made += made;
            }
        }
    }
}

// Whether a hand-in began within `span`, by the first of its run's `steps`: one that a script asks for is no `make` of the command's own, and
// the task then said that its hand-in took no time.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
fn hands_in(steps: &[&Step], span: (f64, f64)) -> bool {
    let of = steps.iter().filter(|s| s.make == "builder-done");
    let mut first: BTreeMap<Option<u64>, f64> = BTreeMap::new();
    for s in of {
        let at = first.entry(s.run).or_insert(s.span.0);
        *at = at.min(s.span.0);
    }
    first.into_values().any(|at| at >= span.0 && at < span.1)
}

// The builder `agent` told by its `steps`; `others`, the agents under it, ran beside.
pub fn stretches(
    agent: &Agent,
    steps: &[&Step],
    others: &[&Agent],
    (scripts, helps): (&Scripts, &Helps),
) -> Vec<Stretch> {
    let (lo, hi) = clock(agent);
    // each piece with the kind of what it is on the way to: none for a read once the work began, till what follows says
    let mut pieces: Vec<(Option<Kind>, Stretch)> = Vec::new();
    let (mut at, mut began) = (lo, false);
    for w in windows(agent) {
        let asks = w.calls.iter().map(|c| hands(&c.command, scripts));
        let (hand, brings) = asks.fold((false, false), |a, b| (a.0 || b.0, a.1 || b.1));
        let kind = match w.kind() {
            _ if hands_in(steps, w.span) && (hand || !brings) => Kind::HandIn,
            Kind::Own if brings && !hand => Kind::Onto,
            kind => kind,
        };
        began |= kind != Kind::Read;
        let of = Some(kind).filter(|k| *k != Kind::Read || !began);
        let mut thought = Stretch::new(kind, (at, w.span.0.max(at)));
        let ran_too = [Kind::HandIn, Kind::Check, Kind::Onto, Kind::Own, Kind::Wait];
        let ran_too = ran_too.contains(&kind);
        let edited = ran_too && w.calls.iter().any(|c| edits(c) || writes(&c.command));
        let on = if edited { Kind::Write } else { kind };
        thought.rows.insert(wrote(on, &w.calls), thought.secs());
        if on == Kind::Write {
            let wrote = w.calls.iter().filter(|c| edits(c) || writes(&c.command));
            thought.edits.extend(wrote.cloned());
        }
        thought.went_on(steps);
        thought.whys.push(Why::of(&thought, None, None));
        pieces.push((of.map(|_| on), thought));
        let mut ran = Stretch::new(kind, (w.span.0.max(at), w.span.1.max(at)));
        run(&w, steps, (scripts, helps), &mut ran);
        // the longest of them is what its seconds went on
        let took = |c: &Call| c.t1.unwrap_or(c.t0) - c.t0;
        let main = main_ones(&w.calls).into_iter();
        let main = main.max_by(|a, b| took(a).total_cmp(&took(b)));
        let said = main.filter(|_| kind == Kind::Own);
        let said = said.map(|c| why::why(c, (scripts, helps)));
        // what else ran in the same moments, of what a reader would call work
        for c in &w.calls {
            let work =
                [Kind::Own, Kind::Check, Kind::HandIn, Kind::Onto].contains(&super::calls::kind(c));
            if work && main.is_some_and(|m| m.id != c.id) && targets(&c.command).is_empty() {
                let words = why::why(c, (scripts, helps));
                if said.as_ref() != Some(&words) {
                    *ran.beside.entry(words.clone()).or_default() += took(c);
                    // a group that holds the commands themselves tells it already
                    if ran.sides.is_empty() {
                        *ran.outside.entry(words).or_default() += took(c);
                    }
                }
            }
        }
        // a look on the way to a command is told with that command
        let asked = main.filter(|_| kind != Kind::Read).cloned();
        ran.whys.push(Why::of(&ran, said, asked));
        ran.ran = true;
        at = ran.span.1;
        ran.calls = w.calls;
        pieces.push((of, ran));
    }
    let mut last = Stretch::new(Kind::Report, (at, hi.max(at)));
    last.rows.insert(wrote(Kind::Report, &[]), last.secs());
    last.went_on(steps);
    pieces.push((Some(Kind::Report), last));
    count_turns(agent, &mut pieces);
    count_made(steps, &mut pieces);
    for (_, piece) in &mut pieces {
        piece.stood_by(others);
        piece.grouped();
    }
    let mut next = Kind::Report;
    for (kind, piece) in pieces.iter_mut().rev() {
        // nothing is read for a wait: what stands before one is reading of its own
        let on_the_way = if next == Kind::Wait { Kind::Read } else { next };
        next = kind.unwrap_or(on_the_way);
        piece.kind = next;
    }
    let mut out: Vec<Stretch> = Vec::new();
    for (_, piece) in pieces {
        let another = |l: &Stretch| {
            piece.kind == Kind::Check && l.ran && l.calls.iter().any(|c| kind(c) == Kind::Check)
        };
        match out.last_mut() {
            Some(l) if l.kind == piece.kind && !another(l) => l.take(piece),
            _ => out.push(piece),
        }
    }
    // however short, each is told: one with no time at all is none
    out.retain(|s| s.secs() > 0.0);
    for s in &mut out {
        for row in s.rows.keys().chain(s.beside.keys()) {
            let target = row.split_once("`make ").and_then(|r| r.1.split('`').next());
            if let Some(target) = target.filter(|_| !s.plain.contains_key(row)) {
                s.plain.insert(row.clone(), short::asked(target, helps));
            }
        }
    }
    out
}

// What a turn's calls got back, by the call's id: the text, and whether it was an error.
pub type Answers = HashMap<String, (String, bool)>;

// The words of `text` that name something: a path, a file, an identifier.
fn names_in(text: &str) -> impl Iterator<Item = &str> {
    let apart = |c: char| !(c.is_ascii_alphanumeric() || "_-./".contains(c));
    let names = |w: &&str| w.len() > 5 && w.contains(['/', '.', '_', '-']) && !w.starts_with('-');
    text.split(apart).filter(names)
}

fn agent_calls(calls: &[&Call]) -> Vec<Call> {
    calls.iter().map(|c| (*c).clone()).collect()
}

// THE TURNS ONE COMMAND COULD HAVE DONE: each turn's number, what it did, and what it waited for, or none where it could have gone with the
// turn before. It waited where that turn's answer first showed a name it uses or the lines it reads ([`gave_lines`]), came back red, or was
// a run whose end decides what is next; and an edit waits for what was read. A turn with no call of its own is none.
// `called` has the words of each command by its call's id, where they are known.
pub fn turns(
    agent: &Agent,
    answers: &Answers,
    called: &HashMap<String, String>,
) -> Vec<(usize, String, Option<String>)> {
    let mut out = Vec::new();
    let mut before: Option<(Vec<&Call>, String, String)> = None;
    let mut said = String::new();
    for (n, turn) in agent.turns.iter().enumerate() {
        let of = |c: &&Call| c.t0 >= turn.at && c.t0 <= turn.to;
        let calls: Vec<&Call> = agent.calls.iter().filter(of).collect();
        let Some(one) = calls.first() else {
            continue;
        };
        let kinds = |of: &[&Call]| of.iter().map(|c| kind(c)).min().unwrap_or(Kind::Read);
        let now = kinds(&calls);
        let asked: String = calls
            .iter()
            .map(|c| c.command.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if let Some((last, search, text)) = &before {
            let was = kinds(last);
            let first = last.first().map_or("", |c| c.command.as_str());
            let on = targets(first).first().map_or_else(
                || "the command before".to_owned(),
                |t| format!("`make {t}`"),
            );
            let red = last.iter().any(|c| answers.get(&c.id).is_some_and(|a| a.1));
            let shown = names_in(&asked).any(|w| text.contains(w) && !said.contains(w));
            let written = [Kind::Write, Kind::Plan, Kind::Report];
            let waited = if red {
                Some(format!("the answer of {on}, which had failed"))
            } else if was == Kind::Read && now != Kind::Read {
                Some("what it had read".to_owned())
            } else if was == Kind::Read && shown {
                Some("a name that the turn before first showed".to_owned())
            } else if was == Kind::Read && gave_lines(&asked, (search, text), &said) {
                Some("the line numbers that the turn before first showed".to_owned())
            } else if was == Kind::Read || written.contains(&was) {
                None
            } else {
                Some(format!("the end of {on}"))
            };
            let line = match now {
                Kind::Read => match why::changed(&calls).first() {
                    Some(name) => format!("reading `{}`", why::file(name)),
                    None => "reading and searching files".to_owned(),
                },
                Kind::Write | Kind::Plan | Kind::Report if edits(one) => {
                    // a turn is the model's own already
                    let on = wrote(now, &agent_calls(&calls));
                    on.trim_start_matches("the model ").to_owned()
                }
                _ => called
                    .get(&one.id)
                    .cloned()
                    .unwrap_or_else(|| short::called(one, (&Scripts::new(), &Helps::new()))),
            };
            out.push((n + 1, line, waited));
            said.push_str(text);
            said.push_str(first);
        }
        let text = calls
            .iter()
            .filter_map(|c| answers.get(&c.id))
            .map(|a| a.0.as_str());
        let text = text.collect::<Vec<_>>().join("\n");
        before = Some((calls, asked, text));
    }
    out
}

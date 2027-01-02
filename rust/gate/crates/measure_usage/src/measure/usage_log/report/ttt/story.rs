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

use std::cell::OnceCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Display;

use super::super::super::super::events::fixed;
use super::super::super::read::{Agent, Call};
use super::calls::{
    after_make, beside_make, by_program, changes_files, earlier, edits, hands, kind, main_ones,
    on_page, targets, waits_beside, writes, Asked, Kind, Scripts,
};
use super::given::gave_lines;
use super::names::{self, name, waits, Helps, Waits};
use super::overlap::OVERLAP;
use super::sides::{add, clocked, side_by_side, Side};
use super::steps::{made, Made, Step};
use super::words::{put, said as word, several};
use super::{script, short, whole, why, REST};

// What stands after the word for a second that nothing tells (`unknown` of the commands), which has no word of the steps beside it: some 40 lines that quoted both were the hardest on the page to
// read (the GM, 2026-12-30, S3124: "can you make the long lines easier to read"). Its row is that word and, past this, when it began, so that each
// gap can be counted; [`Stretch::shown`] drops that.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
const AT: char = '@';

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
    ran: bool,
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
    fn went_on(&mut self, steps: &[&Step]) {
        let span = self.span;
        self.ran_beside(within(steps.iter().copied(), span));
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

    fn ran_beside(&mut self, each: impl IntoIterator<Item = (String, (f64, f64))>) {
        let [clock, added] = clocked(each);
        add(&mut self.beside, clock.clone());
        add(&mut self.outside, clock);
        add(&mut self.added, added);
    }

    // The agents `others` that stood while this piece ran.
    fn stood_by(&mut self, others: &[&Agent]) {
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
    fn grouped(&mut self) {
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

// The files that `calls` write, by their names alone.
fn files(calls: &[Call]) -> String {
    let edited = calls.iter().filter(|c| c.tool != "Bash");
    let edited = edited.filter(|c| ["Edit", "Write"].contains(&c.tool.as_str()));
    let mut names: Vec<&str> = edited
        .filter_map(|c| match c.command.rsplit('/').next() {
            // named by a session's id, which tells a reader nothing
            Some(_) if c.command.contains("karo-handoffs/") => Some(word("model", "notes")),
            name => name,
        })
        .collect();
    names.dedup();
    if names.is_empty() {
        word("model", "the-edits").to_owned()
    } else {
        names.join(", ")
    }
}

// What the thinking before a command wrote, said to be the model's: no command ran then.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
fn wrote(kind: Kind, calls: &[Call]) -> String {
    let has = |text: &str| calls.iter().any(|c| c.command.contains(text));
    let said = match kind {
        Kind::Write | Kind::Plan => return put("model", "files", &[("files", &files(calls))]),
        // `choosing which files to read` was taken for a step of Claude Code's (the GM, 2026-12-31, S3222)
        Kind::Read => word("model", "looking"),
        Kind::Check => word("model", "check"),
        Kind::HandIn if has("karo-reports") => word("model", "report-hand-in"),
        Kind::HandIn if has("MSG=") => word("model", "commit"),
        Kind::HandIn => word("model", "hand-in"),
        Kind::Onto => word("model", "onto"),
        Kind::File => word("model", "file"),
        Kind::Report => word("model", "report"),
        Kind::Review => word("model", "review"),
        Kind::Own => word("model", "own"),
        // no call is of what came before the first
        Kind::Wait | Kind::Brief | Kind::Start | Kind::Ready => word("model", "wait"),
    };
    said.to_owned()
}

fn overlap(s: &Step, (a, b): (f64, f64)) -> f64 {
    s.span.1.min(b) - s.span.0.max(a)
}

// Those of `steps` that ran within `span`, by their names, each the part of its time in it.
fn within<'a>(
    steps: impl Iterator<Item = &'a Step>,
    span: (f64, f64),
) -> Vec<(String, (f64, f64))> {
    let on = steps.filter(|s| overlap(s, span) > 0.0);
    let part = |s: &Step| (s.span.0.max(span.0), s.span.1.min(span.1));
    on.map(|s| (name(&s.step, &s.make), part(s))).collect()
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
        // a signal's two lines are written one after the other, that of the crate some hundredths of a second after its group's
        || inner.is_again(outer)
}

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

// The shared cache's span over a build.
const ENVELOPE: &str = "shared-build";

// The step that a moment is booked to of those `on`: a wait for a slot, for nothing is done in it, else the shortest. The shared cache's
// span over a build ([`ENVELOPE`]) is none: it stands from its server's start to its stop around every step of the run, so a second it
// alone covers is a gap, told as other gaps are. Starting and stopping the server take under two seconds of it (S3502).
fn innermost<'a>(on: &[&'a Step]) -> Option<&'a Step> {
    let waits = on.iter().find(|s| s.step == "slot-wait");
    // a cache's other step stands around a compile, and is told where nothing else is
    let least = || {
        on.iter().filter(|s| s.step != ENVELOPE).min_by(|a, b| {
            (a.is_cache(), a.secs())
                .partial_cmp(&(b.is_cache(), b.secs()))
                .unwrap_or(Ordering::Equal)
        })
    };
    waits.or_else(least).copied()
}

// The window `w` run, `steps` those of the builder.
fn run(
    w: &Window,
    (steps, first): (&[&Step], &HashMap<u64, f64>),
    (words, whys): ((&Scripts, &Helps), &Whys),
    out: &mut Stretch,
) {
    let of = |c: &Call| Asked::of(&c.command, words.0);
    let on = steps.iter().copied().filter(|s| overlap(s, w.span) > 0.0);
    let on: Vec<&Step> = on.collect();
    // what the calls asked for is told of a step alone
    let calls = w.calls.iter().filter(|_| !on.is_empty());
    let asked: Vec<Asked> = calls.map(of).collect();
    let ours = |s: &&Step| {
        let from = s.run.map_or(s.span.0, |run| first[&run]);
        asked.iter().any(|a| a.started(&s.make, from >= w.span.0))
    };
    let (own, others): (Vec<&Step>, Vec<&Step>) = on.into_iter().partition(ours);
    out.ran_beside(within(others.into_iter(), w.span));
    count_done(w, &own, out);
    let (told_as, moments) = pieces_of(w, &own, out);
    out.sides = side_by_side(&moments);
    let edited = w.calls.iter().any(|c| writes(&c.command));
    let main = main_ones(&w.calls);
    let beside = beside_row(&own, &main, (words, whys), &of, out);
    // a command that no step tells has its row by its purpose, and its own line behind that
    for c in main.iter().filter(|c| by_program(c)) {
        out.hold(&on_page(c, whys.of(c)), &c.command);
    }
    // a wait that stands beside a `make` ran as long as what it waited for
    let waited = main
        .iter()
        .any(|c| !targets(&c.command).is_empty() && waits_beside(&c.command));
    let beside = beside.or_else(|| {
        let words = word("waits", "something").to_owned();
        waited.then(|| (words.clone(), words))
    });
    let asked = main.iter().map(|c| targets(&c.command)).collect();
    let around = Around {
        asked,
        called: OnceCell::new(),
        told_as: &told_as,
        own: &own,
        main: &main,
        beside,
        edited,
        words,
        whys,
    };
    around.rows_told(w.span.0, out);
}

// Each piece of the window by its row, none for a gap: its seconds, the make it is of, and its first and last step.
type Piece<'a> = (Option<String>, f64, &'a str, [&'a str; 2]);

// Each step of `own` that ended in the window counted into what the stretch did.
fn count_done(w: &Window, own: &[&Step], out: &mut Stretch) {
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
}

// The window cut at its steps' edges into pieces, and the steps that ran at each moment of them, with their seconds.
fn pieces_of<'a>(
    w: &Window,
    own: &[&'a Step],
    out: &mut Stretch,
) -> (Vec<Piece<'a>>, Vec<(f64, Vec<&'a Step>)>) {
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
            let names: BTreeSet<String> = apart.iter().map(|s| name(&s.step, &s.make)).collect();
            add(
                &mut out.beside,
                names.into_iter().map(|n| (n, secs)).collect(),
            );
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
    (told_as, moments)
}

// The row of what a command ran before its `make` or after it, and the words for it.
fn beside_row(
    own: &[&Step],
    main: &[&Call],
    (words, whys): ((&Scripts, &Helps), &Whys),
    of: &dyn Fn(&Call) -> Asked,
    out: &mut Stretch,
) -> Option<(String, String)> {
    let script = |c: &Call| !own.is_empty() && (of(c).any() || of(c).unread);
    let beside = main
        .iter()
        .filter(|c| !targets(&c.command).is_empty() || script(c));
    let mut beside = beside.filter_map(|c| {
        // the row is of what stood beside alone, and not of the `make`
        let own = Call {
            command: beside_make(&c.command)?,
            ..(*c).clone()
        };
        let edits = changes_files(&own.command);
        let why = if edits {
            word("purposes", "by-command").to_owned()
        } else {
            why::why(&own, words)
        };
        let command = by_program(&own).then_some(c.command.as_str());
        Some((on_page(&own, &why), whys.of(c).to_owned(), command))
    });
    beside.next_back().map(|(row, ran, command)| {
        if let Some(command) = command {
            out.hold(&row, command);
        }
        (row, ran)
    })
}

// What the rows of the window's pieces are named from.
struct Around<'a> {
    // the makes that each of `main` asks, and what all of them are called: found once for the window, each of whose gaps wants both (S3613)
    asked: Vec<Vec<String>>,
    called: OnceCell<String>,
    told_as: &'a [Piece<'a>],
    own: &'a [&'a Step],
    main: &'a [&'a Call],
    beside: Option<(String, String)>,
    edited: bool,
    words: (&'a Scripts<'a>, &'a Helps),
    whys: &'a Whys<'a>,
}

// What each call of a window was for, each found once: its rows, its name and the words of its step all ask it (S3653).
struct Whys<'a> {
    words: (&'a Scripts<'a>, &'a Helps),
    each: Vec<(&'a Call, OnceCell<String>)>,
}

impl<'a> Whys<'a> {
    fn new(calls: &'a [Call], words: (&'a Scripts<'a>, &'a Helps)) -> Self {
        let each = calls.iter().map(|c| (c, OnceCell::new())).collect();
        Self { words, each }
    }

    // That of `call`, one of the window's own and no copy of one.
    fn of(&self, call: &Call) -> &str {
        let held = self.each.iter().find(|(c, _)| std::ptr::eq(*c, call));
        held.map_or("", |(c, said)| said.get_or_init(|| why::why(c, self.words)))
    }
}

// A row of a gap: its name, the words said of it, and whether it is a gap no name was found for.
struct Gap {
    row: String,
    said: Option<String>,
    unknown: Option<bool>,
}

impl Around<'_> {
    // what the commands of a call that stand after its last `make` are called, of a gap from `from` to `to` that they filled
    fn after(&self, from: f64, to: f64) -> Option<String> {
        let filled = self.main.iter().zip(&self.asked).filter(|(c, asked)| {
            let mut its = self
                .own
                .iter()
                .filter(|s| asked.contains(&s.make))
                .peekable();
            let ended = its.peek().is_some() && its.all(|s| s.span.1 <= from + OVERLAP);
            ended && c.t1.is_some_and(|end| end >= f64::midpoint(from, to))
        });
        let mut each: Vec<String> = filled.flat_map(|(c, _)| after_make(&c.command)).collect();
        each.dedup();
        let named: Vec<String> = each.iter().take(3).map(|p| format!("`{p}`")).collect();
        let named = named.join(", ");
        match each.len() {
            0 => None,
            n if n > 3 => {
                let with: [(&str, &dyn Display); 2] = [("names", &named), ("n", &(n - 3))];
                Some(put("commands", "after-make-more", &with))
            }
            _ => Some(put("commands", "after-make", &[("names", &named)])),
        }
    }

    // What the window's commands are called, those side by side as one.
    fn called(&self) -> String {
        let all = self.called.get_or_init(|| {
            let each = self
                .main
                .iter()
                .map(|c| short::called_as(c, self.words.1, || self.whys.of(c).to_owned()));
            let mut each: Vec<String> = each.collect();
            each.sort();
            each.dedup();
            each.join(word("joins", "both"))
        });
        all.clone()
    }

    // Each piece laid to its row, from `began`.
    fn rows_told(&self, began: f64, out: &mut Stretch) {
        let told_as = self.told_as;
        let mut began = began;
        for (i, (row, secs, ..)) in told_as.iter().enumerate() {
            let from = began;
            began += secs;
            let gap = match row {
                Some(row) => Gap {
                    row: row.clone(),
                    said: None,
                    unknown: None,
                },
                None => self.gap(i, from, *secs, out),
            };
            if let Some(unknown) = gap.unknown {
                out.unnamed += secs;
                out.unknown += if unknown { *secs } else { 0.0 };
            }
            if let Some(said) = gap.said {
                out.plain.insert(gap.row.clone(), said);
            }
            *out.rows.entry(gap.row).or_default() += secs;
        }
    }

    // The row of a gap of `secs` that stands between no named pieces: its own commands, laid side by side where they are several.
    fn both(&self, secs: f64, out: &mut Stretch) -> String {
        let named = |c: &Call| on_page(c, self.whys.of(c));
        let mut each: Vec<String> = self.main.iter().map(|c| named(c)).collect();
        each.sort();
        each.dedup();
        let row = each.join(word("joins", "beside"));
        if each.len() > 1 {
            let span = |c: &Call| (c.t0, c.t1.unwrap_or(c.t0));
            let [each, added] = clocked(self.main.iter().map(|c| (named(c), span(c))));
            out.sides.push(Side {
                secs,
                each,
                added,
                rows: Rows::from([(row.clone(), secs)]),
                ..Side::default()
            });
        }
        row
    }

    // The row of the gap that is piece `i`, of `secs` from `from`.
    fn gap(&self, i: usize, from: f64, secs: f64, out: &mut Stretch) -> Gap {
        let (told_as, beside) = (self.told_as, &self.beside);
        let side = |at: Option<usize>| at.and_then(|n| told_as.get(n)).and_then(|t| t.0.clone());
        let make = |at: Option<usize>| at.and_then(|n| told_as.get(n)).map(|t| t.2);
        // nothing of one run stands between two others' steps, nor between two runs of one `make`
        let apart = make(i.checked_sub(1)) != make(Some(i + 1))
            || i > 0
                && told_as
                    .get(i + 1)
                    .is_some_and(|next| names::two_runs(told_as[i - 1].3[1], next.3[0]));
        let mut gap = None;
        let mut said;
        let row = 'row: {
            said = Some(self.called());
            let saved = if self.edited {
                word("commands", "saving-starting")
            } else {
                names::starting()
            };
            let last = side(i.checked_sub(1));
            let follow = || self.after(from, from + secs);
            if let Some(row) = last.filter(|_| beside.is_none()).and_then(|_| follow()) {
                said = None;
                break 'row row;
            }
            match (side(i.checked_sub(1)), side(Some(i + 1))) {
                (None, None) if beside.is_some() => {
                    let (row, ran) = beside.clone().unwrap_or_default();
                    said = Some(ran);
                    row
                }
                (None, None) => self.both(secs, out),
                (None, _) | (_, None) if beside.is_some() => {
                    let (row, ran) = beside.clone().unwrap_or_default();
                    out.apart.push((ran.clone(), secs, i == 0));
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
                        (_, None) => Some(word("commands", "output")),
                        // no step of one run leads to another's
                        _ if apart => None,
                        _ => names::gap(told_as[i - 1].3[1], told_as[i + 1].3[0]),
                    };
                    let what = what.filter(|_| secs <= names::GAP_S);
                    gap = Some(what.is_none());
                    // to the thousandth of a second, as the log's own times are
                    let unknown =
                        || format!("{}{AT}{}", word("commands", "unknown"), fixed(from, 3));
                    what.map_or_else(unknown, str::to_owned)
                }
            }
        };
        Gap {
            row,
            said,
            unknown: gap,
        }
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
    // when each run began, by the first of its steps
    let mut first: HashMap<u64, f64> = HashMap::new();
    for s in steps {
        if let Some(run) = s.run {
            let at = first.entry(run).or_insert(s.span.0);
            *at = at.min(s.span.0);
        }
    }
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
        let whys = Whys::new(&w.calls, (scripts, helps));
        run(&w, (steps, &first), ((scripts, helps), &whys), &mut ran);
        // the longest of them is what its seconds went on
        let took = |c: &Call| c.t1.unwrap_or(c.t0) - c.t0;
        let main = main_ones(&w.calls).into_iter();
        let main = main.max_by(|a, b| took(a).total_cmp(&took(b)));
        let said = main.filter(|_| kind == Kind::Own);
        let said = said.map(|c| whys.of(c).to_owned());
        // what else ran in the same moments, of what a reader would call work
        let mut too = Vec::new();
        for c in &w.calls {
            let work =
                [Kind::Own, Kind::Check, Kind::HandIn, Kind::Onto].contains(&super::calls::kind(c));
            if work && main.is_some_and(|m| m.id != c.id) && targets(&c.command).is_empty() {
                let words = whys.of(c).to_owned();
                if said.as_ref() != Some(&words) {
                    too.push((words, (c.t0, c.t1.unwrap_or(c.t0))));
                }
            }
        }
        if ran.sides.is_empty() {
            ran.ran_beside(too);
        } else {
            // a group that holds the commands themselves tells it already
            let [clock, _] = clocked(too);
            add(&mut ran.beside, clock);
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
                || word("turns", "before").to_owned(),
                |t| put("turns", "make", &[("make", t)]),
            );
            let red = last.iter().any(|c| answers.get(&c.id).is_some_and(|a| a.1));
            let shown = names_in(&asked).any(|w| text.contains(w) && !said.contains(w));
            let written = [Kind::Write, Kind::Plan, Kind::Report];
            let waited = if red {
                Some(put("turns", "failed", &[("what", &on)]))
            } else if was == Kind::Read && now != Kind::Read {
                Some(word("turns", "read").to_owned())
            } else if was == Kind::Read && shown {
                Some(word("turns", "name").to_owned())
            } else if was == Kind::Read && gave_lines(&asked, (search, text), &said) {
                Some(word("turns", "lines").to_owned())
            } else if was == Kind::Read || written.contains(&was) {
                None
            } else {
                Some(put("turns", "end", &[("what", &on)]))
            };
            let line = match now {
                Kind::Read => match why::changed(&calls).first() {
                    Some(name) => put("turns", "reading", &[("file", &why::file(name))]),
                    None => word("commands", "read").to_owned(),
                },
                Kind::Write | Kind::Plan | Kind::Report if edits(one) => {
                    // a turn is the model's own already
                    let on = wrote(now, &agent_calls(&calls));
                    let who = word("model", "who");
                    on.strip_prefix(who).unwrap_or(&on).to_owned()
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

#[cfg(test)]
mod tests {
    use super::super::super::super::read::Turn;
    use super::{count_made, count_turns, Agent, Kind, Step, Stretch};

    // Catches a turn or a compile lost where its piece holds no words of why.
    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn a_piece_with_no_why_counts_its_turns_and_compiles() {
        let mut pieces = [(None, Stretch::new(Kind::Check, (0.0, 10.0)))];
        let agent = Agent {
            head: super::super::super::super::read::Head::Other,
            kind: String::new(),
            sid: String::new(),
            turns: vec![Turn::default()],
            calls: Vec::new(),
        };
        count_turns(&agent, &mut pieces);
        let late = Turn {
            at: 100.0,
            ..Turn::default()
        };
        count_turns(
            &Agent {
                turns: vec![late],
                ..agent
            },
            &mut pieces,
        );
        assert_eq!(pieces[0].1.turns, 1);
        let build = Step {
            span: (1.0, 5.0),
            step: "build".to_owned(),
            compiled: 1,
            ..Step::default()
        };
        let before = format!("{:?}", pieces[0].1.made);
        count_made(&[&build], &mut pieces);
        assert_ne!(format!("{:?}", pieces[0].1.made), before);
        let after = Step {
            span: (50.0, 55.0),
            ..build
        };
        count_made(&[&after], &mut pieces);
    }
}

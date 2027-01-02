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

use super::super::super::read::{Agent, Call};
use super::calls::{
    by_program, edits, hands, kind, main_ones, on_page, targets, waits_beside, writes, Asked, Kind,
    Scripts,
};
use super::given::gave_lines;
use super::names::{self, name, waits, Helps};
use super::overlap::OVERLAP;
use super::sides::{add, clocked, side_by_side};
use super::steps::{made, Step};
use super::words::{put, said as word};
use super::{short, why};

mod rows;
mod stretch;
use rows::{beside_row, Around, Whys};
pub use stretch::{is_gap, Did, Rows, Stretch, Why};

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

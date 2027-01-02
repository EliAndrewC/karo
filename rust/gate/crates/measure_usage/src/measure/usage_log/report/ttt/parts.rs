// WHAT EACH STEP OF A TOLD TASK WAS FOR, in the short report's words (S3061), as the GM asked for them on 2026-12-30: a check is told by what
// it did, never by a number; an edit of the code by why it was made; a command by what it was for; a wait by what it waited for.
//
// WHY AN EDIT WAS MADE is read from what came before it: the first is the first version; one after a check that came back red mends what
// that found, till the next check; one after the plan review's answer is made for it; tests alone are tests. Where none of these holds it
// is told by the builder's own words, else as more of the change.
//
// EACH IS A STEP OF ITS OWN (S3083), in the order that they happened, however short: a run that its builder asked for again after it was cut off
// at its time limit is one step with it, and nothing else is laid together here.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use super::super::super::activity::runs_suites;
use super::super::super::read::Call;
use super::calls::{earlier, edits, kind, only_brings, targets, unsaid, writes, Kind, CHECKS};
use super::steps::Made;
use super::story::{Answers, Did, Rows, Stretch, Why};
use super::told::NoTest;
use super::why::{changed, of_tests, own_words};
use super::words::{put, said, several};
use super::{cut_off, tested, Whole};

// The seconds past which what a check's command ran beside its `make` is a step: under it the `make` was only starting.
// PROCESS: GUESS (a make target's own start takes some tenths of a second)
const APART_S: f64 = 1.0;

// What a check did.
#[derive(Debug, Clone, Default)]
pub struct Checks {
    did: Did,
    ran: usize,
    // Whether tests ran whose number no answer says, whether one came back red with no test failed, and why no test ran.
    unsaid: bool,
    refused: bool,
    // What stopped it, each once, and whether it was stopped before it compiled.
    stops: Vec<Stop>,
    early: bool,
    why: Option<NoTest>,
    // Whether they only asked about the guards' messages.
    messages: bool,
    // Whether its command first brought the work onto `staging`, and whether what did not compile was tests alone.
    onto: bool,
    tests: bool,
    // Whether its last call was cut off before the run's end.
    cut: bool,
}

impl Checks {
    fn of(s: &Stretch, answers: &Answers) -> Self {
        let mut out = Self {
            did: s.did.clone(),
            ..Self::default()
        };
        let asked: Vec<String> = s.calls.iter().flat_map(|c| targets(&c.command)).collect();
        let mut checks = asked.iter().filter(|t| CHECKS.contains(&t.as_str()));
        out.onto = s.calls.iter().any(|c| only_brings(&c.command));
        out.tests = s.did.tests_broke && !s.did.code_broke;
        out.messages = checks.all(|t| t == "guard-messages")
            && !s.calls.iter().any(|c| runs_suites(&c.command));
        for call in &s.calls {
            let text = answers.get(&call.id).map_or("", |a| a.0.as_str());
            if kind(call) == Kind::Check {
                out.cut = cut_off(text);
            }
            let Some(one) = tested(call, s, answers) else {
                continue;
            };
            let says = |words: &[&str]| words.iter().any(|w| text.contains(w));
            out.ran += one.ran;
            out.did.failed |= says(&["test FAILED on", "test result: FAILED"]);
            out.did.broke |= says(&["could not compile"]);
            let stopped = says(&["stopped before compiling", "refused before compiling"]);
            out.early |= stopped;
            out.refused |= one.red && !out.did.failed && !out.did.broke || stopped;
            out.stopped_by(stops(text));
            out.why = out.why.or(one.why);
        }
        out.unsaid = out.ran == 0 && !out.did.crates.is_empty();
        out
    }

    fn stopped_by(&mut self, stops: Vec<Stop>) {
        for stop in stops {
            if !self.stops.contains(&stop) {
                self.stops.push(stop);
            }
        }
    }

    // How it ended where it was refused: by what, as far as its answer shows it.
    fn stopped(&self, compiled: bool) -> String {
        match self.stops[..] {
            [] if self.early => said("checks", "not-shown").to_owned(),
            [] if compiled => said("checks", "faults").to_owned(),
            [] => said("checks", "error").to_owned(),
            [one] => put("checks", "stopped", &[("one", &one.said())]),
            [one, two] => put(
                "checks",
                "stopped-two",
                &[("one", &one.said()), ("two", &two.said())],
            ),
            [one, ref more @ ..] => put(
                "checks",
                "stopped-more",
                &[("one", &one.said()), ("n", &more.len())],
            ),
        }
    }

    fn take(&mut self, next: Self) {
        self.stopped_by(next.stops);
        self.early |= next.early;
        self.did.compiled += next.did.compiled;
        self.did.fetched += next.did.fetched;
        self.did.crates.extend(next.did.crates);
        self.did.form |= next.did.form;
        self.did.broke |= next.did.broke;
        self.did.failed |= next.did.failed;
        self.ran += next.ran;
        self.unsaid |= next.unsaid;
        self.refused |= next.refused;
        self.why = self.why.or(next.why);
        self.messages &= next.messages;
        self.onto |= next.onto;
        self.tests |= next.tests;
        self.cut = next.cut;
    }

    // A command that did two things names both.
    fn words(&self) -> String {
        if self.onto {
            return [Kind::Onto.title(), &self.checked()].join(said("joins", "then"));
        }
        self.checked()
    }

    fn checked(&self) -> String {
        let compiled = self.did.compiled > self.did.fetched || self.did.broke;
        let tests = match self.ran {
            0 if self.unsaid => Some(said("checks", "the-tests").to_owned()),
            0 => None,
            n => Some(several(n, "test")),
        };
        let mut out = match (compiled, tests) {
            (true, Some(tests)) => put("checks", "compiled-ran", &[("tests", &tests)]),
            (true, None) => said("checks", "compiled").to_owned(),
            (false, Some(tests)) => put("checks", "ran", &[("tests", &tests)]),
            (false, None) if self.messages => return said("checks", "messages").to_owned(),
            (false, None) if self.did.form => said("checks", "form").to_owned(),
            (false, None) => said("checks", "checks").to_owned(),
        };
        let none = self.ran == 0 && !self.unsaid;
        if self.refused && !self.did.broke && !self.did.failed {
            return out + &self.stopped(compiled);
        }
        out.push_str(match () {
            // the tests of one crate ran, and another's did not compile
            () if self.did.broke && !none => said("checks", "some-broke"),
            () if self.did.broke && self.tests => said("checks", "tests-broke"),
            () if self.did.broke => said("checks", "broke"),
            () if self.did.failed => said("checks", "failed"),
            () if none && self.why == Some(NoTest::Kept) => said("checks", "kept"),
            () if none && self.why == Some(NoTest::NoneReach) => said("checks", "none-reach"),
            () => "",
        });
        out
    }
}

// What stopped a check. The first two no check found: what is changed after them does not mend a check's fault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    Guarded,
    TimedOut,
    Conflicts,
    NoAnswer,
    Rule,
    Long,
    Assertion,
    NamesProject,
    List,
    MergeRule,
    Twice,
    Comment,
}

impl Stop {
    fn said(self) -> &'static str {
        match self {
            Self::Guarded => said("stops", "guarded"),
            Self::TimedOut => said("stops", "timed-out"),
            Self::Conflicts => said("stops", "conflicts"),
            Self::NoAnswer => said("stops", "no-answer"),
            Self::Rule => said("stops", "rule"),
            Self::Long => said("stops", "long"),
            Self::Assertion => said("stops", "assertion"),
            Self::NamesProject => said("stops", "names-project"),
            Self::List => said("stops", "list"),
            Self::MergeRule => said("stops", "merge-rule"),
            Self::Twice => said("stops", "twice"),
            Self::Comment => said("stops", "comment"),
        }
    }
}

// What the answer to a check says stopped it: how a line of it opens, and what that line holds. The lines are those that
// `make builder-checks`, the guards and the shell print; read in 1,380 red answers of the four days to 2026-12-30.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const STOPS: [(&str, &str, Stop); 12] = [
    ("PreToolUse:", "BLOCKED", Stop::Guarded),
    ("Exit code 143", "", Stop::TimedOut),
    ("meets-staging: refused", "conflicts with", Stop::Conflicts),
    ("meets-staging: refused", "was not answered", Stop::NoAnswer),
    ("check-process-idents: ", " problem(s) in", Stop::Rule),
    ("md-size: ", ", over the ", Stop::Long),
    ("rust-checks: an assert's message", "", Stop::Assertion),
    ("check-split-ties: a side or a word", "", Stop::NamesProject),
    ("check-make-lists: ", " belongs in ", Stop::List),
    (
        "check-merge-rules: ",
        ": a new file with no rule",
        Stop::MergeRule,
    ),
    ("check-feature-sets: ", " add `", Stop::Twice),
    ("check-comment-form: ", "wrote open with", Stop::Comment),
];

fn stops(text: &str) -> Vec<Stop> {
    let on = |s: &&(&str, &str, Stop)| {
        let mut lines = text.lines();
        lines.any(|l| l.starts_with(s.0) && l.contains(s.1))
    };
    STOPS.iter().filter(on).map(|s| s.2).collect()
}

// One step: what it was for, its seconds, what it was made of and what ran beside it.
#[derive(Debug, Clone)]
pub struct Part {
    pub kind: Kind,
    said: String,
    pub secs: f64,
    pub rows: Rows,
    pub beside: Rows,
    // The model's turns it took; none where the turn of the step before made it too.
    pub turns: usize,
    pub made: Made,
    // Whether it is a wait, told as the run that it waited for.
    pub waits: bool,
    checks: Checks,
}

impl Part {
    fn new(kind: Kind, said: String, secs: f64) -> Self {
        Self {
            kind,
            said,
            secs,
            rows: Rows::new(),
            beside: Rows::new(),
            turns: 0,
            made: Made::default(),
            waits: false,
            checks: Checks::default(),
        }
    }

    pub fn words(&self) -> String {
        if self.kind == Kind::Check {
            self.checks.words()
        } else {
            self.said.clone()
        }
    }

    // Whether `next`, which came right after, goes on with this step: a check does only where this one was cut off, or both only looked at
    // the guards' messages. Two commands with no purpose written down may be of any two things, and stay two.
    fn goes_on(&self, next: &Self) -> bool {
        if self.kind == Kind::Check && next.kind == Kind::Check {
            return self.checks.cut || self.checks.messages && next.checks.messages;
        }
        let same = self.kind != Kind::Check && next.kind != Kind::Check && self.said == next.said;
        same && (self.said != unsaid() || next.waits)
    }

    // `next` after all of `all`.
    pub fn add(all: &mut Vec<Self>, next: Self) {
        let Some(one) = all.last_mut().filter(|l| l.goes_on(&next)) else {
            all.push(next);
            return;
        };
        one.secs += next.secs;
        one.turns += next.turns;
        one.made += next.made;
        one.waits |= next.waits;
        one.checks.take(next.checks);
        for (into, from) in [(&mut one.rows, next.rows), (&mut one.beside, next.beside)] {
            for (row, secs) in from {
                *into.entry(row).or_default() += secs;
            }
        }
    }
}

// What the last check or review found, for the edits after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    Nothing,
    Broke,
    Failed,
    Refused,
    Review,
    Conflict,
}

// Whether the answer `text` says that work brought onto `staging` stopped at a conflict, now marked in the files.
fn conflicts(text: &str) -> bool {
    text.contains("with a conflict no rule resolves")
}

// `rows` of the stretch `s`, each by its plain words where it has some.
fn plainly(s: &Stretch, rows: &Rows) -> Rows {
    let mut out = Rows::new();
    for (row, secs) in rows {
        let said = s.plain.get(row).unwrap_or(row).clone();
        *out.entry(said).or_default() += secs;
    }
    out
}

// All that the calls of the stretch `s` answered.
fn told(s: &Stretch, answers: &Answers) -> String {
    let each = s.calls.iter().filter_map(|c| answers.get(&c.id));
    each.map(|a| a.0.as_str()).collect::<Vec<_>>().join("\n")
}

// Whether `call` waited for the plan review: a later wait names the first one's process, `pgrep -f "[w]ait-reply FORM=..."`.
fn waits_for_it(call: &Call) -> bool {
    let named = call.command.contains("ait-reply FORM=");
    targets(&call.command).iter().any(|t| t == "wait-reply") || named && kind(call) == Kind::Wait
}

// The files `command` names by their whole path, in its order: a run's output, its pid's or its script's, and none of a tree or the system,
// which any command may name.
fn files_named(command: &str) -> Vec<&str> {
    let ends = |c: char| c.is_whitespace() || "'\"`()<>;|&=".contains(c);
    let whole = command.split(ends).filter(|w| w.starts_with('/'));
    let own = whole.filter(|w| {
        !["/dev/", "/proc/", "/.worktrees/", "/.git/", "/tasks/"]
            .iter()
            .any(|d| w.contains(d))
    });
    let file = |w: &&str| w.rsplit('/').next().is_some_and(|name| name.contains('.'));
    own.filter(file).collect()
}

// Tells a task's stretches in their order: what each was for hangs on those before it.
pub struct Teller<'a> {
    answers: &'a Answers,
    // Whether the task changed files outside `specs/` and `docs/`; one that did not has its documents for its work.
    code: bool,
    read: bool,
    written: bool,
    // Whether another builder takes over from the one told.
    handed: bool,
    found: Found,
    // Each run a later wait may be for: its calls and what it was for.
    begun: Vec<(Vec<Call>, String)>,
}

impl<'a> Teller<'a> {
    pub fn of(w: &Whole, answers: &'a Answers) -> Self {
        let mut told = w.builders.iter().flat_map(|b| &b.told);
        Self::new(told.any(|s| s.kind == Kind::Write), answers)
    }

    pub fn new(code: bool, answers: &'a Answers) -> Self {
        Self {
            answers,
            code,
            read: false,
            written: false,
            handed: false,
            found: Found::Nothing,
            begun: Vec::new(),
        }
    }

    // The next stretches are of a builder that another takes over from, or are not.
    pub fn next(&mut self, handed: bool) {
        self.handed = handed;
    }

    // Why the edits of `calls` were made.
    fn edit(&mut self, calls: &[Call]) -> (Kind, String) {
        let files = changed(&calls.iter().collect::<Vec<_>>());
        if self.found == Found::Conflict {
            self.written = true;
            return (Kind::Write, said("edits", "mending").to_owned());
        }
        let page = |f: &&str| f.ends_with(".md") || f.ends_with(".json");
        if !files.is_empty() && files.iter().all(page) {
            return (Kind::Plan, self.pages(&files));
        }
        (Kind::Write, self.code(calls, &files))
    }

    // What the edits of the documents `files` were.
    fn pages(&self, files: &[&str]) -> String {
        let records = !files.is_empty() && files.iter().all(|f| f.contains("docs/process/"));
        let said = match () {
            () if records => said("edits", "records"),
            () if self.code && !self.written => said("edits", "plan"),
            () if self.code => Kind::Plan.title(),
            () => said("edits", "documents"),
        };
        said.to_owned()
    }

    // The same of edits of the code, those of `files`.
    fn code(&mut self, calls: &[Call], files: &[&str]) -> String {
        let scratch = |c: &Call| c.command.contains("/tmp/") || c.command.contains("/ext/");
        if files.is_empty() && calls.iter().any(scratch) {
            return said("edits", "own-script").to_owned();
        }
        let tests = !files.is_empty() && files.iter().all(|f| of_tests(f));
        let why = match self.found {
            Found::Broke => Some(said("edits", "broke")),
            Found::Failed => Some(said("edits", "failed")),
            Found::Refused => Some(said("edits", "refused")),
            Found::Review => Some(said("edits", "review")),
            Found::Nothing | Found::Conflict => None,
        };
        if tests && (why.is_none() || !self.written) {
            return said("edits", "tests").to_owned();
        }
        if !self.written {
            self.written = true;
            return said("edits", "first").to_owned();
        }
        if let Some(why) = why {
            return why.to_owned();
        }
        let own = calls.iter().rev().find_map(own_words);
        own.unwrap_or_else(|| said("edits", "more").to_owned())
    }

    // What the wait `call` was for: the run whose output or whose script it names, else the last that went on without its call. A wait for a
    // command of its own is that command, going on. Where it names none, no run is guessed (S3083).
    pub(super) fn waited(&self, call: Option<&Call>) -> String {
        let command = call.map_or("", |c| c.command.as_str());
        if command.contains("ait-reply FORM=") {
            return said("waits", "review").to_owned();
        }
        let answer = |c: &Call| self.answers.get(&c.id).map_or("", |a| a.0.as_str());
        let id = command.split_once("/tasks/").map_or("", |t| t.1);
        let id = id.split('.').next().unwrap_or_default();
        let last = |is: &dyn Fn(&str) -> bool| {
            let mut runs = self.begun.iter().rev();
            runs.find(|(calls, _)| calls.iter().any(|c| is(answer(c))))
        };
        // `pgrep -f '[s]2431-turns.py'` finds a program by a part of its command
        let program = command.split_once("pgrep -f ").map_or("", |p| p.1);
        let program = program.trim_start_matches(['\'', '"']);
        let program = program.split(['\'', '"', ')']).next().unwrap_or_default();
        let program = program.replace(['[', ']'], "");
        if ["callgrind", "valgrind", "perf "]
            .iter()
            .any(|p| program.contains(p))
        {
            return said("waits", "profiler").to_owned();
        }
        let by_name = || {
            let mut runs = self.begun.iter().rev();
            let of = |c: &Call| !program.is_empty() && c.command.contains(&program);
            runs.find(|(calls, _)| calls.iter().any(of))
        };
        let went_on = || {
            let on = ["running in background", "moved to the background"];
            last(&|a| on.iter().any(|w| a.contains(w)) || cut_off(a)).filter(|_| program.is_empty())
        };
        // `tail --pid=$(cat /tmp/x.pid)`, `fuser /tmp/x.log`: the run whose command holds the file
        let by_file = || {
            files_named(command).into_iter().find_map(|file| {
                let mut runs = self.begun.iter().rev();
                runs.find(|(calls, _)| calls.iter().any(|c| c.command.contains(file)))
            })
        };
        let named = last(&|a| !id.is_empty() && a.contains(id));
        if let Some((_, what)) = named.or_else(by_name).or_else(by_file) {
            return what.clone();
        }
        // the builder's own word for its wait is surer than the last run that went on
        let own = call.and_then(own_words);
        own.or_else(|| went_on().map(|(_, what)| what.clone()))
            .unwrap_or_else(|| earlier().to_owned())
    }

    // The steps of the stretch `s`.
    pub fn steps(&mut self, s: &Stretch) -> Vec<Part> {
        if [Kind::Own, Kind::Wait].contains(&s.kind) {
            return self.own(s);
        }
        let mut one = Part::new(s.kind, s.kind.title().to_owned(), s.secs());
        one.turns = s.turns;
        one.made = s.made;
        one.rows.clone_from(&s.rows);
        one.beside = plainly(s, &s.beside);
        // what a command did beside its steps is told by what it was for, as its step
        one.rows
            .retain(|row, _| s.kind != Kind::Check || !s.plain.contains_key(row));
        match s.kind {
            Kind::Check => {
                one.said.clear();
                one.checks = Checks::of(s, self.answers);
                let outside = [Stop::Guarded, Stop::TimedOut];
                let conflict = conflicts(&told(s, self.answers));
                self.found = match &one.checks {
                    _ if conflict => Found::Conflict,
                    c if !c.stops.is_empty() && c.stops.iter().all(|s| outside.contains(s)) => {
                        self.found
                    }
                    c if c.did.broke => Found::Broke,
                    c if c.did.failed => Found::Failed,
                    c if c.refused => Found::Refused,
                    _ => Found::Nothing,
                };
                self.begun
                    .push((s.calls.clone(), said("waits", "checks").to_owned()));
            }
            Kind::Write => (one.kind, one.said) = self.edit(&s.edits),
            Kind::HandIn | Kind::Onto => {
                if conflicts(&told(s, self.answers)) {
                    self.found = Found::Conflict;
                    one.said += said("checks", "conflicts");
                } else if self.found == Found::Conflict {
                    self.found = Found::Nothing;
                }
                let made = |t: &String| CHECKS.contains(&t.as_str());
                if s.calls.iter().any(|c| targets(&c.command).iter().any(made)) {
                    one.said = put("checks", "before", &[("step", &one.said)]);
                }
            }
            Kind::Read if self.read => one.said = said("kinds", "read-more").to_owned(),
            Kind::Read => self.read = true,
            Kind::Plan if self.found == Found::Conflict && s.calls.iter().any(edits) => {
                one.said = said("edits", "mending").to_owned();
            }
            Kind::Plan => {
                let wrote = s.calls.iter().filter(|c| edits(c) || writes(&c.command));
                one.said = self.pages(&changed(&wrote.collect::<Vec<_>>()));
            }
            // a builder that another takes over from writes no final message, and none is written before the work
            Kind::Report if self.handed => {
                one.said = said("kinds", "last-message").to_owned();
            }
            Kind::Report if self.code && !self.written => {
                one.said = said("kinds", "read-more").to_owned();
            }
            Kind::Review if !s.calls.iter().any(waits_for_it) => {
                one.said = said("kinds", "sending").to_owned();
            }
            Kind::Review => one.said = said("waits", "review").to_owned(),
            _ => {}
        }
        self.answered(s);
        // what its command ran before its `make` stands before it, and what it ran after stands after it
        let apart = s.apart.iter();
        let apart = apart.filter(|a| s.kind == Kind::Check && a.1 >= APART_S);
        let (mut out, mut after) = (Vec::new(), Vec::new());
        for (said, secs, before) in apart {
            one.secs -= secs;
            let into = if *before { &mut out } else { &mut after };
            Part::add(into, Part::new(Kind::Own, said.clone(), *secs));
        }
        // the turns that led to its command stand at the first step of it
        if let Some(first) = out.first_mut() {
            first.turns = std::mem::take(&mut one.turns);
        }
        out.push(one);
        out.extend(after);
        out
    }

    // The review's answer came in the stretch `s`.
    fn answered(&mut self, s: &Stretch) {
        if s.calls.iter().any(waits_for_it) {
            self.found = Found::Review;
        }
    }

    // The steps of a stretch of a builder's own commands, or of one that waited: each thought before a command is of that command.
    fn own(&mut self, s: &Stretch) -> Vec<Part> {
        let mut out = Vec::new();
        let part = |said: String, of: &[Why]| {
            let mut one = Part::new(Kind::Own, said, of.iter().map(|w| w.secs()).sum());
            one.turns = of.iter().map(|w| w.turns).sum();
            for w in of {
                one.made += w.made;
            }
            for (into, from) in [(&mut one.rows, true), (&mut one.beside, false)] {
                for w in of {
                    let rows = if from {
                        w.rows.clone()
                    } else {
                        plainly(s, &w.beside)
                    };
                    for (row, secs) in rows.into_iter().filter(|r| !s.plain.contains_key(&r.0)) {
                        *into.entry(row).or_default() += secs;
                    }
                }
            }
            one
        };
        // each command with the thinking and the reading before it
        for of in s.whys.split_inclusive(|w| w.call.is_some()) {
            let call = of.last().and_then(|w| w.call.as_ref());
            let why = of.last().and_then(|w| w.said.clone());
            if let (Some(call), Some(why)) = (call, &why) {
                self.begun.push((vec![call.clone()], why.clone()));
            }
            let waits = why.is_none();
            let mut one = part(why.unwrap_or_else(|| self.waited(call)), of);
            one.waits = waits;
            Part::add(&mut out, one);
        }
        self.answered(s);
        out
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::calls::Kind;
    use super::{Call, Checks, Did, Found, Stop, Teller};

    // Catches two causes of a stopped check told in the same words, or one in none.
    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn each_stop_has_words_of_its_own_and_a_formatting_is_said_as_one() {
        let all = [
            Stop::Guarded,
            Stop::TimedOut,
            Stop::Conflicts,
            Stop::NoAnswer,
            Stop::Rule,
            Stop::Long,
            Stop::Assertion,
            Stop::NamesProject,
            Stop::List,
            Stop::MergeRule,
            Stop::Twice,
            Stop::Comment,
        ];
        let said: BTreeSet<&str> = all.into_iter().map(Stop::said).collect();
        assert_eq!(said.len(), all.len());
        assert!(!said.contains(""), "{said:?}");
        let form = Checks {
            did: Did {
                form: true,
                ..Did::default()
            },
            ..Checks::default()
        };
        assert_ne!(form.checked(), Checks::default().checked());
    }

    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn edits_of_pages_alone_are_the_plan_s_and_after_a_conflict_a_mending() {
        let answers = Default::default();
        let mut teller = Teller::new(true, &answers);
        let edit = Call {
            tool: "Edit".to_owned(),
            command: "/karo/t/specs/a.md".to_owned(),
            ..Call::default()
        };
        assert_eq!(teller.edit(std::slice::from_ref(&edit)).0, Kind::Plan);
        teller.found = Found::Conflict;
        assert_eq!(teller.edit(&[edit]).0, Kind::Write);
    }
}

#[cfg(test)]
mod read_tests {
    use super::super::calls::Kind;
    use super::{Stretch, Teller};

    // Catches the second reading told as the first.
    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn a_second_reading_is_said_to_be_more() {
        let answers = Default::default();
        let mut teller = Teller::new(false, &answers);
        let read = Stretch::new(Kind::Read, (0.0, 9.0));
        let mut said = || teller.steps(&read)[0].words();
        assert_ne!(said(), said());
    }
}

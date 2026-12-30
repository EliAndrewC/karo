// WHAT EACH STEP OF A TOLD TASK WAS FOR, in the short report's words (S3061), as the GM asked for them on 2026-12-30: a check is told by what
// it did, never by a number; an edit of the code by why it was made; a command by what it was for; a wait by what it waited for.
//
// WHY AN EDIT WAS MADE is read from what came before it: the first is the first version; one after a check that came back red mends what
// that found, till the next check; one after the plan review's answer is made for it; tests alone are tests. Where none of these holds it
// is told by the builder's own words, else by the files it changed.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use super::super::super::read::Call;
use super::calls::{kind, targets, Kind, CHECKS};
use super::short::LEAST_S;
use super::story::{Answers, Did, Stretch};
use super::why::{changed, file, listed, of_tests, own_words};
use super::{cut_off, several, tested, Whole};

// What the checks of one bullet did, all of them together.
#[derive(Debug, Clone, Default)]
pub struct Checks {
    did: Did,
    ran: usize,
    // Whether tests ran whose number no answer says, whether one was refused before it compiled, and why no test ran.
    unsaid: bool,
    refused: bool,
    why: Option<&'static str>,
    // Whether they only asked about the guards' messages.
    messages: bool,
}

impl Checks {
    fn of(s: &Stretch, answers: &Answers) -> Self {
        let mut out = Self {
            did: s.did.clone(),
            ..Self::default()
        };
        let asked: Vec<String> = s.calls.iter().flat_map(|c| targets(&c.command)).collect();
        let mut checks = asked.iter().filter(|t| CHECKS.contains(&t.as_str()));
        out.messages = checks.all(|t| t == "guard-messages");
        for call in &s.calls {
            let text = answers.get(&call.id).map_or("", |a| a.0.as_str());
            let Some(one) = tested(call, s, answers) else {
                continue;
            };
            let says = |words: &[&str]| words.iter().any(|w| text.contains(w));
            out.ran += one.ran;
            out.did.failed |= says(&["test FAILED on", "test result: FAILED"]);
            out.did.broke |= says(&["could not compile"]);
            let stopped = says(&["stopped before compiling", "refused before compiling"]);
            out.refused |= one.red && !out.did.failed && !out.did.broke || stopped;
            out.why = out.why.or(one.why);
        }
        out.unsaid = out.ran == 0 && !out.did.crates.is_empty();
        if out.did.crates.is_empty() {
            out.did.crates = s.calls.iter().flat_map(|c| crates(&c.command)).collect();
        }
        out
    }

    fn take(&mut self, next: Self) {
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
    }

    fn words(&self) -> String {
        let of: Vec<&str> = self.did.crates.iter().map(String::as_str).collect();
        let of = match of.len() {
            0 => String::new(),
            1 | 2 => format!(" of {}", listed(&of)),
            n => format!(" of {n} crates"),
        };
        let mut done = Vec::new();
        let compiled = self.did.compiled.saturating_sub(self.did.fetched);
        if compiled > 0 {
            done.push(format!("compiled {}", several(compiled, "crate")));
        }
        if self.ran > 0 {
            done.push(format!("ran {}{of}", several(self.ran, "test")));
        } else if self.unsaid {
            done.push(format!("ran the tests{of}"));
        }
        let none = self.ran == 0 && !self.unsaid;
        if none && self.did.form {
            done.push("checked the form of the documents and comments".to_owned());
        }
        if done.is_empty() {
            done.push(if self.messages {
                "looked which of the guards' messages need a review".to_owned()
            } else {
                "asked for the project's checks".to_owned()
            });
        }
        let mut out = done.join(" and ");
        let refused = if compiled > 0 {
            "; faults to fix were found"
        } else {
            "; stopped once, with faults to fix before compiling"
        };
        for (is, words) in [
            (self.did.broke, "; the code did not compile at first"),
            (self.did.failed, "; some tests failed"),
            (self.refused, refused),
        ] {
            if is {
                out.push_str(words);
            }
        }
        let red = self.did.broke || self.did.failed || self.refused;
        let why = self.why.filter(|_| none && !red && !self.messages);
        out + why.map_or("", |why| match why {
            super::KEPT => "; the code was as it was when last tested, so no tests",
            super::NONE_REACH => "; no code that a test reads had changed, so no tests",
            _ => "; no tests ran",
        })
    }
}

// The crates that `command` asks a check of, by their folders' names.
fn crates(command: &str) -> Vec<String> {
    let of = command.split_once("CRATE=").map_or("", |c| c.1);
    let end = if of.starts_with('"') { '"' } else { ' ' };
    let of = of.trim_start_matches('"');
    let of = of.split([end, ';', '\n']).next().unwrap_or_default();
    of.split_whitespace().map(|c| file(c).to_owned()).collect()
}

// One step of a bullet: what it was for, and its seconds.
#[derive(Debug, Clone)]
pub struct Part {
    pub kind: Kind,
    said: String,
    pub secs: f64,
    checks: Checks,
}

impl Part {
    fn new(kind: Kind, said: String, secs: f64) -> Self {
        let checks = Checks::default();
        Self {
            kind,
            said,
            secs,
            checks,
        }
    }

    // What two steps that a reader takes for one share: all checks do.
    pub fn key(&self) -> (Kind, &str) {
        (self.kind, &self.said)
    }

    pub fn words(&self) -> String {
        if self.kind == Kind::Check {
            self.checks.words()
        } else {
            self.said.clone()
        }
    }

    // `all` with `next`, in the step that it goes on with where there is one.
    pub fn add(all: &mut Vec<Self>, next: Self) {
        match all.iter_mut().find(|p| p.key() == next.key()) {
            Some(one) => {
                one.secs += next.secs;
                one.checks.take(next.checks);
            }
            None => all.push(next),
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
}

// Tells a task's stretches in their order: what each was for hangs on those before it.
pub struct Teller<'a> {
    answers: &'a Answers,
    // Whether the task changed files outside `specs/` and `docs/`; one that did not has its documents for its work.
    code: bool,
    read: bool,
    written: bool,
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
            found: Found::Nothing,
            begun: Vec::new(),
        }
    }

    // Why the edits of `calls` were made.
    fn edit(&mut self, calls: &[Call]) -> (Kind, String) {
        let files = changed(&calls.iter().collect::<Vec<_>>());
        let page = |f: &&str| f.ends_with(".md") || f.ends_with(".json");
        if !files.is_empty() && files.iter().all(page) {
            return (Kind::Plan, Kind::Plan.title().to_owned());
        }
        (Kind::Write, self.code(calls, &files))
    }

    // The same of edits of the code, those of `files`.
    fn code(&mut self, calls: &[Call], files: &[&str]) -> String {
        let tests = !files.is_empty() && files.iter().all(|f| of_tests(f));
        let why = match self.found {
            Found::Broke => Some("fixing what did not compile"),
            Found::Failed => Some("fixing what the tests found"),
            Found::Refused => Some("fixing what the checks found"),
            Found::Review => Some("changes after the plan review"),
            Found::Nothing => None,
        };
        if tests && (why.is_none() || !self.written) {
            return "adding tests".to_owned();
        }
        if !self.written {
            self.written = true;
            return "first version of the change".to_owned();
        }
        if let Some(why) = why {
            return why.to_owned();
        }
        let said = calls.iter().rev().find_map(own_words);
        said.unwrap_or_else(|| {
            let names: Vec<&str> = files.iter().map(|f| file(f)).collect();
            match names[..] {
                [] => "more of the change".to_owned(),
                _ => format!("changing {}", listed(&names)),
            }
        })
    }

    // What the wait `call` was for: the run whose output it names, else the last that went on without its call, else the last run. A wait
    // for a command of its own is that command, going on.
    fn waited(&self, call: Option<&Call>) -> String {
        let command = call.map_or("", |c| c.command.as_str());
        if command.contains("ait-reply FORM=") {
            return "waiting for the plan review".to_owned();
        }
        let answer = |c: &Call| self.answers.get(&c.id).map_or("", |a| a.0.as_str());
        let id = command.split_once("/tasks/").map_or("", |t| t.1);
        let id = id.split('.').next().unwrap_or_default();
        let last = |is: &dyn Fn(&str) -> bool| {
            let mut runs = self.begun.iter().rev();
            runs.find(|(calls, _)| calls.iter().any(|c| is(answer(c))))
        };
        let named = last(&|a| !id.is_empty() && a.contains(id));
        let went_on = || last(&|a| a.contains("background") || cut_off(a));
        let run = named.or_else(went_on).or(self.begun.last());
        run.map_or_else(
            || "waiting for something that its commands do not name".to_owned(),
            |(_, what)| what.clone(),
        )
    }

    // The steps of the stretch `s`.
    pub fn steps(&mut self, s: &Stretch) -> Vec<Part> {
        if [Kind::Own, Kind::Wait].contains(&s.kind) {
            return self.own(s);
        }
        let mut one = Part::new(s.kind, s.kind.title().to_owned(), s.secs());
        match s.kind {
            Kind::Check => {
                one.said.clear();
                one.checks = Checks::of(s, self.answers);
                self.found = match &one.checks {
                    c if c.did.broke => Found::Broke,
                    c if c.did.failed => Found::Failed,
                    c if c.refused => Found::Refused,
                    _ => Found::Nothing,
                };
                self.begun
                    .push((s.calls.clone(), "waiting for the checks to end".to_owned()));
            }
            Kind::Write => (one.kind, one.said) = self.edit(&s.edits),
            Kind::Read if self.read => one.said = "reading more of the code".to_owned(),
            Kind::Read => self.read = true,
            Kind::Plan if !self.code => one.said = "writing the documents".to_owned(),
            _ => {}
        }
        self.answered(s);
        let mut out = Vec::new();
        for (said, secs) in s
            .apart
            .iter()
            .filter(|a| s.kind == Kind::Check && a.1 >= LEAST_S)
        {
            one.secs -= secs;
            Part::add(&mut out, Part::new(Kind::Own, said.clone(), *secs));
        }
        out.insert(0, one);
        out
    }

    // The review's answer came in the stretch `s`.
    fn answered(&mut self, s: &Stretch) {
        // a later wait names the first one's process: `pgrep -f "[w]ait-reply FORM=..."`
        let waited = |c: &Call| {
            let named = c.command.contains("ait-reply FORM=");
            targets(&c.command).iter().any(|t| t == "wait-reply") || named && kind(c) == Kind::Wait
        };
        if s.calls.iter().any(waited) {
            self.found = Found::Review;
        }
    }

    // The steps of a stretch of a builder's own commands, or of one that waited: each thought before a command is of that command.
    fn own(&mut self, s: &Stretch) -> Vec<Part> {
        let (mut out, mut before) = (Vec::new(), 0.0);
        for (why, secs, call) in &s.whys {
            before += secs;
            let Some(call) = call else {
                continue;
            };
            let said = why.clone().unwrap_or_else(|| self.waited(Some(call)));
            if why.is_some() {
                self.begun.push((vec![call.clone()], said.clone()));
            }
            Part::add(
                &mut out,
                Part::new(Kind::Own, said, std::mem::take(&mut before)),
            );
        }
        match out.last_mut() {
            Some(last) => last.secs += before,
            None => out.push(Part::new(Kind::Own, self.waited(None), before)),
        }
        self.answered(s);
        out
    }
}

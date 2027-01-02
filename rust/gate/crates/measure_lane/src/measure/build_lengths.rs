// `make build-lengths BEFORE=<from>..<to> AFTER=<from>..<to>`: whether the builders' fast builds or their slow ones took the time, which of
// it held a task up, and how long the queue for a compiler place was. Read before a count of builders or of places is judged
// (`.settings/sheets/`): a minute saved where nothing waited lands no task sooner, and takes load off at most.
//
// - BUILDS BY LENGTH: each cargo call of a pool tree (`BUILDS`) that began in the window, by how long it ran PAST its own wait for a first
//   place. Its `Phase` line begins before that wait, so a class read off the line alone calls a 5 s build that waited 3 minutes a slow one.
//   A wait belongs to the last begun build of its tree and make that holds the whole of it, else to the next to begin, since a run that owes
//   several builds waits once, before the first. Those of neither kind are told apart.
// - HELD UP, OR BESIDE (`held.rs`): a build's second held its task up where the session waited for it in a call, its make's or a script's
//   round it, and no other build or test of that make, in flight beside it, ended later. Every other second ran beside other work.
// - THE QUEUE (`queue.rs`): how many builds waited for a first place at once, the whole machine's, since they share the places; and how many
//   started ones were short of a further place.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use karo_gate_core::record::args::{parse, Spec};
use karo_os::iso;
use memchr::memmem;
use serde_json::Value;

use super::reply;
use super::tool_builds::count::builder_tree;
use crate::Reply;

mod held;
mod queue;
mod report;

const USAGE: &str =
    "usage: make build-lengths BEFORE=<from>..<to> AFTER=<from>..<to>   (ISO UTC times)\n";
const WAIT: &str = "slot-wait";
// The steps that are one cargo call which takes compiler places.
const BUILDS: [&str; 5] = ["build", "check", "cover-build", "lint", "tool-build"];
// The steps that run side by side with a build and can outlast it. A `suite` is none: it may hold the build inside it.
const TESTS: [&str; 2] = ["test", "cover-run"];
// How far past a window's ends a call or a build is looked for that reaches into it, in seconds: no build takes as long. A GUESS.
// PROCESS: GUESS
const BACK: f64 = 7200.0;
// A wait may begin or end this many seconds outside its build, and a build begin as its call does: the logs' stamps are to the millisecond.
// PROCESS: NONE
const SLACK: f64 = 0.05;
// The seconds within which a build that waited before its own line began follows its wait. A GUESS.
// PROCESS: GUESS
const NEXT: f64 = 10.0;

// A stretch of time, in epoch seconds.
pub type Span = (f64, f64);

// Each line's waits by the line's name.
type ByLine = BTreeMap<String, Vec<Span>>;

// One step of a session, its span and the make that asked it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub step: String,
    pub at: Span,
    pub clone: String,
    pub sid: String,
    pub make: String,
    // Of a wait, the line it stood in.
    pub line: String,
}

// What the event logs say of a stretch of time.
#[derive(Debug, Default)]
pub struct Read {
    // The builds and tests, and the waits for a first place.
    pub work: Vec<Step>,
    pub waits: Vec<Step>,
    // Each session's `Bash` calls: the make each named, and its span.
    pub calls: HashMap<String, Vec<(String, Span)>>,
    // The calls begun and not yet seen to end, by their id, and when each session's last line was.
    open: HashMap<String, (String, String, f64)>,
    last: HashMap<String, f64>,
}

impl Read {
    // `line` of a log, where it is of a step or a call that began between `lo` and `hi`. A day's logs are a million lines, so a line is passed
    // over by its step and its stamp before any of it is parsed.
    pub fn take(&mut self, line: &[u8], (lo, hi): Span) {
        let step = word(line, b"\"step\":\"");
        let phase = BUILDS
            .iter()
            .chain(&TESTS)
            .chain([&WAIT])
            .any(|s| step == s.as_bytes());
        let call = || word(line, b"\"ev\":\"").windows(7).any(|w| w == b"ToolUse");
        if !phase && (!step.is_empty() || !call() || word(line, b"\"tool\":\"") != b"Bash") {
            return;
        }
        let began = word(line, if phase { b"\"t0\":\"" } else { b"\"t\":\"" });
        let began = std::str::from_utf8(began).ok().and_then(iso::parse);
        let Some(began) = began.filter(|t| (lo..hi).contains(t)) else {
            return;
        };
        let v: Value = serde_json::from_slice(line).unwrap_or_default();
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
        if !phase {
            self.call(&text("ev"), (text("id"), text("sid"), text("make")), began);
            return;
        }
        let ended = iso::parse(&text("t1")).filter(|_| v["scratch"] != true);
        let Some(ended) = ended else {
            return;
        };
        let step = Step {
            step: text("step"),
            at: (began, ended),
            clone: text("clone"),
            sid: text("sid"),
            make: text("make"),
            line: text("line"),
        };
        if step.step == WAIT {
            self.waits.push(step);
        } else {
            self.work.push(step);
        }
    }

    fn call(&mut self, ev: &str, (id, sid, make): (String, String, String), at: f64) {
        self.last.insert(sid.clone(), at);
        if ev == "PreToolUse" {
            self.open.insert(id, (sid, make, at));
        } else if let Some((sid, make, from)) = self.open.remove(&id) {
            self.calls.entry(sid).or_default().push((make, (from, at)));
        }
    }

    // All read: a call never seen to end lasts to its session's next call, or to its last line where none follows. A hook refused it mostly, and
    // the log has no line of that; else its session was stopped. A line copied into two logs counts once.
    #[must_use]
    pub fn whole(mut self) -> Self {
        let open: Vec<_> = std::mem::take(&mut self.open).into_values().collect();
        let mut begun: HashMap<String, Vec<f64>> = HashMap::new();
        for (sid, calls) in &self.calls {
            begun.insert(sid.clone(), calls.iter().map(|(_, at)| at.0).collect());
        }
        for (sid, _, from) in &open {
            begun.entry(sid.clone()).or_default().push(*from);
        }
        for (sid, make, from) in open {
            let next = begun[&sid].iter().filter(|t| **t > from);
            let to = next.copied().fold(self.last[&sid], f64::min);
            self.calls.entry(sid).or_default().push((make, (from, to)));
        }
        for steps in [&mut self.work, &mut self.waits] {
            let key = |s: &Step| (s.clone.clone(), s.step.clone(), s.make.clone());
            steps.sort_by(|x, y| {
                let by = x.at.0.total_cmp(&y.at.0).then(x.at.1.total_cmp(&y.at.1));
                by.then_with(|| key(x).cmp(&key(y)))
            });
            steps.dedup_by(|x, y| x.at == y.at && key(x) == key(y));
        }
        self
    }
}

// One build of a builder: when it began, the seconds it ran past its waits, those waits, and the seconds of each that held its task up; none
// where its session's calls are not on record.
#[derive(Debug, PartialEq)]
pub struct Build {
    pub began: f64,
    pub ran: f64,
    pub waited: f64,
    pub held: Option<f64>,
    pub wait_held: Option<f64>,
}

// The pool trees' builds of `read`, and their waits that belong to none.
#[must_use]
pub fn builds(read: &Read) -> (Vec<Build>, Vec<Span>) {
    let mut by_make: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
    for (i, s) in read.work.iter().enumerate() {
        by_make.entry((&s.clone, &s.make)).or_default().push(i);
    }
    let of = |s: &Step| BUILDS.contains(&s.step.as_str()) && builder_tree(&s.clone).is_some();
    // the waits each build holds
    let (mut owned, mut loose) = (HashMap::<usize, Vec<Span>>::new(), Vec::new());
    for w in read
        .waits
        .iter()
        .filter(|w| builder_tree(&w.clone).is_some())
    {
        let beside = by_make.get(&(w.clone.as_str(), w.make.as_str()));
        let holds = |i: &&usize| {
            let s = &read.work[**i];
            of(s) && s.at.0 <= w.at.0 + SLACK && s.at.1 + SLACK >= w.at.1
        };
        let follows = |i: &&usize| {
            let (s, end) = (&read.work[**i], w.at.1);
            of(s) && (end - SLACK..end + NEXT).contains(&s.at.0)
        };
        let owner = |all: &Vec<usize>| {
            let held = all.iter().rev().find(holds);
            held.or_else(|| all.iter().find(follows)).copied()
        };
        match beside.and_then(owner) {
            Some(i) => owned.entry(i).or_default().push(w.at),
            None => loose.push(w.at),
        }
    }
    let each = read.work.iter().enumerate().filter(|(_, s)| of(s));
    let builds = each.map(|(i, s)| {
        let waits = held::union(owned.remove(&i).unwrap_or_default());
        let from = waits.first().map_or(s.at.0, |w| w.0.min(s.at.0));
        let runs = held::without(&[s.at], &waits);
        let beside = by_make[&(s.clone.as_str(), s.make.as_str())].iter();
        let beside = beside.map(|i| &read.work[*i]);
        let up = held::up(s, from, beside, read.calls.get(&s.sid));
        let share = |of: &[Span]| up.as_ref().map(|up| held::long(&held::both(of, up)));
        Build {
            began: s.at.0,
            ran: held::long(&runs),
            waited: held::long(&waits),
            held: share(&runs),
            wait_held: share(&waits),
        }
    });
    (builds.collect(), loose)
}

// The event logs under `common` written since `since`.
fn logs(common: &Path, since: f64) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(common.join("karo-events"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let written = e.metadata().and_then(|m| m.modified()).ok();
            let written = written.and_then(|m| m.duration_since(UNIX_EPOCH).ok());
            written.is_some_and(|m| m.as_secs_f64() >= since)
        })
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    all.sort();
    all
}

// The word that follows `key` in `line`, to its closing quote; empty where the line has no such key.
fn word<'a>(line: &'a [u8], key: &[u8]) -> &'a [u8] {
    let after = memmem::find(line, key).map_or(&line[..0], |i| &line[i + key.len()..]);
    &after[..memchr::memchr(b'"', after).unwrap_or(0)]
}

// Each line of the file at `path`, none where it cannot be read.
fn each_line(path: &Path, mut take: impl FnMut(&[u8])) {
    let Ok(file) = std::fs::File::open(path) else {
        return;
    };
    let (mut lines, mut line) = (BufReader::with_capacity(1 << 20, file), Vec::new());
    while lines.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
        take(&line);
        line.clear();
    }
}

// A window of `<from>..<to>`.
fn window(text: &str) -> Option<Span> {
    let (from, to) = text.split_once("..")?;
    let of = (iso::parse(from.trim())?, iso::parse(to.trim())?);
    (of.0 < of.1).then_some(of)
}

// `karo-gate measure build-lengths --common <git common dir> --slots <dir> --before <window> --after <window>`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let specs = ["--common", "--slots", "--before", "--after"].map(Spec::value);
    let asked = parse(args, &specs).and_then(|p| {
        let of = |name: &str| {
            let why = || format!("{name} takes <from>..<to>, the earlier first");
            window(p.text(name, "")).ok_or_else(why)
        };
        let dir = |name: &str| PathBuf::from(p.text(name, ""));
        Ok((
            [of("--before")?, of("--after")?],
            dir("--common"),
            dir("--slots"),
        ))
    });
    let (sides, common, slots) = match asked {
        Ok(asked) => asked,
        Err(why) => return reply(String::new(), format!("{USAGE}build-lengths: {why}\n"), 2),
    };
    let wide = sides.map(|(a, b)| (a - BACK, b + BACK));
    let mut read = [Read::default(), Read::default()];
    for log in logs(&common, wide[0].0.min(wide[1].0)) {
        each_line(&log, |line| {
            for (side, over) in read.iter_mut().zip(wide) {
                side.take(line, over);
            }
        });
    }
    let short = queue::short(&slots);
    let [before, after] = read.map(Read::whole);
    let sides = [
        report::Side::of(&before, &short, sides[0]),
        report::Side::of(&after, &short, sides[1]),
    ];
    reply(report::report(&sides), String::new(), 0)
}

#[cfg(test)]
mod tests;

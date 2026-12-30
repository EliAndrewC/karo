// THE REPORT AS THE SCREEN GETS IT (S3043), in the form the GM asked for on 2026-12-30: "that bulleted list format where things are broken
// down chronologically". A told task is its heading, then bullets in the order things happened, each with its time and a plain name, and
// indented under one the parts that explain it. Every step is in the page beside it ([`super::page`]).
//
// NOTHING IS ADDED UP BY KIND ACROSS THE TASK: the stretches of [`super::story`] keep their order, and only neighbors are joined, the
// shortest first, till few enough are left. A joined bullet is named by each kind of work that is a good part of it, and by every check in
// it, so the bullets come to the builders' clocks and none is an "other". No bullet shows a command's own text: [`plain`] says what it was for.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::super::super::super::events::fixed;
use super::calls::{self, short, Kind};
use super::story::{Answers, Stretch, GAP};
use super::{several, tested, Tested, Whole, REST};

// The bullets a task has where a shorter one can join its neighbor, and the most where none is that short: "six bullets or a few more".
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
pub const FEW: usize = 6;
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
pub const MOST: usize = 10;
// The indented lines a task has beside its most bullets.
// PROCESS: GUESS (the model the GM read on 2026-12-29: 7 bullets, 3 indented lines)
const UNDER: usize = 2;
// What a bullet or an indented line takes at the least, and an indented line's least share of its bullet.
// PROCESS: GUESS (the same model: 6 s of a check of 1m 55s has a line)
const LEAST_S: f64 = 10.0;
// PROCESS: GUESS (the form's own bound, as above)
const PART_S: f64 = 5.0;
// PROCESS: GUESS (the form's own bound, as above)
const PART: f64 = 0.05;
// PROCESS: GUESS (the form's own bound, as above)
const PARTS: usize = 3;
// The share of a bullet that a kind of work takes to be named in it.
// PROCESS: GUESS (a bullet names three kinds at the most, and hides none of a fifth of it)
const NAMED_AT: f64 = 0.2;
// The letters of one name, and how many tasks a note names before it counts the others.
// PROCESS: GUESS (one line each)
const NAME: usize = 60;
// PROCESS: GUESS (the form's own bound, as above)
const NAMED: usize = 3;

// Seconds as the short report says them.
pub fn brief(secs: f64) -> String {
    let whole = fixed(secs, 0).parse::<u64>().unwrap_or(0);
    match (whole / 3600, whole % 3600 / 60, whole % 60) {
        (0, 0, s) => format!("{s}s"),
        (0, m, 0) => format!("{m}m"),
        (0, m, s) => format!("{m}m {s}s"),
        (h, m, _) => format!("{h}h {m}m"),
    }
}

// What a make target is asked for.
const ASKED: [(&[&str], &str); 12] = [
    (
        &["split-count", "split-names"],
        "counting how the crates could be split",
    ),
    (
        &["task-time", "where-time", "ttt", "tasks-landed", "how-sure"],
        "measuring where the time goes",
    ),
    (&["plan-section"], "reading the plan"),
    (&["task-add"], "filing a task"),
    (
        &["decide", "plan-delta"],
        "getting the plan ready for its review",
    ),
    (&["help", "target"], "looking up a command"),
    (
        &["rule-history", "settled", "process-refs"],
        "looking up what was decided before",
    ),
    (&["crate-users"], "looking up what uses the changed code"),
    (&["rust-test", "hooks-test", "quick"], "running tests"),
    (
        &["builder-checks", "crate-checks", "static"],
        "running the checks",
    ),
    (&["builder-done"], "handing in"),
    (&["guard-messages"], "having the guards' messages judged"),
];

const THINKING: &str = "thinking, and writing the commands";
const NO_STEP: &str = "in steps that no log names";
const SCRIPT: &str = "running a script of its own";
const EDITS: &str = "writing and saving the edits";
const READING: &str = "reading and searching";

// A row of the full telling in words that hold no command.
pub fn plain(row: &str) -> String {
    if let Some((one, other)) = row.split_once(" beside ") {
        let (one, other) = (plain(one), plain(other));
        return if one == other {
            one
        } else {
            format!("{one}, and {other}")
        };
    }
    if row.starts_with(GAP) {
        return NO_STEP.to_owned();
    }
    if let Some(target) = row.strip_prefix("`make ").and_then(|r| r.split('`').next()) {
        let target = target.split(' ').next().unwrap_or_default();
        let known = ASKED.iter().find(|a| a.0.contains(&target));
        return known.map_or_else(
            || format!("running the project's {}", target.replace('-', " ")),
            |a| a.1.to_owned(),
        );
    }
    if let Some(command) = row.strip_prefix("running `") {
        let has = |words: &[&str]| words.iter().any(|w| command.contains(w));
        let said = match () {
            () if has(&["cargo ", "rustc "]) => "its own trial builds",
            () if has(&["tests/", "test.sh"]) => "running tests by hand",
            () if has(&["karo-gate", "l7r-gate"]) => "trying the tool out",
            () => SCRIPT,
        };
        return said.to_owned();
    }
    let said = match row {
        "running a program written out in the command" => SCRIPT,
        "deciding what to read"
        | "deciding to wait"
        | "writing the check's command"
        | "writing commands and scripts of its own"
        | "writing the hand-in's command and its commit message" => THINKING,
        "writing the edits" | "saving the edits" => EDITS,
        _ => row,
    };
    said.to_owned()
}

// Whether the bullet's own title says what the part `row` does, `kind` being one that it names.
fn in_title(kind: Kind, row: &str) -> bool {
    let thought = row == THINKING;
    match kind {
        Kind::Check | Kind::HandIn | Kind::Own => false,
        Kind::Read => thought || row == READING,
        Kind::Write | Kind::Plan | Kind::Report | Kind::File => {
            thought || row.starts_with("writing ") || row == "filing a task"
        }
        Kind::Review => thought || row.contains("review"),
        Kind::Wait => thought || row.starts_with("sleeping"),
    }
}

#[derive(Default)]
struct Bullet {
    secs: f64,
    // Each kind of work in it, in the order they first began.
    kinds: Vec<(Kind, f64)>,
    rows: BTreeMap<String, f64>,
    beside: BTreeMap<String, f64>,
    // What its own commands were at, the thinking before them left out.
    own: BTreeMap<String, f64>,
    // The first and the last of the checks it holds, by their number, and what they said of tests.
    checks: Option<(usize, usize)>,
    tested: Vec<Tested>,
    // Whose it is, and what stands before its title where that builder begins here.
    builder: usize,
    begins: String,
}

fn largest(of: &BTreeMap<String, f64>) -> Option<&String> {
    of.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|m| m.0)
}

impl Bullet {
    fn of(s: &Stretch, check: usize, answers: &Answers) -> Self {
        let mut out = Self {
            secs: s.secs(),
            kinds: vec![(s.kind, s.secs())],
            ..Self::default()
        };
        for (into, from) in [(&mut out.rows, &s.rows), (&mut out.beside, &s.beside)] {
            for (row, secs) in from {
                *into.entry(plain(row)).or_default() += secs;
            }
        }
        if s.kind == Kind::Own {
            out.own = out.rows.clone();
            out.own.retain(|row, _| row != THINKING && row != NO_STEP);
        }
        if s.kind == Kind::Check {
            out.checks = Some((check, check));
            out.tested = s
                .calls
                .iter()
                .filter_map(|c| tested(c, s, answers))
                .collect();
        }
        out
    }

    fn main(&self) -> Option<Kind> {
        let most = self.kinds.iter().max_by(|a, b| a.1.total_cmp(&b.1));
        most.map(|k| k.0)
    }

    // Takes `next`, which followed it.
    fn take(&mut self, next: Self) {
        self.secs += next.secs;
        for (kind, secs) in next.kinds {
            match self.kinds.iter_mut().find(|k| k.0 == kind) {
                Some(one) => one.1 += secs,
                None => self.kinds.push((kind, secs)),
            }
        }
        for (into, from) in [
            (&mut self.rows, next.rows),
            (&mut self.beside, next.beside),
            (&mut self.own, next.own),
        ] {
            for (row, secs) in from {
                *into.entry(row).or_default() += secs;
            }
        }
        self.checks = match (self.checks, next.checks) {
            (Some(a), Some(b)) => Some((a.0, b.1)),
            (a, b) => a.or(b),
        };
        self.tested.extend(next.tested);
    }

    // The kinds its title names: each that is a good part of it, the largest whatever its share, and the checks always.
    fn named(&self) -> Vec<Kind> {
        let main = self.main();
        let kinds = self.kinds.iter().filter(|(kind, secs)| {
            *secs >= NAMED_AT * self.secs || Some(*kind) == main || *kind == Kind::Check
        });
        kinds.map(|k| k.0).collect()
    }

    fn title(&self) -> String {
        let said = |kind: Kind| match (kind, self.checks) {
            (Kind::Check, Some((a, b))) if a == b => format!("check {a}"),
            (Kind::Check, Some((a, b))) if a + 1 == b => format!("checks {a} and {b}"),
            (Kind::Check, Some((a, b))) => format!("checks {a} to {b}"),
            (Kind::Own, _) => largest(&self.own).map_or_else(|| THINKING.to_owned(), Clone::clone),
            (Kind::Read, _) => "reading the task and code".to_owned(),
            (Kind::Plan, _) => "writing it up".to_owned(),
            (Kind::Review, _) => "the plan review".to_owned(),
            (Kind::Wait, _) => "waiting for a run to end".to_owned(),
            _ => kind.title().to_owned(),
        };
        let each: Vec<String> = self.named().into_iter().map(said).collect();
        format!("{}{}", self.begins, each.join("; then "))
    }

    // How many tests its checks ran, or why none did.
    fn tests(&self) -> String {
        let (mut ran, mut red, mut why) = (0, 0, None);
        for t in &self.tested {
            ran += t.ran;
            red += usize::from(t.red);
            why = why.or(t.why);
        }
        let mut out = Vec::new();
        if ran > 0 {
            out.push(format!("{} ran", several(ran, "test")));
        } else if let Some(why) = why {
            out.push(why.to_owned());
        }
        if red > 0 {
            out.push(format!("{red} came back red"));
        }
        out.iter().map(|o| format!(", {o}")).collect()
    }

    // The parts that explain most of it, each with its seconds, the longest first.
    fn parts(&self) -> Vec<(f64, String)> {
        let least = f64::max(PART_S, PART * self.secs);
        let (named, title) = (self.named(), self.title());
        let own = self.rows.iter().filter(|(row, _)| {
            !named.iter().any(|k| in_title(*k, row)) && !title.contains(row.as_str())
        });
        let own = own.map(|(row, secs)| (*secs, short(row, NAME)));
        let beside = self.beside.iter();
        let beside =
            beside.map(|(row, secs)| (*secs, format!("at the same time, {}", short(row, NAME))));
        let mut all: Vec<(f64, String)> = own.chain(beside).filter(|p| p.0 >= least).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.truncate(PARTS);
        all
    }
}

// `all` with neighbors joined: those of one kind, then the shortest with the one beside it, while it is too short for a bullet, or there
// are more than [`FEW`] and it is under [`REST`] of the whole, or there are more than `most`.
fn joined(mut all: Vec<Bullet>, most: usize) -> Vec<Bullet> {
    let whole: f64 = all.iter().map(|b| b.secs).sum();
    loop {
        // two of several kinds each stay apart, or one bullet would take in most of the task
        let alike = |w: &[Bullet]| {
            let named = w[0].named();
            w[0].builder == w[1].builder && named.len() == 1 && named == w[1].named()
        };
        let first = all.windows(2).position(alike);
        let least = || {
            let least = (0..all.len()).min_by(|a, b| all[*a].secs.total_cmp(&all[*b].secs))?;
            let secs = all[least].secs;
            let go = secs < LEAST_S || all.len() > FEW && secs < REST * whole || all.len() > most;
            // into the shorter of its neighbors, its own builder's before another's
            let near = [least.checked_sub(1), Some(least)].into_iter().flatten();
            let near = near.filter(|at| go && at + 1 < all.len());
            near.min_by(|a, b| {
                let of = |at: usize| {
                    let other = &all[if at == least { at + 1 } else { at }];
                    (other.builder != all[least].builder, other.secs)
                };
                let (a, b) = (of(*a), of(*b));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            })
        };
        let Some(at) = first.or_else(least) else {
            return all;
        };
        let next = all.remove(at + 1);
        all[at].take(next);
    }
}

// The bullets of the task `w`, at most `most`.
fn bullets(w: &Whole, answers: &Answers, most: usize) -> Vec<Bullet> {
    let (mut all, mut checks, mut ended) = (Vec::new(), 0, None);
    for (n, b) in w.builders.iter().enumerate() {
        for (at, s) in b.told.iter().enumerate() {
            checks += usize::from(s.kind == Kind::Check);
            let mut one = Bullet::of(s, checks, answers);
            one.builder = n;
            if let Some(end) = ended.filter(|_| at == 0) {
                let gap = f64::max(b.span.0 - end, 0.0);
                one.begins = format!("builder {}, {} later: ", n + 1, brief(gap));
            }
            all.push(one);
        }
        ended = Some(b.span.1);
    }
    joined(all, most)
}

// The bullets as lines, with the largest of their parts under them.
fn lines(all: &[Bullet], most: usize) -> String {
    let mut parts: Vec<(usize, f64, String)> = Vec::new();
    for (n, b) in all.iter().enumerate() {
        parts.extend(b.parts().into_iter().map(|(secs, row)| (n, secs, row)));
    }
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    parts.truncate((most + UNDER).saturating_sub(all.len()));
    let (mut out, mut at) = (String::new(), 0.0);
    for (n, b) in all.iter().enumerate() {
        // each ends at a whole second of the task's clock, so that what is shown adds up
        let from = f64::round(at);
        at += b.secs;
        let took = brief(f64::round(at) - from);
        let _ = writeln!(out, "- **{took}: {}**{}", b.title(), b.tests());
        for (_, secs, row) in parts.iter().filter(|p| p.0 == n) {
            let _ = writeln!(out, "  - {}: {row}", brief(*secs));
        }
    }
    out
}

// The task `w`, the `name` one: its heading and its bullets, at most `most`.
pub fn task((name, w): (&str, &Whole), answers: &Answers, most: usize) -> String {
    let logged = w.task.sum.at_work() * 60.0;
    let code = w.size.map_or_else(
        || "its commits not found".to_owned(),
        |s| several(s[1], "line") + " of code",
    );
    let heading = |took: f64, more: &str| {
        let task = short(&w.task.name, NAME);
        format!("\n## {name}: {task}, {}{more}, {code}\n", brief(took))
    };
    if w.builders.is_empty() {
        return heading(logged, "")
            + "- no transcript of its builder is found, so it cannot be told\n";
    }
    // the bullets come to the builders' clocks, so the heading says those
    let clocks = w.clocks();
    let differs = (clocks - logged).abs() > REST * clocks;
    let more = format!(" (the usage log has {})", brief(logged));
    heading(clocks, if differs { &more } else { "" }) + &lines(&bullets(w, answers, most), most)
}

// `each`, the first few by name and the others by their number.
pub fn named(each: &[String]) -> String {
    let first: Vec<String> = each.iter().take(NAMED).map(|e| short(e, NAME)).collect();
    let more = match each.len().saturating_sub(NAMED) {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    first.join("; ") + &more
}

// What stood out: the slowest of all took `times` the middle one's time; and the longest bullet of the tasks `told`, at most `most` each.
pub fn stood_out(told: &[&Whole], answers: &Answers, (times, most): (f64, usize)) -> String {
    let each = told.iter().flat_map(|w| {
        let all = bullets(w, answers, most).into_iter();
        all.map(|b| (b.secs, b.title(), &w.task.name))
    });
    let longest = each.max_by(|a, b| a.0.total_cmp(&b.0));
    let longest = longest.map_or_else(String::new, |(secs, title, task)| {
        format!(
            "; the longest stretch told is {} of {task}: {title}",
            brief(secs)
        )
    });
    format!(
        "What stood out: the slowest task took {} times the median{longest}.",
        fixed(times, 1)
    )
}

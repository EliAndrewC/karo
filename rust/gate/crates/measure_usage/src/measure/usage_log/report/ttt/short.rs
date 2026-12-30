// THE REPORT AS THE SCREEN GETS IT (S3043), in the form the GM asked for on 2026-12-30: "that bulleted list format where things are broken
// down chronologically". A told task is its heading, then bullets in the order things happened, each with its time and a plain name, and
// indented under one the parts that explain it; each step says what it was for ([`super::parts`]). Every step is in the page beside it ([`super::page`]).
//
// NOTHING IS ADDED UP BY KIND ACROSS THE TASK: the stretches of [`super::story`] keep their order, and only neighbors are joined, the
// shortest first, till few enough are left. A joined bullet is named by each step that is a good part of it or over 30 s, and by every check in
// it, so the bullets come to the builders' clocks and none is an "other". No bullet shows a command's own text: [`plain`] says what it was for.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::super::super::super::events::fixed;
use super::super::super::read::Call;
use super::calls::{short, targets, told, Kind, Scripts};
use super::names::{Helps, BY_HAND};
use super::parts::{Part, Teller};
use super::story::{Answers, Stretch};
use super::why::{cut, why};
use super::{several, Whole, REST};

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
pub const LEAST_S: f64 = 10.0;
// PROCESS: GUESS (the form's own bound, as above)
const PART_S: f64 = 5.0;
// PROCESS: GUESS (the form's own bound, as above)
const PART: f64 = 0.05;
// PROCESS: GUESS (the form's own bound, as above)
const PARTS: usize = 3;
// The share of a bullet that a kind of work takes to be named in it.
// PROCESS: GUESS (a bullet names three kinds at the most, and hides none of a fifth of it)
const NAMED_AT: f64 = 0.2;
// The seconds past which a step is named whatever its share.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const NAMED_S: f64 = 30.0;
// The letters of one name, and how many tasks a note names before it counts the others.
// PROCESS: GUESS (one line each)
const NAME: usize = 60;
// PROCESS: GUESS (the same)
const TITLE: usize = 90;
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
const ASKED: [(&[&str], &str); 21] = [
    (
        &["split-count", "split-names"],
        "counting which files a split of the project would move",
    ),
    (
        &[
            "task-time",
            "where-time",
            "ttt",
            "tasks-landed",
            "how-sure",
            "pace",
            "pace-report",
            "tiers",
            "tier-counts",
            "token-spend",
            "week-usage",
            "task-time-turns-and-tokens",
            "builder-turns",
            "builder-steps-cost",
            "throttle-spend",
            "high-effort",
            "busy-spend",
            "test-times",
            "trials",
            "sampler-report",
            "process-looks",
            "callgrind",
            "figures",
            "screen-turns",
            "question-misses",
        ],
        "making the project's reports of the builders' time and cost",
    ),
    (&["plan-section"], "reading the plan"),
    (&["task-add"], "filing a task"),
    (
        &["decide", "plan-delta", "plan-verdict"],
        "getting the plan ready for its review",
    ),
    (&["wait-reply"], "waiting for the plan review"),
    (&["help", "targets", "make-help"], LOOKED_UP),
    (
        &[
            "rule-history",
            "settled",
            "process-refs",
            "process-changes",
            "past-cases",
        ],
        "looking up what was decided before",
    ),
    (
        &["guard-log", "bash-calls", "complaints", "passed-over"],
        "looking up what was run and refused before",
    ),
    (
        &["owed", "claims-owed"],
        "looking up which reviews and checks are still to be done",
    ),
    (
        &["owe", "owed-done"],
        "noting which reviews and checks are still to be done",
    ),
    (
        &[
            "task-files",
            "queue",
            "pool",
            "pool-status",
            "builder-trees",
            "builder-steps",
            "lane",
        ],
        "looking over the tasks and who works them",
    ),
    (&["crate-users"], "looking up what uses the changed code"),
    (&["docs", "switches"], "looking up the project's pages"),
    (&["running-build", "tool-builds"], "looking up the builds"),
    (
        &["split-rename", "format", "guard-edit"],
        "renaming or reformatting with the project's own commands",
    ),
    (&["rust-test", "hooks-test", "quick"], "running tests"),
    (
        &[
            "builder-checks",
            "crate-checks",
            "static",
            "doc-checks",
            "coverage",
        ],
        "running the checks",
    ),
    (&["builder-done"], "handing in"),
    (
        &["guard-messages"],
        "looking which of the guards' messages need a review",
    ),
    (
        &["builder-brief", "builder-next"],
        "asking for the next task",
    ),
];

pub const LOOKED_UP: &str = "looking up what a project command does";
const THINKING: &str = "thinking, and writing the commands";
const EDITS: &str = "writing and saving the edits";
const READING: &str = "reading and searching";

// What the make target `target` is asked for; one that no row here names, by its own help line.
pub fn asked(target: &str, helps: &Helps) -> String {
    let known = ASKED.iter().find(|a| a.0.contains(&target));
    known.map_or_else(
        || {
            let help = helps.get(target).map(|h| format!(" ({})", short(h, NAME)));
            format!("`make {target}`{}", help.unwrap_or_default()).replace('`', "'")
        },
        |a| a.1.to_owned(),
    )
}

// What `call` was for.
pub fn called(call: &Call, (scripts, helps): (&Scripts, &Helps)) -> String {
    let made = targets(&call.command);
    let mut each: Vec<String> = made.iter().map(|t| asked(t, helps)).collect();
    each.sort();
    each.dedup();
    if each.len() > 1 {
        each.retain(|e| e != LOOKED_UP);
    }
    if !each.is_empty() {
        return each.join(" and ");
    }
    let row = told(call);
    if row.starts_with("running ") {
        return why(call, (scripts, helps));
    }
    plain(&row)
}

// A row of the full telling in words that hold no command, where a stretch has none of its own for it ([`Stretch::plain`]).
pub fn plain(row: &str) -> String {
    if row.starts_with(BY_HAND) {
        return "running the project's tool by hand".to_owned();
    }
    let said = match row {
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
    // Each step in it, in the order they first began.
    steps: Vec<Part>,
    rows: BTreeMap<String, f64>,
    beside: BTreeMap<String, f64>,
    // Whose it is, and what stands before its title where that builder begins here.
    builder: usize,
    begins: String,
}

impl Bullet {
    fn of(s: &Stretch, steps: Vec<Part>) -> Self {
        let mut out = Self {
            secs: s.secs(),
            steps,
            ..Self::default()
        };
        for (into, from) in [(&mut out.rows, &s.rows), (&mut out.beside, &s.beside)] {
            // what a command did in no logged step is told by what it was for, as its step
            let own = [Kind::Own, Kind::Wait, Kind::Check].contains(&s.kind);
            for (row, secs) in from
                .iter()
                .filter(|r| !own || !s.plain.contains_key(r.0) && !r.0.starts_with(BY_HAND))
            {
                let words = s.plain.get(row).cloned();
                *into.entry(words.unwrap_or_else(|| plain(row))).or_default() += secs;
            }
        }
        out
    }

    // Takes `next`, which followed it.
    fn take(&mut self, next: Self) {
        self.secs += next.secs;
        for step in next.steps {
            Part::add(&mut self.steps, step);
        }
        for (into, from) in [(&mut self.rows, next.rows), (&mut self.beside, next.beside)] {
            for (row, secs) in from {
                *into.entry(row).or_default() += secs;
            }
        }
    }

    // Whether it holds a check or the hand-in, whose time the reader looks for: it keeps a bullet of its own while there is room.
    fn kept(&self) -> bool {
        let of = |p: &Part| [Kind::Check, Kind::HandIn].contains(&p.kind);
        self.steps.iter().any(of)
    }

    // The steps its title names: each that is a good part of it or a long one, the largest whatever its share, and the checks always.
    fn named(&self) -> Vec<&Part> {
        let most = self.steps.iter().map(|p| p.secs).fold(0.0, f64::max);
        let least = f64::min(NAMED_AT * self.secs, NAMED_S).min(most);
        let named = self.steps.iter();
        named
            .filter(|p| p.secs >= least || p.kind == Kind::Check)
            .collect()
    }

    fn title(&self) -> String {
        let named = self.named();
        // the time of each, or a joined bullet would hide it
        let each = named.iter().map(|p| {
            if named.len() > 1 {
                format!("{} ({})", p.words(), brief(p.secs))
            } else {
                p.words()
            }
        });
        let each: Vec<String> = each.collect();
        format!("{}{}", self.begins, each.join("; then "))
    }

    // The parts that explain most of it, each with its seconds, the longest first.
    fn parts(&self) -> Vec<(f64, String)> {
        let least = f64::max(PART_S, PART * self.secs);
        let (named, title) = (self.named(), self.title());
        let own = self.rows.iter().filter(|(row, _)| {
            !named.iter().any(|p| in_title(p.kind, row)) && !title.contains(row.as_str())
        });
        let own = own.map(|(row, secs)| (*secs, cut(row, TITLE)));
        let beside = self.beside.iter();
        let beside =
            beside.map(|(row, secs)| (*secs, format!("at the same time, {}", cut(row, TITLE))));
        let mut all: Vec<(f64, String)> = own.chain(beside).filter(|p| p.0 >= least).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.truncate(PARTS);
        all
    }
}

// `all` with neighbors joined: those that open with one step, then the shortest with the one beside it, while it is too short for a bullet, or there
// are more than [`FEW`] and it is under [`REST`] of the whole. A check and a hand-in are joined to nothing till there are more than `most`,
// the hand-in then after the others ([`Bullet::kept`]).
fn joined(mut all: Vec<Bullet>, most: usize) -> Vec<Bullet> {
    let whole: f64 = all.iter().map(|b| b.secs).sum();
    loop {
        // the reader takes two in a row that open with one step for a fault of the report; commands of its own that were for different
        // things are no one step, or 21 minutes of S2749 were one bullet
        let alike = |w: &[Bullet]| {
            let opens = [w[0].named(), w[1].named()];
            let same = |a: &&Part, b: &&Part| a.key() == b.key();
            let same = opens[0]
                .first()
                .zip(opens[1].first())
                .is_some_and(|(a, b)| same(a, b));
            w[0].builder == w[1].builder && same
        };
        let first = all.windows(2).position(alike);
        let over = all.len() > most;
        // the pair to join the bullet `n` in: with the shorter of its neighbors, its own builder's before another's
        let pair = |n: usize| {
            let near = [n.checked_sub(1), Some(n)].into_iter().flatten();
            let near = near.filter(|at| at + 1 < all.len()).map(|at| {
                let other = &all[if at == n { at + 1 } else { at }];
                let rank = (other.builder != all[n].builder, other.kept() && !over);
                (rank, other.secs, at)
            });
            let near = near.filter(|(rank, _, _)| over || !rank.1 && !all[n].kept());
            near.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
                .map(|n| n.2)
        };
        let least = || {
            let short =
                |b: &Bullet| b.secs < LEAST_S || all.len() > FEW && b.secs < REST * whole || over;
            let each = (0..all.len()).filter(|n| short(&all[*n]));
            let ends = |b: &Bullet| b.steps.iter().any(|p| p.kind == Kind::HandIn);
            let each = each.filter_map(|n| Some((ends(&all[n]), all[n].secs, pair(n)?)));
            let least = each.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            least.map(|l| l.2)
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
    let (mut all, mut teller, mut ended) = (Vec::new(), Teller::of(w, answers), None);
    for (n, b) in w.builders.iter().enumerate() {
        for (at, s) in b.told.iter().enumerate() {
            let mut one = Bullet::of(s, teller.steps(s));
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
        let _ = writeln!(out, "- **{took}: {}**", b.title());
        for (_, secs, row) in parts.iter().filter(|p| p.0 == n) {
            let _ = writeln!(out, "  - {}: {row}", brief(*secs));
        }
    }
    out
}

// The task `w`, the `name` one: its heading and its bullets, at most `most`.
pub fn task((name, w): (&str, &Whole), answers: &Answers, most: usize) -> String {
    let code = w.size.map_or_else(
        || "its commits not found".to_owned(),
        |s| {
            let code = several(s[1], "line");
            format!("{code} of code, {} of tests, {} not code", s[2], s[3])
        },
    );
    let task = short(&w.name, NAME);
    // what it was, in the first words of its title
    let words = [": ", ". ", "; ", ", ", " (", " - "];
    let end = words.iter().filter_map(|e| w.title.find(e)).min();
    let what = cut(&w.title[..end.unwrap_or(w.title.len())], TITLE);
    let what = Some(what).filter(|t| !t.is_empty());
    let what = what.map_or_else(String::new, |t| format!(" ({t})"));
    let took = brief(w.secs());
    let heading = format!("\n## {name}: {task}{what}, {took}, {code}\n");
    if w.builders.is_empty() {
        return heading + "- no transcript of its builder is found, so it cannot be told\n";
    }
    heading + &lines(&bullets(w, answers, most), most)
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

// What stood out: the slowest of all took `times` the middle one's time; and the longest step of the tasks `told`, each at most as many as `most` says.
pub fn stood_out(told: &[&Whole], answers: &Answers, (times, most): (f64, &[usize])) -> String {
    let each = told.iter().zip(most).flat_map(|(w, most)| {
        let all = bullets(w, answers, *most).into_iter();
        let steps = all.flat_map(|b| b.steps);
        steps.map(|p| (p.secs, p.words(), &w.name))
    });
    let longest = each.max_by(|a, b| a.0.total_cmp(&b.0));
    let longest = longest.map_or_else(String::new, |(secs, title, task)| {
        format!(
            "; the longest step told is {} of {task}: {title}",
            brief(secs)
        )
    });
    format!(
        "What stood out: the slowest task took {} times the median{longest}.",
        fixed(times, 1)
    )
}

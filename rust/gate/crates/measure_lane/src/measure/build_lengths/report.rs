// The tables of `make build-lengths`, each figure of the two windows side by side, the earlier first.

use std::fmt::Write as _;

use super::queue::{at_once, more_places, Short};
use super::{builds, Build, ByLine, Read, Span};

// The classes by a build's seconds past its wait, each up to its edge. The edges are GUESSES: under 15 s nobody turns to other work, and past
// 3 minutes a builder's call has gone to the background.
// PROCESS: GUESS
const CLASSES: [(&str, f64); 4] = [
    ("under 15 s", 15.0),
    ("15 to 60 s", 60.0),
    ("1 to 3 min", 180.0),
    ("over 3 min", f64::INFINITY),
];
// The share of the time in which a build may still wait once the places named are added. A GUESS.
// PROCESS: GUESS
const WAITS: f64 = 0.1;
// The builds waiting at once that have a column of their own, 0 and up; the last column takes those above.
// PROCESS: NONE
const COLUMNS: usize = 4;
const BUILDS_HEAD: &str = "| ran, past its wait | builds | min an hour | middle s | 9 in 10 under s | waited for a first place, min an hour | of that wait, held a task up | ran and held a task up, min an hour | ran beside other work, min an hour |\n|---|---|---|---|---|---|---|---|---|\n";
const QUEUE_HEAD: &str = "A gain in the last column lands nothing sooner: it counts only by the load it takes off.\n\nBuilds that waited for a first place at once, the whole machine's, as shares of the time, by the line they stood in\n\n| line | when | waited, min an hour | none | 1 | 2 | 3 | 4 or more | more places, at least, for nobody to wait 90% of the time |\n|---|---|---|---|---|---|---|---|---|\n";
const FOOT: &str = "first: a long build of a prioritized task, ahead of every other long one; gate: a builder's build of karo-gate; short: one crate alone; critical: what promotion or a landing waits for.\nThe places are a least figure: with more compilers at once each is slower. A started build counts once, however many places it could have used.\n";

// What one window holds.
pub struct Side {
    over: Span,
    builds: Vec<Build>,
    // The builders' waits that belong to no build.
    loose: Vec<Span>,
    waits: ByLine,
    // When started builds were short of a further place; none where their log does not reach back to the window's start.
    short: Option<Vec<Span>>,
}

impl Side {
    pub fn of(read: &Read, short: &Short, over: Span) -> Self {
        let mut waits = ByLine::new();
        for w in &read.waits {
            let line = Some(w.line.as_str()).filter(|l| !l.is_empty());
            let line = line.unwrap_or("not said").to_owned();
            waits.entry(line).or_default().push(w.at);
        }
        let began = |b: &Build| (over.0..over.1).contains(&b.began);
        let (builds, loose) = builds(read);
        let told = short.since.is_some_and(|s| s <= over.0);
        Self {
            over,
            builds: builds.into_iter().filter(began).collect(),
            loose,
            waits,
            short: told.then(|| short.spans.clone()),
        }
    }

    // `seconds` of this window as minutes an hour.
    fn rate(&self, seconds: f64) -> f64 {
        // an empty sum is -0.0
        seconds * 60.0 / (self.over.1 - self.over.0) + 0.0
    }

    // The figures of the builds that ran `from` to `to` seconds: how many, their minutes an hour, the middle and ninth-in-ten seconds, the
    // waiting, and what held a task up.
    fn row(&self, (from, to): Span) -> [String; 8] {
        let holds = |b: &&Build| (from..to).contains(&b.ran);
        let of: Vec<&Build> = self.builds.iter().filter(holds).collect();
        let sum = |f: fn(&Build) -> f64| format!("{:.1}", self.rate(of.iter().map(|b| f(b)).sum()));
        let mut ran: Vec<f64> = of.iter().map(|b| b.ran).collect();
        ran.sort_by(f64::total_cmp);
        let at = |tenth: usize| ran.get(ran.len() * tenth / 10).copied();
        let secs = |tenth: usize| at(tenth).map_or_else(|| "-".to_owned(), |s| format!("{s:.0}"));
        [
            of.len().to_string(),
            sum(|b| b.ran),
            secs(5),
            secs(9),
            sum(|b| b.waited),
            sum(|b| b.wait_held.unwrap_or_default()),
            sum(|b| b.held.unwrap_or_default()),
            sum(|b| b.held.map_or(0.0, |h| b.ran - h)),
        ]
    }

    // The minutes an hour of the builds whose session has no call on record.
    fn unknown(&self) -> f64 {
        let none = self.builds.iter().filter(|b| b.held.is_none());
        self.rate(none.map(|b| b.ran).sum())
    }

    // The minutes an hour that `spans` lasted within the window, those side by side each counted.
    fn minutes(&self, spans: &[Span]) -> f64 {
        let held = at_once(spans, self.over);
        self.rate((0_u32..).zip(held).map(|(n, s)| f64::from(n) * s).sum())
    }

    // The waits that stood in `line`, in any where none is named.
    fn waits(&self, line: Option<&str>) -> Vec<Span> {
        let of = self.waits.iter();
        let of = of.filter(|(name, _)| line.is_none_or(|l| l == *name));
        of.flat_map(|(_, spans)| spans).copied().collect()
    }

    // The share of the time that 0, 1, 2 ... of `spans` were open, and how many more places would have left nobody waiting.
    fn queue(&self, spans: &[Span]) -> String {
        let held = at_once(spans, self.over);
        let mut shares = [0.0; COLUMNS + 1];
        for (n, s) in held.iter().enumerate() {
            shares[n.min(COLUMNS)] += 100.0 * s / (self.over.1 - self.over.0);
        }
        let shares = shares.map(|s| format!("{s:.0}%")).join(" | ");
        format!(
            "{:.1} | {shares} | {}",
            self.minutes(spans),
            more_places(&held, WAITS)
        )
    }
}

fn hours(over: Span) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a window's ends, positive epoch seconds"
    )]
    let of = |t: f64| karo_os::iso::utc(t as u64);
    format!("{}..{}", of(over.0), of(over.1))
}

pub fn report(sides: &[Side; 2]) -> String {
    let [a, b] = sides;
    let mut out = format!(
        "Builders' builds by length, before {} / after {}\n\n{BUILDS_HEAD}",
        hours(a.over),
        hours(b.over)
    );
    let mut from = 0.0;
    let classes = CLASSES.map(|(name, to)| (name, (std::mem::replace(&mut from, to), to)));
    for (name, of) in classes.into_iter().chain([("all", (0.0, f64::INFINITY))]) {
        let cells = a.row(of).into_iter().zip(b.row(of));
        let cells: Vec<String> = cells.map(|(x, y)| format!("{x} / {y}")).collect();
        let _ = writeln!(out, "| {name} | {} |", cells.join(" | "));
    }
    if a.unknown() + b.unknown() > 0.0 {
        let _ = writeln!(
            out,
            "In neither of the last two columns, as their session's calls are not on record: {:.1} / {:.1} min an hour.",
            a.unknown(),
            b.unknown()
        );
    }
    let _ = writeln!(
        out,
        "Waited with no build after, as where a run was stopped: {:.1} / {:.1} min an hour.",
        a.minutes(&a.loose),
        b.minutes(&b.loose)
    );
    out += QUEUE_HEAD;
    let mut row = |name: &str, side: usize, spans: Option<&[Span]>| {
        let none = || "not on record | | | | | | ".to_owned();
        let said = spans.map_or_else(none, |s| sides[side].queue(s));
        let _ = writeln!(out, "| {name} | {} | {said} |", ["before", "after"][side]);
    };
    let mut lines: Vec<&str> = sides
        .iter()
        .flat_map(|s| s.waits.keys().map(String::as_str))
        .collect();
    lines.sort_unstable();
    lines.dedup();
    for line in [None].into_iter().chain(lines.into_iter().map(Some)) {
        for (n, side) in sides.iter().enumerate() {
            row(line.unwrap_or("all"), n, Some(&side.waits(line)));
        }
    }
    for (n, side) in sides.iter().enumerate() {
        row(
            "started, short of a further place",
            n,
            side.short.as_deref(),
        );
    }
    out + FOOT
}

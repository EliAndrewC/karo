// A TOLD TASK IN A FEW LINES, short enough to be shown whole in one message (S3017): the stretches of [`super::story`] in their order, one
// line each with its steps. One under [`LEAST_S`] is told in the time of the one before it, and stretches of one kind that then follow
// each other are one line, so the lines still add up to the builder's clock.

use super::calls::Kind;
use super::clock;
use super::story::{Stretch, GAP};
use std::collections::BTreeMap;

// What a step or a stretch must take to be named.
// PROCESS: GUESS (the GM, 2026-12-29: the breakdown as bullets, in one message)
const LEAST_S: f64 = 10.0;

struct Line {
    kind: Kind,
    secs: f64,
    rows: BTreeMap<String, f64>,
    // The first and the last of the check runs it holds, by their number.
    checks: Option<(usize, usize)>,
}

impl Line {
    fn take(&mut self, other: Self) {
        self.secs += other.secs;
        for (row, secs) in other.rows {
            *self.rows.entry(row).or_default() += secs;
        }
        self.checks = match (self.checks, other.checks) {
            (Some(a), Some(b)) => Some((a.0, b.1)),
            (a, b) => a.or(b),
        };
    }

    fn title(&self) -> String {
        let runs = self.checks.map(|(a, b)| match b - a {
            0 => format!("check run {a}"),
            1 => format!("check runs {a} and {b}"),
            _ => format!("check runs {a} to {b}"),
        });
        match runs {
            Some(runs) if self.kind == Kind::Check => runs,
            Some(runs) => format!("{}, with {runs}", self.kind.title()),
            None => self.kind.title().to_owned(),
        }
    }

    fn said(&self) -> String {
        let mut rows: Vec<(&String, f64)> = self.rows.iter().map(|(r, s)| (r, *s)).collect();
        rows.retain(|r| r.1 >= LEAST_S);
        rows.sort_by(|a, b| b.1.total_cmp(&a.1));
        let rows: Vec<String> = rows
            .iter()
            .map(|(r, s)| format!("{} {r}", clock(*s)))
            .collect();
        let of = if rows.is_empty() { "" } else { ": " };
        let (took, title) = (clock(self.secs), self.title());
        format!("* **{took}: {title}**{of}{}\n", rows.join("; "))
    }
}

// The builder's `told`, a line a stretch.
pub fn lines(told: &[Stretch]) -> String {
    let mut out: Vec<Line> = Vec::new();
    let mut checks = 0;
    for s in told {
        let check = s.kind == Kind::Check;
        checks += usize::from(check);
        let mut line = Line {
            kind: s.kind,
            secs: s.secs(),
            rows: BTreeMap::new(),
            checks: check.then_some((checks, checks)),
        };
        for (row, secs) in &s.rows {
            // the gaps between steps are one step here: each has its place in the whole telling
            let row = if row.starts_with(GAP) {
                "in no logged step"
            } else {
                row
            };
            *line.rows.entry(row.to_owned()).or_default() += secs;
        }
        match out.last_mut() {
            Some(last) if last.kind == line.kind || line.secs < LEAST_S => last.take(line),
            // a first one too short to stand alone goes with what follows it
            Some(last) if last.secs < LEAST_S => {
                last.kind = line.kind;
                last.take(line);
            }
            _ => out.push(line),
        }
    }
    out.iter().map(Line::said).collect()
}

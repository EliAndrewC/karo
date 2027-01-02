// How many builds waited at once: for a first compiler place, by the starts and ends of the `slot-wait` lines; for a further one, by the
// `Lack` lines of the build slots' directory (the rustc crate's `slot/mark.rs`), which say when since S2659.

use std::path::Path;

use karo_os::iso;
use serde_json::Value;

use super::Span;

// The file moved aside, then the one written now.
const FILES: [&str; 2] = ["holds.1.jsonl", "holds.jsonl"];

// The seconds of `over` in which 0, 1, 2 ... of `spans` were open at once.
pub fn at_once(spans: &[Span], over: Span) -> Vec<f64> {
    let mut moves: Vec<(f64, bool)> = spans
        .iter()
        .map(|(a, b)| (a.max(over.0), b.min(over.1)))
        .filter(|(a, b)| a < b)
        .flat_map(|(a, b)| [(a, true), (b, false)])
        .collect();
    // one that ends as another begins is gone first
    moves.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
    let (mut held, mut open, mut at) = (vec![0.0], 0_usize, over.0);
    for (to, begins) in moves {
        held[open] += to - at;
        at = to;
        open = if begins { open + 1 } else { open - 1 };
        held.resize(held.len().max(open + 1), 0.0);
    }
    held[open] += over.1 - at;
    held
}

// The fewest more places with which a build would have waited at most `waits` of the time, by how many waited at once. A least figure.
pub fn more_places(held: &[f64], waits: f64) -> usize {
    let all: f64 = held.iter().sum();
    let over = |n: usize| held[n..].iter().skip(1).sum::<f64>();
    (0..held.len())
        .take_while(|n| over(*n) > waits * all)
        .count()
}

// The stretches in which a started build had no further place to take, and the time of the first line that says when; none where none does.
#[derive(Debug, Default, PartialEq)]
pub struct Short {
    pub spans: Vec<Span>,
    pub since: Option<f64>,
}

pub fn short(slots: &Path) -> Short {
    let mut out = Short::default();
    for file in FILES {
        super::each_line(&slots.join(file), |line| {
            let v: Value = serde_json::from_slice(line).unwrap_or_default();
            let end = iso::parse(v["t0"].as_str().unwrap_or_default());
            let (Some(end), Some(at)) = (end, v["at"].as_array()) else {
                return;
            };
            out.since = Some(out.since.map_or(end, |s| s.min(end)));
            out.spans.extend(at.iter().map(|x| {
                let [back, long] = [0, 1].map(|i| x[i].as_f64().unwrap_or_default());
                (end - back, end - back + long)
            }));
        });
    }
    out
}

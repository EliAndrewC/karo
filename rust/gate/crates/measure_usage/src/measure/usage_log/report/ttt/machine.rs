// HOW BUSY THE MACHINE WAS over a stretch of time, from the sampler's samples: load, memory, the waits for the processor and the disk, and
// the clock speed.

use std::path::Path;

use serde::Deserialize;
use serde_json::{json, Value};

use super::super::super::super::events::{fixed, ts};
use super::super::super::super::shared::{iso_of, samples};
use super::super::super::read::written;

// How far past a stretch a sample still tells of it, in seconds: they come once in twenty.
// PROCESS: GUESS (one sample on either side)
const NEAR_S: f64 = 20.0;

// A sample: when, then load, cores, GB of memory, the shares of the last ten seconds in which something waited for the processor and in
// which everything waited for the disk, and GHz.
type Sample = (f64, [Option<f64>; 6]);

pub struct Machine(Vec<Sample>);

// When the sample `line` was taken, as it is written; nothing where it does not say.
fn at(line: &str) -> &str {
    let rest = line.split_once("\"utc\":").map_or("", |l| l.1.trim_start());
    rest.trim_start_matches('"')
        .split('"')
        .next()
        .unwrap_or_default()
}

// What is read of a sample's line. The rest, each tree's memory and each program's, is most of it and is passed over unkept (S3613).
#[derive(Default, Deserialize)]
#[serde(default)]
struct Row {
    utc: String,
    load1: Value,
    cores: Value,
    cur: Value,
    cpu_ghz: Value,
    host: Option<Host>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Host {
    cpu_some: Value,
    io_full: Value,
}

fn sample(line: &str) -> Option<Sample> {
    let row: Row = serde_json::from_str(line).ok()?;
    let host = row.host.unwrap_or_default();
    let of = [
        row.load1.as_f64(),
        row.cores.as_f64(),
        row.cur.as_f64().map(|b| b / 1e9),
        host.cpu_some[0].as_f64(),
        host.io_full[0].as_f64(),
        row.cpu_ghz.as_f64(),
    ];
    Some((ts(&row.utc).ok()?, of))
}

impl Machine {
    // The samples from `since` to `until`. The others are a week's, and are passed over unparsed: they took a third of the report's time.
    pub fn read(common: &Path, (since, until): (f64, f64)) -> Self {
        let files = samples::files(&common.join(samples::DIR)).into_iter();
        let files = files.filter(|f| written(f) >= since);
        let (from, to) = (iso_of(since - NEAR_S), iso_of(until + NEAR_S));
        let texts = files.filter_map(|f| std::fs::read_to_string(f).ok());
        let mut all: Vec<Sample> = texts
            .flat_map(|t| {
                t.lines()
                    .filter(|l| (from.as_str()..=to.as_str()).contains(&at(l)))
                    .filter_map(sample)
                    .collect::<Vec<_>>()
            })
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self(all)
    }

    // The mean of the figure `n` over `span`; none where no sample holds it.
    fn mean(&self, (lo, hi): (f64, f64), n: usize) -> Option<f64> {
        let from = self.0.partition_point(|s| s.0 < lo - NEAR_S);
        let of = self.0[from..].iter().take_while(|s| s.0 <= hi + NEAR_S);
        let (mut sum, mut count) = (0.0, 0.0);
        for value in of.filter_map(|s| s.1[n]) {
            sum += value;
            count += 1.0;
        }
        (count > 0.0).then(|| sum / count)
    }

    // The machine over `whole`, as fields: each figure by its name, and beside it what it was in each of the `parts`. None where no sample of it is kept.
    pub fn told(&self, whole: (f64, f64), parts: &[(f64, f64)]) -> Value {
        if self.mean(whole, 0).is_none() {
            return Value::Null;
        }
        let said = |span: (f64, f64), n: usize, places: usize| {
            let mean = self.mean(span, n);
            mean.map_or_else(|| "unknown".to_owned(), |v| fixed(v, places))
        };
        let each = [
            ("programs", 0, 0),
            ("memory", 2, 1),
            ("processor", 3, 0),
            ("disk", 4, 1),
            ("speed", 5, 1),
        ];
        let of = |(name, n, places): (&str, usize, usize)| {
            let own: Vec<String> = parts.iter().map(|p| said(*p, n, places)).collect();
            json!([name, {"all": said(whole, n, places), "builders": own}])
        };
        json!({"cores": said(whole, 1, 0), "each": each.map(of)})
    }
}

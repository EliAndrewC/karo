// HOW BUSY THE MACHINE WAS over a stretch of time, from the sampler's samples: load, memory, the waits for the processor and the disk, and
// the clock speed.

use std::path::Path;

use serde_json::Value;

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

fn sample(line: &str) -> Option<Sample> {
    let row: Value = serde_json::from_str(line).ok()?;
    let host = &row["host"];
    let of = [
        row["load1"].as_f64(),
        row["cores"].as_f64(),
        row["cur"].as_f64().map(|b| b / 1e9),
        host["cpu_some"][0].as_f64(),
        host["io_full"][0].as_f64(),
        row["cpu_ghz"].as_f64(),
    ];
    Some((ts(row["utc"].as_str()?).ok()?, of))
}

impl Machine {
    // The samples from `since` on. The others are a week's, and are passed over unparsed: they took a third of the report's time.
    pub fn read(common: &Path, since: f64) -> Self {
        let files = samples::files(&common.join(samples::DIR)).into_iter();
        let files = files.filter(|f| written(f) >= since);
        let from = iso_of(since - NEAR_S);
        let texts = files.filter_map(|f| std::fs::read_to_string(f).ok());
        let mut all: Vec<Sample> = texts
            .flat_map(|t| {
                t.lines()
                    .filter(|l| at(l) >= from.as_str())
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

    // The machine over `whole`, a figure a line, in plain words; beside each what it was in each of the `parts`, where they are several.
    pub fn told(&self, whole: (f64, f64), parts: &[(f64, f64)]) -> Vec<String> {
        if self.mean(whole, 0).is_none() {
            return vec!["how busy the machine was: no sample of it was kept".to_owned()];
        }
        let said = |span: (f64, f64), n: usize, places: usize| {
            let mean = self.mean(span, n);
            mean.map_or_else(|| "unknown".to_owned(), |v| fixed(v, places))
        };
        let cores = said(whole, 1, 0);
        let on = format!(" programs at a time ran or waited to run on average, on {cores} cores");
        let each = [
            (0, 0, "", on.as_str()),
            (2, 1, "", " GB of memory was in use on average"),
            (
                3,
                0,
                "",
                "% of the time some program waited for the processor",
            ),
            (4, 1, "", "% of the time every program waited for the disk"),
            (5, 1, "the processor ran at ", " GHz"),
        ];
        let line = |(n, places, before, after): (usize, usize, &str, &str)| {
            let of = (1..).zip(parts);
            let of = of.map(|(i, p)| format!("builder {i}: {}", said(*p, n, places)));
            let of = of.collect::<Vec<_>>().join(", ");
            let of = if parts.len() > 1 {
                format!(" ({of})")
            } else {
                String::new()
            };
            format!("{before}{}{after}{of}", said(whole, n, places))
        };
        each.map(line).to_vec()
    }
}

// HOW BUSY THE MACHINE WAS over a stretch of time, from the sampler's samples: load, memory, the waits for the processor and the disk, and
// the clock speed.

use std::path::Path;

use memchr::memmem;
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

// What stands behind the first `name` in `text`.
fn after<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let at = memmem::find(text.as_bytes(), name.as_bytes())?;
    Some(&text[at + name.len()..])
}

// The figure behind `name`, of a list the first; none where what stands there is no number.
fn figure(text: &str, name: &str) -> Option<f64> {
    let rest = after(text, name)?.trim_start_matches([' ', '[']);
    rest.split([',', ']', '}']).next()?.trim().parse().ok()
}

// What is read of a sample's line, found by the names of its fields and never parsed: the rest, each tree's memory and each program's, is most of it
// (S3668). The machine's own figures stand before those of any part of it by the same name. A line cut short gives nothing.
fn sample(line: &str) -> Option<Sample> {
    let whole = line.trim_end().ends_with('}');
    let when = ts(at(line)).ok().filter(|_| whole)?;
    let host = after(line, "\"host\":").unwrap_or_default();
    let of = [
        figure(line, "\"load1\":"),
        figure(line, "\"cores\":"),
        figure(line, "\"cur\":").map(|b| b / 1e9),
        figure(host, "\"cpu_some\":"),
        figure(host, "\"io_full\":"),
        figure(line, "\"cpu_ghz\":"),
    ];
    Some((when, of))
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

#[cfg(test)]
mod tests {
    use super::*;

    // Catches the figure of a part of the machine, or of a program's own words, taken for the machine's; a figure that is none told as one; and a line cut
    // short believed.
    // Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
    #[test]
    fn a_sample_tells_the_machine_s_own_figures() {
        let words = "sh -c '{\"load1\":99,\"host\":{\"cpu_some\":[99]}}'";
        let parts = json!([{"cores": 3, "cur": 1, "cpu_some": [7.0], "io_full": [8.0]}]);
        let line = json!({"utc": "1970-01-01T00:01:00Z", "top_args": words, "cur": 2_000_000_000_u64, "load1": 50.7, "cores": 22,
            "cpu_ghz": null, "host": {"io_full": [0.25, 9.0], "cpu_some": [48.8, 1.0]}, "others": parts});
        let line = line.to_string();
        let want = [
            Some(50.7),
            Some(22.0),
            Some(2.0),
            Some(48.8),
            Some(0.25),
            None,
        ];
        assert_eq!(sample(&line), Some((60.0, want)));
        assert_eq!(sample(&line[..line.len() - 1]), None);
        let bare = json!({"utc": "1970-01-01T00:01:00Z", "load1": [], "others": parts});
        let host = sample(&bare.to_string()).map(|s| (s.1[0], s.1[3], s.1[4]));
        assert_eq!(host, Some((None, None, None)));
        assert_eq!(sample("{\"load1\": 1}"), None);
    }
}

#[cfg(test)]
mod told_tests {
    use super::Machine;

    // Catches a figure no sample of a part holds told as a number.
    // Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
    #[test]
    fn a_part_with_no_sample_says_unknown() {
        let mut figures = [None; 6];
        figures[0] = Some(1.0);
        let told = Machine(vec![(10.0, figures)]).told((0.0, 20.0), &[(5000.0, 5001.0)]);
        assert!(told.to_string().contains("\"unknown\""), "{told}");
    }
}

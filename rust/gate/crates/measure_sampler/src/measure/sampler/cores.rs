// How much of the machine's cores is in use, by this container and by the whole host: each sample's counters ([`sampled`]) and the
// report's line on them ([`line`]). The load counts what waits on the disk too, and `kinds` misses the compilers that sccache's server
// starts; the container's own counter holds every process in it.
//
// The time between two samples is the host's own, its busy and idle time together, and not the samples' `utc`: that is taken before the
// sample's slower reads, so on a loaded machine the two are seconds apart, and the share comes out over the whole.

use std::path::Path;

use serde_json::{Map, Value};

use super::report::median;
use super::{keyed, read};

// Microseconds of processor time since each counter began: the container's, and the host's busy and idle time over all its cores.
const OWN: &str = "cpu_us";
const BUSY: &str = "host_busy_us";
const IDLE: &str = "host_idle_us";
// Microseconds in one of `/proc/stat`'s hundredths of a second.
// PROCESS: NONE (a unit, no process decision)
const TICK_US: u64 = 10_000;

// The counters of a sample; one its file does not give is left out.
#[must_use]
pub fn sampled(proc: &Path, cgroup: &Path) -> Map<String, Value> {
    let mut out = Map::new();
    // the two files one after the other, so that they are of the same moment
    let (own, host) = (read(&cgroup.join("cpu.stat")), read(&proc.join("stat")));
    if let Some(us) = keyed(&own, "usage_usec") {
        out.insert(OWN.to_owned(), Value::from(us));
    }
    // user, nice, system, idle, iowait, irq, softirq, steal; the guests' time after them is in user's and nice's already
    let ticks: Vec<u64> = host
        .lines()
        .find_map(|l| l.strip_prefix("cpu "))
        .unwrap_or_default()
        .split_whitespace()
        .take(8)
        .filter_map(|w| w.parse().ok())
        .collect();
    if let [user, nice, system, idle, iowait, rest @ ..] = &ticks[..] {
        let busy = user + nice + system + rest.iter().sum::<u64>();
        out.insert(BUSY.to_owned(), Value::from(busy * TICK_US));
        out.insert(IDLE.to_owned(), Value::from((idle + iowait) * TICK_US));
    }
    out
}

// The report's line over `rows`, each a sample's time and fields, on a machine of `cores`. Two samples more than `gap_s` apart, or with a
// counter that fell (the container or the machine started again), have nothing between them.
#[must_use]
pub fn line(rows: &[(f64, &Map<String, Value>)], gap_s: f64, cores: f64) -> String {
    let of = |row: &Map<String, Value>| {
        let at = |key: &str| row.get(key)?.as_f64();
        Some([at(OWN)?, at(BUSY)?, at(IDLE)?])
    };
    let read: Vec<(f64, Option<[f64; 3]>)> = rows
        .iter()
        .map(|(at, row)| (*at, of(row)))
        .skip_while(|(_, counters)| counters.is_none())
        .collect();
    // each span's processor time: the container's, the host's, and all there was
    let spans: Vec<[f64; 3]> = read
        .windows(2)
        .filter(|w| w[1].0 - w[0].0 <= gap_s)
        .filter_map(|w| {
            let (was, is) = (w[0].1?, w[1].1?);
            let [own, busy, idle] = [0, 1, 2].map(|i| is[i] - was[i]);
            (own >= 0.0 && busy >= 0.0 && idle >= 0.0 && busy + idle > 0.0).then_some([
                own,
                busy,
                busy + idle,
            ])
        })
        .collect();
    if spans.is_empty() {
        return "  cores in use: not in these samples (written since S2941)\n".to_owned();
    }
    let sum = |i: usize| spans.iter().map(|s| s[i]).sum::<f64>();
    let told = |i: usize| {
        let mut each: Vec<f64> = spans.iter().map(|s| cores * s[i] / s[2]).collect();
        each.sort_by(f64::total_cmp);
        let mean = sum(i) / sum(2);
        format!(
            "{:.1} at the mean, {:.0}% (median {:.1}, {:.1} to {:.1})",
            cores * mean,
            100.0 * mean,
            median(&each),
            each[0],
            each[each.len() - 1]
        )
    };
    let held = read
        .iter()
        .filter(|(_, counters)| counters.is_some())
        .count();
    format!(
        "  cores in use, of {cores:.0}, over {} spans between samples: this container {}; the whole host {}. CORES READ {}% of the samples since the first that holds them\n",
        spans.len(),
        told(0),
        told(1),
        100 * held / read.len()
    )
}

#[cfg(test)]
mod tests;

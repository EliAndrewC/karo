// HOW OFTEN EACH GUARD TOOK HOW LONG on the events of which `stop-timing.tsv` keeps the slow guards alone: counted in `guard-times/` beside it, a
// file for every ten minutes, so that a guard's usual time on a tool call is known with no row a call. The guards' run counts ([`add`]) and
// `make step-times` reads ([`read`]).
//
// A file is a record for each event and guard: its name, then a count for each size of time, every count at its fixed place. So a hook parses
// nothing: it reads some tens of kilobytes, adds to some counts and writes them back. It never waits either: where another holds a file's
// lock it counts in the next of a few beside it, and the reader takes them all.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged

use std::io::{Read as _, Seek as _, Write as _};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// The processor seconds of all a record's runs stand at its end, so that it can be told whether the guard computes or waits.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

// PROCESS: NONE - the folder's name, in the guard log's directory
const DIR: &str = "guard-seconds";
// The folder of the files whose records end with their counts, which the guards of a tree older than S3638 write on.
// PROCESS: NONE
const BARE: &str = "guard-times";

// The seconds of a slot, whose load is taken out as a whole. Of hours none could be judged on 2026-12-26, where ten minutes left 199 minutes
// (docs/process/PROCESS_REVIEWED_DAILY/history.md, F537.T14).
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
pub const SLOT_S: u32 = 600;

// The files of one slot. A run that finds all of them held is not counted.
// PROCESS: GUESS
const BESIDE: usize = 8;

// How long a file is kept: the 14 days that a first `make step-times` reads back, and one more.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
const KEEP: Duration = Duration::from_secs(15 * 86_400);

// The sizes of time: twenty from each power of ten to the next, so each an eighth over the one before, where a flag is raised by half as much
// again; from ten microseconds to ten seconds, what lies outside counted in the first or last.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
const A_DECADE: f64 = 20.0;
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
const LEAST_S: f64 = 1e-5;
// PROCESS: NONE - the sizes from `LEAST_S` up: six powers of ten
const SIZES: usize = 120;

// PROCESS: NONE - the bytes of a record's name, `<event> <guard>`
const NAME: usize = 64;
// PROCESS: NONE - the bytes of a record's name and counts
const COUNTS: usize = NAME + 4 * SIZES;
// PROCESS: NONE - the bytes of a whole record, the microseconds of its runs last
const RECORD: usize = COUNTS + 8;

// Runs of a guard on an event that took the same time within the slot that began at `from`, in UTC seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Counted {
    pub event: String,
    pub guard: String,
    pub from: f64,
    pub secs: f64,
    pub runs: u32,
    // the processor seconds of one of them, as much of its time as of all that its record holds; none in a file that counts none
    pub cpu: Option<f64>,
}

// The slot that `at` falls in, as its files' names begin.
fn slot(at: SystemTime) -> String {
    let secs = at.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    crate::iso::utc(secs - secs % u64::from(SLOT_S))
}

// The place of the size that `secs` is of. A cast to a whole number stops at 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a place in a list"
)]
fn size(secs: f64) -> usize {
    (((secs / LEAST_S).log10() * A_DECADE) as usize).min(SIZES - 1)
}

// The middle of the size at `place`, in seconds.
fn middle(place: u32) -> f64 {
    LEAST_S * 10_f64.powf((f64::from(place) + 0.5) / A_DECADE)
}

// Counts each guard of `timings`, its seconds by the clock and by the processor, in the log's directory `log`. One that cannot be counted is
// dropped, as a row is.
pub fn add(log: &Path, event: &str, timings: &[(&str, f64, f64)], now: SystemTime) {
    let dir = log.join(DIR);
    let _ = std::fs::create_dir_all(&dir);
    for n in 0..BESIDE {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join(format!("{}.{n}", slot(now))));
        let Ok(mut file) = file else {
            return;
        };
        if !crate::tool::flock(&file, "-n") {
            continue;
        }
        let mut all = Vec::new();
        let _ = file.read_to_end(&mut all);
        let new = all.is_empty();
        count(&mut all, event, timings);
        let _ = file.rewind().and_then(|()| file.write_all(&all));
        // not by its closing alone: a child that another thread is starting holds a copy, and the next run then counted in a second file (r829)
        crate::tool::flock_released(&file);
        if new {
            [DIR, BARE].map(|d| swept(&log.join(d), &slot(now - KEEP)));
        }
        return;
    }
}

// Adds `timings` to the records `all`, one that is cut short being dropped.
fn count(all: &mut Vec<u8>, event: &str, timings: &[(&str, f64, f64)]) {
    all.truncate(all.len() / RECORD * RECORD);
    for (guard, secs, cpu) in timings {
        let mut name = format!("{event} {guard}").into_bytes();
        name.resize(NAME, 0);
        let had = all.chunks_exact(RECORD).position(|r| r[..NAME] == name);
        let at = had.map_or(all.len(), |n| n * RECORD);
        if had.is_none() {
            all.extend(&name);
            all.resize(at + RECORD, 0);
        }
        let place = at + NAME + 4 * size(*secs);
        let runs = number(&all[place..place + 4]) + 1;
        all[place..place + 4].copy_from_slice(&runs.to_le_bytes()[..4]);
        let end = at + COUNTS..at + RECORD;
        let more = Duration::from_secs_f64(cpu.max(0.0)).as_micros();
        let spent = number(&all[end.clone()]) + u64::try_from(more).unwrap_or_default();
        all[end].copy_from_slice(&spent.to_le_bytes());
    }
}

// The count that stands in these bytes, eight at most.
fn number(bytes: &[u8]) -> u64 {
    let last_first = bytes.iter().rev();
    last_first.fold(0, |all, b| all << 8 | u64::from(*b))
}

// Removes the files of `dir` from before the slot `first`; asked as a file is begun.
fn swept(dir: &Path, first: &str) {
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if *f.file_name() < *std::ffi::OsStr::new(first) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

// What was counted in the log's directory `log` in the slots that began from `from` to `until`, in UTC seconds.
#[must_use]
pub fn read(log: &Path, span: (f64, f64)) -> Vec<Counted> {
    let mut out = records(&log.join(DIR), RECORD, span);
    out.extend(records(&log.join(BARE), COUNTS, span));
    out
}

// The counts of the files of `dir`, whose records are of `size` bytes.
fn records(dir: &Path, size: usize, (from, until): (f64, f64)) -> Vec<Counted> {
    let mut out = Vec::new();
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = f.file_name();
        let at = name.to_str().and_then(|n| n.split_once('.'));
        let at = at.and_then(|(at, _)| crate::iso::parse(at));
        let Some(at) = at.filter(|at| from <= *at && *at < until) else {
            continue;
        };
        let all = std::fs::read(f.path()).unwrap_or_default();
        for r in all.chunks_exact(size) {
            let name = String::from_utf8_lossy(&r[..NAME]);
            let name = name.trim_end_matches('\0').split_once(' ');
            let (event, guard) = name.unwrap_or_default();
            let runs = (0..).zip(r[NAME..COUNTS].chunks_exact(4).map(number));
            let runs = runs.filter(|(_, n)| *n > 0);
            let runs = runs.map(|(p, n)| (middle(p), u32::try_from(n).unwrap_or(u32::MAX)));
            let runs: Vec<(f64, u32)> = runs.collect();
            let clock: f64 = runs.iter().map(|(secs, n)| secs * f64::from(*n)).sum();
            let spent = r.get(COUNTS..).filter(|b| !b.is_empty()).map(number);
            let share = spent.map(|us| Duration::from_micros(us).as_secs_f64() / clock);
            out.extend(runs.into_iter().map(|(secs, runs)| Counted {
                event: event.to_owned(),
                guard: guard.to_owned(),
                from: at,
                secs,
                runs,
                cpu: share.map(|s| s * secs),
            }));
        }
    }
    out
}

#[cfg(test)]
mod tests;

// What a kept log leaves out of its rows, so that a runner's memory follows the work at hand and not the log's whole history (S1003). The
// files hold every line still: nothing is taken from a log.
// - LONG LISTS ([`LISTS`]) stand beside the rows, as a hand-in's `built_on` does, each name's text once: four of them took 47 of the two
//   logs' 226 MB (2027-01-01). A copied row has its list again; a reader of the shared rows asks [`super::Rows::list`].
// - OLD LINES of finished checks ([`old`]), in a process that keeps its logs alone ([`super::enable`]): their readers ask for the last one,
//   or for a few days of them. They go as the log is read from its start, which a runner does at each new build of its tool.
// - OLD LINES of settled tasks, repairs, batches and holds ([`settled`]), there too.

use std::fs::File;
use std::path::Path;

use serde_json::Value;

mod settled;

// The lists kept beside the rows: a line whose first field is the second's word, and its list's field.
pub(super) const LISTS: [(&str, &str, &str); 4] = [
    ("move", "run-listed", "tasks"),
    ("event", "direct", "left"),
    ("event", "priority", "was"),
    ("event", "priority", "joined"),
];

// How far before the log's last line an old line is, in seconds: three days. GUESS: the longest look back of a reader of such lines is a day, and the days
// kept whole are most of what a runner keeps.
// PROCESS: GUESS
const OLD_S: f64 = 3.0 * 86_400.0;

// Promotion's line of a test run again alone, and how long before the cut it must be to be old: five days, so eight before the log's last line, since the
// writer of such a line asks whether the same test was reported in the seven before (`SOON_S` of `lane_tier`'s `snapshot/again.rs`).
const AGAIN: &str = "test-again";
// PROCESS: GUESS - the day past those seven
const AGAIN_S: f64 = 5.0 * 86_400.0;

// The events of promotion's tier of which an old line is left out, and those of any tier, which no reader of the kept rows asks for.
const OF_CHECKS: [&str; 9] = [
    "run", "recheck", "snapshot", "moved", "kept", "rebuilt", "rebuild", "start", "stop",
];
const OF_ANY: [&str; 2] = ["knob", "backup-push"];

// The lists of [`LISTS`] taken out of `v`, each with its field; one that holds anything but words stays.
pub(super) fn lists(v: &mut Value) -> Vec<(&'static str, Vec<String>)> {
    let mut out = Vec::new();
    for (key, word, field) in LISTS {
        if v[key] != word {
            continue;
        }
        let words = v[field].as_array().and_then(|a| {
            let words = a.iter().map(|w| w.as_str().map(str::to_owned));
            words.collect::<Option<Vec<String>>>()
        });
        if let (Some(words), Some(o)) = (words, v.as_object_mut()) {
            o.shift_remove(field);
            out.push((field, words));
        }
    }
    out
}

// What is left out of a kept log read from its start: the lines from before `before` that a finished check or something settled wrote.
pub(super) struct Cut {
    before: String,
    again_before: String,
    settled: settled::Settled,
}

impl Cut {
    // That of `file`, the lane's log or the pool's; none for any other, or for one with no time to cut at.
    pub(super) fn of(file: &Path) -> Option<Self> {
        let pool = file.ends_with(karo_text::names::POOL_LOG);
        if !pool && !file.ends_with(karo_text::names::LANE_LOG) {
            return None;
        }
        let before = if pool { pool_cut(file) } else { cut(file) }?;
        Some(Self {
            again_before: margin_before(&before, AGAIN_S),
            before,
            settled: settled::Settled::of(file, pool),
        })
    }

    // Whether the log's line `v` is left out. Asked of its lines in order.
    pub(super) fn out(&mut self, v: &Value) -> bool {
        let past = v["utc"].as_str().is_some_and(|u| u < &*self.before);
        if v["event"] == AGAIN {
            return v["utc"].as_str().is_some_and(|u| u < &*self.again_before);
        }
        past && (old(v, &self.before) || self.settled.goes(v, &self.before))
    }
}

// The time before which a line of the pool's log `file` is old: [`OLD_S`] before its last line that has one.
fn pool_cut(file: &Path) -> Option<String> {
    let mut last = None;
    let mut look = |line: &[u8]| {
        let v = serde_json::from_slice::<Value>(line).unwrap_or_default();
        last = v["utc"].as_str().map(str::to_owned);
        last.is_some()
    };
    let log = File::open(file).ok()?;
    karo_base::transcript::backward::lines_of(log, 1 << 16, u64::MAX, &mut look).ok()?;
    Some(margin_before(&last?, OLD_S))
}

// The time `seconds` before `utc`.
fn margin_before(utc: &str, seconds: f64) -> String {
    let at = (karo_os::iso::epoch(utc) - seconds).max(0.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "whole seconds of a time since 1970, held at 0 or more above"
    )]
    karo_os::iso::utc(at as u64)
}

// The time before which a line of the lane's log `file` is old: [`OLD_S`] before its last line, or the snapshot of promotion's last move of
// `develop` where that is earlier, since a reader asks what came after the move, and the next snapshot is numbered from the last one. None
// for a log that holds no such two.
fn cut(file: &Path) -> Option<String> {
    let (mut last, mut moved, mut from) = (None, false, None);
    let mut look = |line: &[u8]| {
        let sought: &[u8] = if moved { b"\"snapshot\"" } else { b"\"moved\"" };
        if last.is_some() && memchr::memmem::find(line, sought).is_none() {
            return false;
        }
        let Ok(v) = serde_json::from_slice::<Value>(line) else {
            return false;
        };
        let utc = v["utc"].as_str().map(str::to_owned);
        if v["tier"] == "check" && moved && v["event"] == "snapshot" {
            from.clone_from(&utc);
        }
        moved |= v["tier"] == "check" && v["event"] == "moved";
        last = last.take().or(utc);
        from.is_some()
    };
    let log = File::open(file).ok()?;
    karo_base::transcript::backward::lines_of(log, 1 << 16, u64::MAX, &mut look).ok()?;
    let margin = margin_before(&last?, OLD_S);
    from.map(|f| f.min(margin))
}

// Whether `v` is a line of a finished check from before `cut`. A red run or re-check stays, and a move of `develop` that names a repair: what answers a
// repair is read from them for as long as it is open.
fn old(v: &Value, cut: &str) -> bool {
    let event = v["event"].as_str().unwrap_or_default();
    let of_checks = v["tier"] == "check"
        && OF_CHECKS.contains(&event)
        && (!["run", "recheck"].contains(&event) || v["code"] == 0)
        && v["repair"].is_null();
    (of_checks || OF_ANY.contains(&event)) && v["utc"].as_str().is_some_and(|u| u < cut)
}

#[cfg(test)]
mod tests;

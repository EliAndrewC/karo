// What a kept log leaves out of its rows, so that a runner's memory follows the work at hand and not the log's whole history (S1003). The
// files hold every line still: nothing is taken from a log.
// - LONG LISTS ([`LISTS`]) stand beside the rows, as a hand-in's `built_on` does, each name's text once: four of them took 47 of the two
//   logs' 226 MB (2027-01-01). A copied row has its list again; a reader of the shared rows asks [`super::Rows::list`].
// - OLD LINES of finished checks ([`old`]), in a process that keeps its logs alone ([`super::enable`]): their readers ask for the last one,
//   or for a few days of them. They go as the log is read from its start, which a runner does at each new build of its tool.

use std::fs::File;
use std::path::Path;

use serde_json::Value;

// The lists kept beside the rows: a line whose first field is the second's word, and its list's field.
pub(super) const LISTS: [(&str, &str, &str); 4] = [
    ("move", "run-listed", "tasks"),
    ("event", "direct", "left"),
    ("event", "priority", "was"),
    ("event", "priority", "joined"),
];

// How far before the log's last line an old line is, in seconds: a week. GUESS: the longest look back of a reader of such lines is a day.
// PROCESS: GUESS
const OLD_S: f64 = 7.0 * 86_400.0;

// The events of promotion's tier of which an old line is left out, and those of any tier, which no reader of the kept rows asks for.
const OF_CHECKS: [&str; 8] = [
    "run", "snapshot", "moved", "kept", "rebuilt", "rebuild", "start", "stop",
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

// The time before which a line of the lane's log `file` is old: [`OLD_S`] before its last line, or the snapshot of promotion's last move of
// `develop` where that is earlier, since a reader asks what came after the move, and the next snapshot is numbered from the last one. None
// for a log that holds no such two.
pub(super) fn cut(file: &Path) -> Option<String> {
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
    let week = (karo_os::iso::epoch(&last?) - OLD_S).max(0.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "whole seconds of a time since 1970, held at 0 or more above"
    )]
    let week = karo_os::iso::utc(week as u64);
    from.map(|f| f.min(week))
}

// Whether `v` is a line of a finished check from before `cut`. A red run stays, and a move of `develop` that names a repair: what answers a
// repair is read from them for as long as it is open.
pub(super) fn old(v: &Value, cut: &str) -> bool {
    let event = v["event"].as_str().unwrap_or_default();
    let of_checks = v["tier"] == "check"
        && OF_CHECKS.contains(&event)
        && (event != "run" || v["code"] == 0)
        && v["repair"].is_null();
    (of_checks || OF_ANY.contains(&event)) && v["utc"].as_str().is_some_and(|u| u < cut)
}

#[cfg(test)]
mod tests;

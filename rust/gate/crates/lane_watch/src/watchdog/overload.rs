// An overloaded machine, said once an overload with who uses it ([`who`]), so that someone weighs what to do by a written list,
// `docs/process/question-lists/overload.md`. Three times from 2026-12-28 to 2027-01-01 it stood overloaded for hours and the GM was the one to
// notice. Nothing is lowered here: whoever answers the list does that, and says what they did by `make overload DID= WHY=` ([`cli`]).
//
// What is read is the time work waits, from the memory sampler's lines, never the load average, which counts what waits for the disk too. It
// is the host's figure or our own container's, whichever is higher: what others run slows us as much, and the alarm says whose it is.
//
// An overload is noted in [`FILE`] once its figures are in the watchdog's log ([`EVENT`]), so that a look cut short is made again a minute on.
// The note holds the alarm's line, given at each check until the watch has handed it on ([`handed`]): the child that reads may be killed between.
//
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use serde_json::{json, Value};

use super::{record, reply, stamp, Finding};
use crate::locks;

pub mod who;

// The finding's kind, and the log's events: an overload with its figures, and its answer.
pub const KIND: &str = "overloaded";
pub const EVENT: &str = "overload";
pub const ANSWER: &str = "overload-answer";
// The overload under way or the last, in the lane's directory: its start, the last minute past a line, the alarm's line and
// whether it was handed on.
const FILE: &str = "overload.json";

// The waits read, each with its field in a sample, its words, its line in per cent of the time and that line's knob. The lines are near the
// 95th percentile of a week's samples (50.0, 19.8, 4.1), and catch the three overloads known
// (docs/process/COORDINATOR_KEPT_AWAKE/measurements/2027-01-01/s2510-overload-lines/results.md).
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered
const WAITS: [(&str, &str, f64, &str); 3] = [
    (
        "cpu_some",
        "work waited for a processor",
        50.0,
        "LANE_WATCHDOG_OVERLOAD_CPU",
    ),
    (
        "io_full",
        "all work waited for the disk",
        20.0,
        "LANE_WATCHDOG_OVERLOAD_IO",
    ),
    (
        "mem_full",
        "all work waited for memory",
        5.0,
        "LANE_WATCHDOG_OVERLOAD_MEM",
    ),
];
// GUESS knob (`LANE_WATCHDOG_OVERLOAD_S`): the seconds whose mean is held to the lines. Over the same week 20 minutes gave 18 alarms for 22.
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered
const LENGTH_S: f64 = 600.0;
const LENGTH_KNOB: &str = "LANE_WATCHDOG_OVERLOAD_S";
// GUESS: an overload is over once this long has passed with no such mean past a line. Half of it gave 32 alarms for 22.
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered
const QUIET_S: f64 = 3_600.0;
// The seconds between two samples. A stretch with under half its samples says nothing.
// PROCESS: NONE - the sampler's own interval
const SAMPLE_S: f64 = 10.0;

// What an answer may say was done, each as the refusal explains it.
const DEEDS: [(&str, &str); 8] = [
    ("postponed", "work that can wait was stopped or put off"),
    ("mended", "a runaway or needless work was ended or filed"),
    ("tests", "fewer test processes side by side"),
    ("builders", "a trial of fewer builders was opened"),
    ("places", "a trial of fewer compiler places was opened"),
    (
        "nothing",
        "overloaded, and waiting work still gets done as fast",
    ),
    (NONE, "no overload: the alarm was wrong"),
    ("other", "none of these: WHY= says what"),
];
const NONE: &str = "none";

// The mean of each wait over the samples `lines` of the last `length` seconds to `now`, in the order of [`WAITS`]; none where too few stand.
fn means(lines: &str, now: f64, length: f64) -> Option<[f64; 3]> {
    let (mut sums, mut n) = ([0.0; 3], 0.0);
    for line in lines.lines().rev() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let at = row["utc"].as_str().and_then(karo_os::iso::parse);
        let Some(at) = at.filter(|t| *t <= now) else {
            continue;
        };
        if at <= now - length {
            break;
        }
        for (sum, (wait, ..)) in sums.iter_mut().zip(WAITS) {
            // the kernel's average of five minutes
            let of = |place: &str| row[place][wait][2].as_f64().unwrap_or_default();
            *sum += of("host").max(of("own"));
        }
        n += 1.0;
    }
    (n * SAMPLE_S * 2.0 >= length).then(|| sums.map(|s| s / n))
}

// The means in words, each past its line in `lines` marked.
fn said(means: &[f64; 3], lines: &[f64; 3]) -> String {
    let each: Vec<String> = (0..3)
        .map(|i| {
            let past = if means[i] >= lines[i] {
                format!(" (line {})", lines[i])
            } else {
                String::new()
            };
            format!("{} {:.0}%{past}", WAITS[i].1, means[i])
        })
        .collect();
    each.join(", ")
}

fn file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join(FILE)
}

fn samples(common: &Path) -> String {
    super::hooks::tail(&common.join(karo_gate_memory::memuse::SAMPLES))
}

// What [`found`] asks of the world.
pub struct Reads<'a> {
    pub common: &'a Path,
    pub env: &'a dyn Fn(&str) -> Option<String>,
    // Who uses the machine now, in one line.
    pub who: &'a dyn Fn() -> String,
}

fn kept(common: &Path) -> Value {
    let text = std::fs::read_to_string(file(common)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

fn put(common: &Path, note: &Value) -> std::io::Result<()> {
    karo_os::file_swap::put(&file(common), note.to_string().as_bytes())
}

// Notes that the alarm was handed on, so that no later check gives it again. One that cannot be noted is given again.
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered
pub fn handed(common: &Path) {
    let mut note = kept(common);
    note["said"] = json!(true);
    let _ = put(common, &note);
}

fn finding(line: &str, from: f64) -> Finding {
    Finding {
        kind: KIND,
        line: line.to_owned(),
        evidence: json!({"from": stamp(from)}),
    }
}

// The alarm of `note` again, where it was not handed on.
fn unsaid(note: &Value) -> Option<Finding> {
    let line = note["line"].as_str().filter(|_| note["said"] == false)?;
    Some(finding(line, note["from"].as_f64()?))
}

// The finding at `now`, where the machine is overloaded and was not within the last hour, or its alarm was not yet handed on.
#[must_use]
pub fn found(r: &Reads, now: f64) -> Option<Finding> {
    // a knob that is no number is the default
    let knob = |k, d| locks::knob(r.env, k, d).unwrap_or(d);
    let length = knob(LENGTH_KNOB, LENGTH_S);
    let lines = WAITS.map(|(_, _, line, k)| knob(k, line));
    let means = means(&samples(r.common), now, length)?;
    if !means.iter().zip(&lines).any(|(m, l)| m >= l) {
        return unsaid(&kept(r.common));
    }
    let mut note = kept(r.common);
    if note["last"].as_f64().is_some_and(|t| now - t <= QUIET_S) {
        note["last"] = json!(now);
        // one that cannot be noted is said again an hour on, and costs the watch nothing
        let _ = put(r.common, &note);
        return unsaid(&note);
    }
    let (waits, who) = (said(&means, &lines), (r.who)());
    let line = format!(
        "watchdog: THE MACHINE IS OVERLOADED - over the last {:.0} minutes {waits}. {who}. Go through docs/process/question-lists/overload.md, its first \
         question first (`make overload` prints the figures again), and answer it: make overload DID=<{}> WHY=\"<what the figures show>\"",
        length / 60.0,
        DEEDS.map(|(d, _)| d).join("|")
    );
    let row = json!({"utc": stamp(now), "t": now, "event": EVENT, "waits": waits, "who": who});
    // one whose record or note cannot be written is made again at the next check, and not said each minute unrecorded
    record(r.common, &row).ok()?;
    let note = json!({"from": now, "last": now, "line": line, "said": false});
    put(r.common, &note).ok()?;
    Some(finding(&line, now))
}

// The overloads of `log`, each with what its answer says was done, where it has one.
fn overloads(log: &[Value]) -> Vec<Option<String>> {
    let mut out: Vec<Option<String>> = Vec::new();
    for l in log {
        if l["event"] == EVENT {
            out.push(None);
        } else if l["event"] == ANSWER {
            if let Some(last) = out.last_mut() {
                *last = l["did"].as_str().map(str::to_owned);
            }
        }
    }
    out
}

// The overloads of `log` counted by what was done, for `make watchdog-report`.
#[must_use]
pub fn tally(log: &[Value]) -> String {
    let all = overloads(log);
    let mut deeds: BTreeMap<&str, usize> = BTreeMap::new();
    for did in all.iter().flatten().flat_map(|d| d.split(',')) {
        *deeds.entry(did).or_default() += 1;
    }
    let of_none = deeds.get(NONE).copied().unwrap_or(0);
    let each: Vec<String> = deeds.iter().map(|(d, n)| format!("{d} {n}")).collect();
    format!(
        "RAISED {}, UNANSWERED {}, WRONG {of_none}; what was done: {}",
        all.len(),
        all.iter().filter(|a| a.is_none()).count(),
        if each.is_empty() {
            "nothing yet".to_owned()
        } else {
            each.join(", ")
        }
    )
}

// The answer `did` and `why` to the last overload of `log`, as the log's line at `now`.
fn answer(log: &[Value], did: &str, why: &str, now: f64) -> Result<Value, String> {
    let given: Vec<&str> = did.split(',').map(str::trim).collect();
    if let Some(odd) = given.iter().find(|g| !DEEDS.iter().any(|(d, _)| d == *g)) {
        let each = DEEDS.map(|(d, is)| format!("{d} ({is})")).join(", ");
        return Err(format!(
            "overload: DID={odd} is none of these, one or more with a comma between: {each}"
        ));
    }
    if !karo_base::escape::enough(why) {
        return Err("overload: WHY= says what the figures showed, two words or more".to_owned());
    }
    if overloads(log).is_empty() {
        return Err("overload: no overload has been said, so none can be answered".to_owned());
    }
    Ok(
        json!({"utc": stamp(now), "t": now, "event": ANSWER, "did": given.join(","), "why": why.trim()}),
    )
}

// `make overload`: how long work waits now and who uses the machine, `who` its page; or, with `DID=`, the last overload answered.
#[must_use]
pub fn cli(r: &Reads, now: f64) -> Reply {
    let log = super::lines(r.common);
    if let Some(did) = (r.env)("DID").filter(|d| !d.trim().is_empty()) {
        let why = (r.env)("WHY").unwrap_or_default();
        let kept = answer(&log, &did, &why, now).and_then(|l| record(r.common, &l));
        return match kept {
            Ok(()) => reply(
                format!(
                    "overload: answered ({did}); so far: {}\n",
                    tally(&super::lines(r.common))
                ),
                String::new(),
                0,
            ),
            Err(why) => reply(String::new(), why + "\n", 2),
        };
    }
    let waits = means(&samples(r.common), now, LENGTH_S).map_or_else(
        || "the sampler has too few lines of the last ten minutes: make sampler-start".to_owned(),
        |m| {
            format!(
                "over the last ten minutes {}",
                said(&m, &WAITS.map(|w| w.2))
            )
        },
    );
    reply(
        format!("overload: {waits}\n{}\n", (r.who)()),
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;

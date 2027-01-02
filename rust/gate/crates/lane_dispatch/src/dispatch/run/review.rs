// THE DAILY REVIEW, STARTED BY THE RUNNER after about a day's worth of finished tasks (537 T01). A run is `make process-review KEEP=1` (the `process_review` crate),
// which writes rows; where its last row asks for an agent, that one is started here, its tokens counted by its transcript, and ended at its bound;
// once it has ended `make process-review-answered` takes its last message and writes the next row. What is asked of whom stands there alone.
//
// Each step is a `move` line of the lane's log: [`BEGUN`], a run started; [`ASKED`], an agent started; [`CLOSED`], its answers taken.
//
// A RUN IS DUE when the tasks finished since the last began reach the median of a day's count, never within `least-hours` of it and at the latest
// after `most-hours` where any was finished. Nothing of the lane waits for it. A run that never closed is filed as a task when the next begins
// ([`late`]). While the settings' file does not say `on`, no run begins and no agent is started; one at work is still read.
//
// A RUN THAT ENDED, whole or broken off, wakes the session once ([`tell`]).
// PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_lane_facts::watch_filing::Filing;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

use super::super::account::spend;
use super::super::builder::SHELL;
use super::one_reader::{program, start, unclosed, wrote};
use super::restart::{bounded, is, text, At, REVIEW_S};
use super::{soft_cap, ENDED};
use crate::log;

pub const BEGUN: &str = "review-begun";
pub const ASKED: &str = "review-asked";
pub const CLOSED: &str = "review-closed";
const SETTINGS: &str = ".settings/process-review.json";
// The seconds of a day.
// PROCESS: NONE - a unit, no setting
const DAY_S: f64 = 86_400.0;
// The run, let go at once: its words go to a file of their own, since a pipe held open would hold the runner.
const RUN: &str = "setsid -f nice -n 10 make -s process-review KEEP=1 > \"$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/process-review.out\" 2>&1 < /dev/null";

// Whether the agent last started still lives: the runner does not count as idle while one does.
#[must_use]
pub fn in_flight(lines: &[Value], proc: &Path) -> bool {
    unclosed(lines, (ASKED, CLOSED)).is_some_and(|a| super::lives(proc, a))
}

// The hours since each task was last finished, by the ends of builders that owed nothing.
fn finished(lines: &[Value], clock: f64) -> Vec<f64> {
    let mut last: BTreeMap<&str, f64> = BTreeMap::new();
    for l in lines.iter().filter(|l| is(l, ENDED) && l["owes"] == false) {
        last.insert(l["task"].as_str().unwrap_or_default(), super::started_at(l));
    }
    last.into_values().map(|t| clock - t).collect()
}

// Whether a run is due at `clock`, by the limits of `set`.
fn due(set: &Value, lines: &[Value], clock: f64) -> bool {
    let hours = |k: &str| set[k].as_f64().unwrap_or(f64::INFINITY) * 3600.0;
    let began = lines.iter().rfind(|l| is(l, BEGUN)).map(super::started_at);
    let since = began.map_or(DAY_S, |t| clock - t);
    if since < hours("least-hours") {
        return false;
    }
    let ages = finished(lines, clock);
    let count = |from: f64, to: f64| ages.iter().filter(|a| **a >= to && **a < from).count();
    let new = count(since, 0.0);
    if since >= hours("most-hours") && new > 0 {
        return true;
    }
    let days = u32::try_from(set["days"].as_u64().unwrap_or(1)).unwrap_or(1);
    let ends = (0..days).map(|d| f64::from(d) * DAY_S);
    let mut each: Vec<usize> = ends.map(|to| count(to + DAY_S, to)).collect();
    each.sort_unstable();
    new > 0
        && each
            .get(each.len() / 2)
            .is_some_and(|median| new >= *median)
}

// The task for the run begun at `since`, which never closed.
fn late(since: &str) -> Filing {
    Filing {
        key: format!("review-late-{since}"),
        mark: "the daily review does not end".to_owned(),
        title: "make process-review, the daily look at where the time went, begins and never ends".to_owned(),
        note: format!("the run begun at {since} has no closing row in karo-lane/process-review.jsonl"),
        asks: "Find why (karo-lane/process-review.out, the review- moves of the lane's log) and mend it. It is done when `make process-review-report` shows a new run that ended.".to_owned(),
        ..Filing::default()
    }
}

// The run that is at its end, and its words: closed by the row `last`, or broken off, where nothing followed its start or its last answers for
// [`REVIEW_S`].
fn ended(lines: &[Value], last: Option<&Value>, clock: f64) -> Option<(String, String)> {
    let row = last.unwrap_or(&Value::Null);
    let step = lines
        .iter()
        .rfind(|l| is(l, BEGUN) || is(l, ASKED) || is(l, CLOSED));
    let broken = step.filter(|s| {
        let silent = if is(s, BEGUN) {
            // a run is stamped as it begins, a moment after its start
            text(row, "run") < text(s, "utc")
        } else {
            is(s, CLOSED) && s["run"] == row["run"] && s["n"] == row["n"]
        };
        silent && clock - super::started_at(s) > REVIEW_S
    });
    if let Some(s) = broken {
        let run = text(s, if is(s, BEGUN) { "utc" } else { "run" });
        let words = format!("RUN {run}: it broke off and filed nothing, see karo-lane/process-review.out and its page, if it has one: karo-lane/process-review-{}.md", run.replace(':', ""));
        return Some((run, words));
    }
    let words = row["tell"].as_str().filter(|_| row["closed"] == true)?;
    Some((text(row, "run"), words.to_owned()))
}

// Wakes the session with the words of a run at its end, once a run: the line that wakes it is itself the record that it was told, so a runner
// started again, or one cut off, neither repeats nor loses it.
// PROCESS: COORDINATOR_KEPT_AWAKE.woken_only_to_act
fn tell(at: At<'_>, lines: &[Value], (run, words): &(String, String)) {
    let told = |l: &Value| l["event"] == "owed" && l["review"] == run.as_str();
    if !lines.iter().any(told) {
        let line = format!(
            "lane: the daily process review ended - tell the GM in a line of plain words: {words}"
        );
        // one that could not be written is tried again at the next sweep
        let _ = log::append(
            at.common,
            at.now,
            "owed",
            &json!({"review": run, "line": line}),
        );
    }
}

// The tokens of every kind that the agent of the move `a` has used, by its transcript and its sub-agents'.
fn tokens(at: At<'_>, a: &Value) -> u64 {
    use karo_records::ledger::cost;
    let session = spend::projects(at.env)
        .and_then(|root| cost::session_transcript(&text(a, "session"), &root));
    let files = session.map(|s| spend::files(&s)).unwrap_or_default();
    let of = |f: &std::path::PathBuf| {
        let said = std::fs::read_to_string(f).unwrap_or_default();
        let lines: Vec<String> = said.lines().map(str::to_owned).collect();
        cost::cost(&lines).map_or(0, |c| c.input + c.output)
    };
    let used: i64 = files.iter().map(of).sum();
    u64::try_from(used).unwrap_or(0)
}

// Hands what the agent of the move `a` said to the run; the move written.
fn close(at: At<'_>, a: &Value) -> Option<Value> {
    let (run, n, used) = (text(a, "run"), a["n"].as_u64().unwrap_or(0), tokens(at, a));
    let clock = karo_os::iso::parse(at.now).unwrap_or(0.0);
    let capped = soft_cap::reached(at.env, clock).is_some() && !soft_cap::keyed(at.common, at.env);
    let hand = format!(
        "make process-review-answered RUN='{run}' N={n} LOG='{}' TOKENS={used} CAPPED={}",
        text(a, "agent_log"),
        u8::from(capped)
    );
    let refused = super::launch::release(at.common, at.env, &hand).err();
    wrote(
        at,
        json!({"move": CLOSED, "run": run, "n": n, "tokens": used, "refused": refused}),
    )
}

// The sweep at `at`: the agent at work ended past its bound, or its answers taken; the one that the last row asks for started; or a new run begun
// where one is due. The move lines written.
#[must_use]
pub fn sweep(at: At<'_>, proc: &Path) -> Vec<Value> {
    // a test harness is no runner, unless it names the shell
    if crate::gate::exe().is_none() && (at.env)(SHELL).is_none() {
        return Vec::new();
    }
    let lines = log::read(at.common);
    if let Some(a) = unclosed(&lines, (ASKED, CLOSED)) {
        if !super::lives(proc, a) {
            return close(at, a).into_iter().collect();
        }
        let share = a["share"].as_u64().unwrap_or(u64::MAX);
        let past = if tokens(at, a) >= share {
            (0.0, "it used the tokens it may")
        } else {
            (REVIEW_S, "it read for the daily review past its bound")
        };
        return bounded(at, proc, &lines, a, past).into_iter().collect();
    }
    let rows = log::lines_of(&lane_dir(at.common).join("process-review.jsonl"));
    let clock = karo_os::iso::parse(at.now).unwrap_or(0.0);
    if let Some(run) = ended(&lines, rows.last(), clock) {
        tell(at, &lines, &run);
    }
    let tree = karo_text::layout::Layout::from_common(at.common).coordinator();
    let set =
        std::fs::read_to_string(karo_text::settings_dir::at(&tree, SETTINGS)).unwrap_or_default();
    let set: Value = serde_json::from_str(&set).unwrap_or_default();
    if set["on"] != true {
        return Vec::new();
    }
    if due(&set, &lines, clock) {
        let ended: BTreeSet<&str> = rows
            .iter()
            .filter(|r| r["closed"] == true)
            .filter_map(|r| r["run"].as_str())
            .collect();
        // a run is stamped as it begins, a moment after its start
        let last = lines.iter().rfind(|l| is(l, BEGUN)).map(|l| text(l, "utc"));
        let late = last
            .filter(|t| !ended.iter().any(|e| *e >= t.as_str()))
            .map(|t| late(&t).keep(at.common));
        let unfiled = late.and_then(Result::err).map(crate::failed::said);
        let refused = super::launch::release(at.common, at.env, RUN).err();
        return wrote(
            at,
            json!({"move": BEGUN, "refused": refused, "unfiled": unfiled}),
        )
        .into_iter()
        .collect();
    }
    asked(at, &lines, rows.last()).into_iter().collect()
}

// The agent that the row `last` asks for, started; none where it asks for none, was given one already, or none can be started now: it is tried at
// each sweep until the next run is due.
fn asked(at: At<'_>, lines: &[Value], last: Option<&Value>) -> Option<Value> {
    let row = last.filter(|r| r["ask"].is_object())?;
    let given = |l: &Value| is(l, ASKED) && l["run"] == row["run"] && l["n"] == row["n"];
    if lines.iter().any(given) {
        return None;
    }
    let program = program(at)?;
    // its transcript is found by the name it is given here
    let session = std::fs::read_to_string("/proc/sys/kernel/random/uuid").ok()?;
    let ask = &row["ask"];
    let mv = json!({"move": ASKED, "run": row["run"], "n": row["n"], "share": ask["share"], "session": session.trim()});
    let flags = ["--session-id", session.trim()];
    start(
        at,
        (&program, ask["agent"].as_str()?),
        (ask["say"].as_str()?, &flags),
        mv,
    )
    .ok()
}

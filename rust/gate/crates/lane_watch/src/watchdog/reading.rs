// A queue of page sessions that is stuck or gone. Such a queue runs apart from every session (`make page-session`), so nothing tells the
// coordinator when its runner dies or stops moving: on 2026-11-24 the machine went down under one, whose log then read as a quiet queue
// for as long as anyone looked. The GM's status line says the first (`usage_cap.py`, DEAD); the watchdog reads the same signs and wakes
// the session.
//
// A queue is its run log, `run-<hex>.log` in the folder of page sessions, until the log says `ALL DONE`. A queue that was
// stopped has still to file its tree before that. It is a finding where
//
// - GONE: no process is its runner, the log a minute old or more; or
// - QUIET: its runner lives, and the log, its session's transcript and those of that session's agents have not been written for
//   [`QUIET_S`], with no command of the session's running, which explains it, and past the wait that the log itself says it is in. A
//   command that hangs is [`super::still`]'s to say.
//
// Each fault is said once, with the command that starts the queue again. A queue whose session a newer run took on is passed over, and so
// is one silent for more than [`RECENT_S`].
//
// The factory's watchdog reads the queues of the other project worked too, since its session may be the only one there is.
//
// PROCESS: AGENT_STALL_REPORTED.page_queue_woken

use std::path::{Path, PathBuf};

use karo_lane::{reading_run, session_shells};
use karo_text::builder_pool::pages_role;
use serde_json::{json, Value};

use super::find::{last_write, transcript};
use super::stall::said;
use super::Finding;

// CONVENTION, a knob (`LANE_WATCHDOG_PAGES_S`): how long a queue with a live runner may write nothing. The runner itself ends a session
// silent for 15 minutes and resumes it, so at twice that the runner's own watch has failed: of 205 page sessions (2027-01-02) none was
// silent for longer than 943 s.
// PROCESS: AGENT_STALL_REPORTED.page_queue_woken
pub const QUIET_S: f64 = 1800.0;
pub const QUIET_KNOB: &str = "LANE_WATCHDOG_PAGES_S";
// GUESS: a launch makes the log just before it starts the runner.
// PROCESS: AGENT_STALL_REPORTED.page_queue_woken
const GONE_S: f64 = 60.0;
// The two days past which a silent agent is passed over too ([`super::silent`]).
// PROCESS: AGENT_STALL_REPORTED.page_queue_woken
pub const RECENT_S: f64 = 172_800.0;
// The finding's kind in the watchdog's log.
pub const KIND: &str = "page-queue";

// What a run log says of where its queue stands.
#[derive(Debug, PartialEq, Eq)]
enum At {
    // No session started yet.
    Start,
    // In this session.
    Session(String),
    // Between two: this session ended and left a continuation, which has not started.
    Continuation(String),
    // This session ended, and no continuation is due.
    Ended(String),
    // Told to stop: its tree is filed and nothing else starts.
    Stopped,
}

// Where the queue of the run log `text` stands; none for one that is over.
fn stands(text: &str) -> Option<At> {
    let mut at = At::Start;
    for line in text.lines() {
        if line.starts_with("ALL DONE") {
            return None;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        at = match words[..] {
            ["started", sid, ..] => At::Session(sid.to_owned()),
            ["ended", sid, ..] => At::Ended(sid.to_owned()),
            ["STOPPED", ..] => At::Stopped,
            ["continued", sid, ..] => At::Continuation(sid.to_owned()),
            _ => at,
        };
    }
    Some(at)
}

struct Queue {
    log: PathBuf,
    text: String,
    at: At,
    wrote: f64,
}

// The run logs in `dir` written within [`RECENT_S`] of `now`, each with its text and its last write.
fn logs(dir: &Path, now: f64) -> Vec<(PathBuf, String, f64)> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut out: Vec<_> = entries
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            name.starts_with("run-") && name.ends_with(".log")
        })
        .filter_map(|p| {
            let wrote = last_write(Some(&p)).filter(|t| now - t <= RECENT_S)?;
            let text = String::from_utf8_lossy(&std::fs::read(&p).ok()?).into_owned();
            Some((p, text, wrote))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

// The brief that the folder's `index.txt` gives the session `sid`, its last.
fn brief(dir: &Path, sid: &str) -> String {
    let index = std::fs::read_to_string(dir.join("index.txt")).unwrap_or_default();
    let of = |l: &str| Some(l.strip_prefix(sid)?.strip_prefix(' ')?.trim().to_owned());
    index
        .lines()
        .rev()
        .find_map(of)
        .unwrap_or_else(|| "<its brief>".to_owned())
}

// The words that start the queue standing at `at` again, or finish one that was stopped, in the project whose coordinator's tree is `tree`.
fn again(dir: &Path, tree: &Path, at: &At) -> String {
    let verb = karo_project::text("make {checks.reading-run}");
    let start = format!("cd {} && {verb}", tree.display());
    match at {
        At::Start => format!("start it again: `{start} BRIEF=\"<its briefs>\" TASKS=\"<its task>\"`"),
        At::Session(sid) => format!(
            "start it again: `{start} BRIEF=\"resume:{sid}:{}\"`, with the briefs it had not reached after it",
            brief(dir, sid)
        ),
        At::Continuation(sid) => format!(
            "start it again: `{start} BRIEF=\"{}\" TASKS=\"<its task>\"`, with the briefs it had not reached after it",
            dir.join(sid).join("continue.md").display()
        ),
        At::Stopped => format!(
            "file its tree, all that a stopped queue has left: `cd {} && make file-pages`",
            tree.display()
        ),
        At::Ended(_) => format!(
            "start it again: `{start} BRIEF=\"<the briefs it had not reached>\" TASKS=\"<its task>\"`, or with none left `cd {} && make file-pages`",
            tree.display()
        ),
    }
}

// When the queue `q` last wrote: its log, or its session's transcript or one of that session's agents'. A wait its log says it is in counts as
// written through.
fn moved(q: &Queue, home: Option<&str>) -> f64 {
    let waits = q.text.lines().last().and_then(reading_run::retry_wait);
    let log = q.wrote + waits.unwrap_or(0.0) * 60.0;
    let At::Session(sid) = &q.at else { return log };
    let Some(own) = transcript(home, Some(sid)) else {
        return log;
    };
    let agents = super::silent::transcripts(&own.with_extension("").join("subagents"));
    let files = agents.into_iter().map(|(_, _, f)| f).chain([own]);
    files
        .filter_map(|f| last_write(Some(&f)))
        .fold(log, f64::max)
}

// Each queue of `common`'s project stuck or gone at `now` that `log`, the watchdog's log, has not said, the processes read under `proc` and
// the transcripts under `home`.
// PROCESS: AGENT_STALL_REPORTED.page_queue_woken
#[must_use]
pub fn found(
    common: &Path,
    proc: &Path,
    home: Option<&str>,
    (now, bound): (f64, f64),
    log: &[Value],
) -> Vec<Finding> {
    let dir = common.join(karo_project::text("{folders.reading-runs}"));
    let logs = logs(&dir, now);
    let open: Vec<Queue> = logs
        .iter()
        .filter_map(|(log, text, wrote)| {
            Some(Queue {
                at: stands(text)?,
                log: log.clone(),
                text: text.clone(),
                wrote: *wrote,
            })
        })
        .filter(|q| now - q.wrote >= GONE_S)
        .collect();
    if open.is_empty() {
        return Vec::new();
    }
    let procs: Vec<Vec<String>> = session_shells::commands(proc).map(|(_, a)| a).collect();
    // a table that cannot be read calls no queue gone
    if procs.is_empty() {
        return Vec::new();
    }
    let tree = crate::git::pool_tree(common);
    let judge = |q: &Queue| {
        let name = q.log.file_name()?.to_string_lossy().into_owned();
        let works = procs.iter().find_map(|a| reading_run::works_in(a, &q.log));
        let start = again(&dir, &tree, &q.at);
        let (key, since, what) = if let Some(work) = works {
            let since = moved(q, home);
            let busy =
                matches!(&q.at, At::Session(sid) if !session_shells::shells(proc, sid).is_empty());
            if now - since < bound || busy {
                return None;
            }
            let verb = karo_project::text("make {checks.reading-run}");
            // the stop takes the tree by its name alone
            let work = pages_role(Path::new(work)).unwrap_or_default();
            (
                format!("{name}@{}", super::stamp(since)),
                since,
                format!(
                    "is STUCK: its runner lives, and neither it nor its session has written for {:.0} minutes, with no command running. End it with `cd {} && {verb} STOP={work} REASON=\"stuck\"`. Then {start}",
                    ((now - since) / 60.0).floor(),
                    tree.display()
                ),
            )
        } else {
            let taken_on = matches!(&q.at, At::Session(sid) if logs.iter().any(|(l, text, wrote)| {
                *l != q.log && *wrote >= q.wrote && text.contains(&format!("started {sid}"))
            }));
            if taken_on {
                return None;
            }
            (
                format!("{name}@gone"),
                q.wrote,
                format!(
                    "is GONE: its runner ended before ALL DONE, its log last written {:.0} minutes ago. To go on, {start}",
                    ((now - q.wrote) / 60.0).floor()
                ),
            )
        };
        (!said(log, KIND, &key)).then(|| Finding {
            kind: KIND,
            line: format!(
                "watchdog: the queue of page sessions {} {what}",
                q.log.display()
            ),
            evidence: json!({"key": key, "since": super::stamp(since), "queue": name}),
        })
    };
    open.iter().filter_map(judge).collect()
}

// The projects whose queues the watchdog of `common` reads: its own, and where it is the factory's the other one worked too.
#[must_use]
pub fn read_by(common: &Path, pair: Option<&karo_lane::pair::Pair>) -> Vec<PathBuf> {
    let other = pair
        .filter(|p| !p.is_other(common))
        .map(|p| p.other.clone());
    std::iter::once(common.to_path_buf()).chain(other).collect()
}

#[cfg(test)]
mod tests;

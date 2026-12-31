// A WAIT ON A FILING IS AS QUIET AS THE FILING: the session starts a quiet job by hand and sends, most often in the same message, a second
// command that waits in the background till the job's log says it has ended, and prints it. The job wakes nobody and this does. Of the 89
// ends of its background commands that opened a turn from 2026-12-28T05:00Z to 12-29T18:40Z, 4 were waits on a job of filings.
//
// The very command that starts the job may hold the wait. Sent in the foreground it then outruns the cap of such a call and wakes the session
// all the same, as 3 more of the 89 did, so it is run quiet too, as any filing sent there is. Any other foreground wait stays: from
// 2026-12-28T18:00Z to 12-29T20:00Z not one of them opened a turn, and each gave its answer in its own.
//
// A wait on any other job keeps its wake: the log of a measurement is what the session waits for, and three such ends each led to an answer
// the GM had asked for. What the job does is read in the script it was started with, found in the transcript: a job started in the
// same message has no record yet when the wait is judged.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`

use std::io::{Read, Seek};
use std::path::Path;

use serde_json::Value;

use super::{filing, makes, plain, Known, BEFORE, DEEP};
use karo_base::state::field;
use karo_base::transcript::backward;
use karo_text::names::LANE_DIR;
use karo_text::shape::{blank_quotes, strip_heredocs};

// How far back in the transcript the job's start is looked for, in bytes: a wait follows it by seconds, and a day's turns take some 50 MB.
// PROCESS: GUESS
const BACK: u64 = 8 << 20;

// The words a command may open with that only reads and waits. Any other, or a program handed to one, leaves the wait its wake.
const READS: [&str; 22] = [
    "#", "[", ":", "break", "cat", "cd", "cut", "date", "done", "export", "fi", "for", "grep",
    "head", "ls", "read", "sed", "sleep", "tail", "test", "true", "wc",
];

// The commands of the shell text `cmd`, each its words from its own first one; none where a part of it cannot be read.
fn commands(cmd: &str) -> Option<Vec<Vec<String>>> {
    // what a double-quoted string runs is blanked with it, so such a command is not read
    let shell = strip_heredocs(cmd);
    if shell.contains("\"$(") || shell.contains('`') {
        return None;
    }
    let bare = blank_quotes(&shell).replace("2>&1", "");
    let all = bare.split([';', '&', '|', '(', ')', '\n']).map(|command| {
        let mut words = command
            .split_whitespace()
            .skip_while(|w| {
                BEFORE.contains(w) || matches!(*w, "until" | "while") || w.contains('=')
            })
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if words.first().is_some_and(|w| w == "timeout") {
            words.drain(..words.len().min(2));
        }
        words
    });
    Some(all.collect())
}

// The makes that, beside a filing in the job's script, ask nothing either: the job is quiet by the session's own word, and its script goes on.
const ANSWERS: [&str; 2] = ["hand-fix", "process-refs"];

// Whether `commands` only read and wait, and start quiet jobs.
fn only_reads(commands: &[Vec<String>]) -> bool {
    commands.iter().all(|words| {
        let starts = |w: &str| w == "make" && words.iter().any(|w| w == "quiet-job");
        // what follows a `$( )` inside a test opens with its next option or its end
        let reads = |w: &String| w.starts_with(['-', ']']) || READS.contains(&w.as_str());
        words.first().is_none_or(|w| reads(w) || starts(w))
    })
}

// Whether `commands` wait for something: a pause, or a log followed as it grows.
fn pauses(commands: &[Vec<String>]) -> bool {
    let has = |words: &[String], w: &str| words.iter().any(|x| x == w);
    commands
        .iter()
        .any(|words| match words.first().map(String::as_str) {
            Some("sleep") => true,
            Some("read") => has(words, "-t"),
            Some("tail") => has(words, "-f"),
            _ => false,
        })
}

// The names of the jobs whose logs `cmd` reads, each its script's: a log is `<when>-<script>.log`, its time mostly a `*`.
fn jobs(cmd: &str) -> Vec<&str> {
    let words = cmd.split(|c: char| c.is_whitespace() || "\"'();|&".contains(c));
    let logs = words.filter_map(|w| w.split_once(LANE_DIR)?.1.strip_prefix("/jobs/"));
    logs.map(|l| {
        let name = l.strip_suffix(".log").unwrap_or(l);
        name.split_once('-').map_or(name, |(_, script)| script)
    })
    .collect()
}

// A command that starts a job: the script's text with what the command gives it, none where that cannot be read.
struct Started(Option<(String, Known)>);

// What the command `cmd` starts as the quiet job `job`: none where it starts no such job, else the script's text with what `cmd` gives it,
// where that can be read from `cwd`.
fn started(cmd: &str, job: &str, cwd: &Path) -> Option<Started> {
    let known = Known::default().and(cmd);
    let words = cmd.split_whitespace();
    let mut scripts = words
        .filter_map(|w| w.strip_prefix("SCRIPT="))
        .map(|w| plain(w, &known.vars));
    let script = scripts.find(|s| Path::new(s).file_stem().is_some_and(|n| n == job))?;
    Some(Started(known.text(&script, cwd).map(|body| (body, known))))
}

// [`started`] of the last command in `from`, a transcript, that started the job.
fn before(from: impl Read + Seek, job: &str, cwd: &Path) -> Option<(String, Known)> {
    let mut found = None;
    let _ = backward::lines_of(from, 1 << 20, BACK, &mut |raw| {
        let named = std::str::from_utf8(raw).is_ok_and(|l| l.contains("quiet-job"));
        let rec: Value = named
            .then(|| serde_json::from_slice(raw).ok())
            .flatten()
            .unwrap_or_default();
        let blocks = rec.pointer("/message/content").and_then(Value::as_array);
        let mut blocks = blocks.into_iter().flatten();
        found = blocks.find_map(|b| started(field(&b["input"], "command"), job, cwd));
        found.is_some()
    });
    found.and_then(|s| s.0)
}

// Whether the command `cmd`, run in `cwd` by the session whose transcript is at `path`, only waits for filings: sent in the background
// (`back`), for any; in the foreground, for those it starts.
pub(super) fn is(cmd: &str, cwd: &Path, path: &str, back: bool) -> bool {
    let jobs = jobs(cmd);
    let files = |job: &&str| {
        let earlier = || {
            let from = std::fs::File::open(path).ok()?;
            before(from, job, cwd)
        };
        let body = started(cmd, job, cwd).map_or_else(|| back.then(earlier).flatten(), |s| s.0);
        // a dispatch that `make hand-fix` prints is the session's to send
        let body = body.filter(|(body, _)| !body.contains("DO=bundle"));
        let made = body.and_then(|(body, known)| makes(&body, cwd, &known, DEEP));
        made.is_some_and(|mut m| {
            m.retain(|m| !ANSWERS.contains(&m.as_str()));
            filing(&m)
        })
    };
    !jobs.is_empty()
        && commands(cmd).is_some_and(|c| only_reads(&c) && (back || pauses(&c)))
        && jobs.iter().all(files)
}

#[cfg(test)]
mod tests;

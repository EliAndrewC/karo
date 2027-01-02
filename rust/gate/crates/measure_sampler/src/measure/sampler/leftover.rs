// Commands nobody waits for, ended: a search of the whole disk, and what an agent's Bash call left running when it ended. On 2027-01-01 seven
// searches `find / -name ...` of replayed plan reviewers, up to 22 minutes old and 700 MB large, were running as a compiler was ended at the
// memory cap. The guard that refuses such a search is a hook, and a replay runs without hooks (S3481). So what runs is read here, whoever
// started it.
//
// A search is ended past [`SEARCH_S`], unless the shell command it stands in carries the guard's escape.
//
// A call's command has the call's shell as its session's leader. It is left behind where its parent is process 1 and either
// - it is that shell itself: the Claude Code that started it has ended; or
// - that shell has ended, and it still writes to the call, by a pipe or the call's output file, which no one reads now.
// It is ended past [`LEFT_S`], with what it started in the same session. What was detached on purpose is left alone: a session of its own
// (`setsid`) has a leader that is no call's shell, and a program that serves others (sccache) or writes a log does not write to the call.
//
// Each is sent TERM, and KILL at the next sample if still there.

use std::collections::BTreeMap;
use std::path::Path;

use karo_os::signal::{send, Target, SIGKILL, SIGTERM};
use karo_tree_walk::disk;
use serde_json::{json, Value};

use super::busy::{cwd, uptime, TICKS};
use super::{read, utc, Env};

// The seconds a search of the whole disk may run. A GUESS: the seven ran 2 to 22 minutes, and the guard's escape serves one that is meant.
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_disk
const SEARCH_S: f64 = 60.0;
// The seconds a command left behind may be old. A GUESS: the longest a call may wait for its command.
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.ended_call
const LEFT_S: f64 = 600.0;
// The file each shell of a Bash call reads first, in its command line.
pub(super) const CALL: &str = "/.claude/shell-snapshots/";
// The most letters of a command the log names.
// PROCESS: NONE (the width of a log line, no process decision)
const SHOWN: usize = 160;

pub(super) struct Process {
    pub parent: u32,
    pub session: u32,
    pub start: u64,
    age: f64,
    pub words: Vec<String>,
}

pub(super) type Processes = BTreeMap<u32, Process>;

// Those sent TERM, each by its pid and start, kept while they live.
#[derive(Default)]
pub struct Leftover {
    asked: Vec<(u32, u64)>,
}

impl Leftover {
    // The commands of this moment that nobody waits for, counted on `row` and ended; a line of `sampler.log` for each.
    pub fn after(&mut self, env: &Env, row: &mut Value, at: u64) -> Vec<String> {
        let all = processes(&env.proc);
        self.asked
            .retain(|(pid, start)| all.get(pid).is_some_and(|p| p.start == *start));
        for (pid, _) in &self.asked {
            send(Target::Process(*pid), SIGKILL);
        }
        let (mut searches, mut left, mut lines) = (0, 0, Vec::new());
        for (&pid, p) in &all {
            let (what, ended) = if searches_disk(&env.proc, &all, pid, p) {
                searches += 1;
                ("a search of the whole disk", vec![pid])
            } else if left_behind(&env.proc, &all, pid, p) {
                left += 1;
                ("what an ended call left running", family(&all, pid))
            } else {
                continue;
            };
            if self.asked.contains(&(pid, p.start)) {
                continue;
            }
            for one in ended {
                send(Target::Process(one), SIGTERM);
                self.asked.push((one, all[&one].start));
            }
            lines.push(format!(
                "{} {what} ended, {:.0} s old, in {}: {}",
                utc(at),
                p.age,
                cwd(&env.proc.join(pid.to_string()))
                    .unwrap_or_default()
                    .display(),
                shown(p)
            ));
        }
        row["disk_searches"] = json!(searches);
        row["left_commands"] = json!(left);
        lines
    }
}

// Whether process `pid` is a search of the whole disk past its time, its command without the guard's escape.
fn searches_disk(proc: &Path, all: &Processes, pid: u32, p: &Process) -> bool {
    let Some((program, rest)) = p.words.split_first() else {
        return false;
    };
    let name = program.rsplit('/').next().unwrap_or_default();
    let at_root = || cwd(&proc.join(pid.to_string())).is_some_and(|c| c == Path::new("/"));
    p.age >= SEARCH_S
        // where it stands is asked only of a program that is one of them, a prompt's words being a program's too
        && (disk::walks(name, rest, false) || disk::walks(name, rest, true) && at_root())
        && !allowed(all, p)
}

// Whether the call `p` runs in was given the guard's escape: read in the nearest call's shell alone, since an agent's prompt may name
// it too, and an outer call's escape is not for what an agent it started types.
// ESCAPE RECORDED ELSEWHERE: SHELL_CHECK_OK
fn allowed(all: &Processes, p: &Process) -> bool {
    std::iter::successors(all.get(&p.parent), |up| all.get(&up.parent))
        .take(50)
        .find(|up| is_call(up))
        .is_some_and(|call| call.words.iter().any(|w| w.contains("SHELL_CHECK_OK:")))
}

fn is_call(p: &Process) -> bool {
    p.words.iter().any(|w| w.contains(CALL))
}

// Whether process `pid` runs on past its time though its call has ended.
fn left_behind(proc: &Path, all: &Processes, pid: u32, p: &Process) -> bool {
    if p.parent != 1 || p.age < LEFT_S {
        return false;
    }
    if p.session == pid {
        return is_call(p);
    }
    let dir = proc.join(pid.to_string());
    let environ = std::fs::read(dir.join("environ")).unwrap_or_default();
    !all.contains_key(&p.session)
        && environ
            .split(|b| *b == 0)
            .any(|w| w.starts_with(b"CLAUDE_PID="))
        && std::fs::read_link(dir.join("fd/1")).is_ok_and(|out| {
            let out = out.to_string_lossy();
            out.starts_with("pipe:")
                || out.starts_with("socket:")
                || out.contains("/tasks/") && out.contains(".output")
        })
}

// Process `pid` and those it started, and they, in its own session.
fn family(all: &Processes, pid: u32) -> Vec<u32> {
    let mut out = vec![pid];
    let mut next = 0;
    while let Some(&of) = out.get(next) {
        let own = all
            .iter()
            .filter(|(_, p)| p.parent == of && p.session == all[&pid].session);
        out.extend(own.map(|(pid, _)| *pid));
        next += 1;
    }
    out
}

// The command of `p` for the log: of a call's shell what it was asked to run, past what Claude Code puts before it.
pub(super) fn shown(p: &Process) -> String {
    let text = p.words.join(" ");
    let asked = text
        .split_once("&& eval '")
        .map_or(text.as_str(), |(_, t)| t);
    asked.replace('\n', " ").chars().take(SHOWN).collect()
}

pub(super) fn processes(proc: &Path) -> Processes {
    let up = uptime(proc);
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let pid = e.file_name().to_str()?.parse().ok()?;
            Some((pid, of(&e.path(), up)?))
        })
        .collect()
}

// The process in `dir`, the machine `up` seconds; the fields of its `stat` are counted past its name.
#[expect(
    clippy::cast_precision_loss,
    reason = "ticks since the machine started, far under 2^52"
)]
fn of(dir: &Path, up: f64) -> Option<Process> {
    let stat = read(&dir.join("stat"));
    let fields: Vec<&str> = stat.rsplit_once(')')?.1.split_whitespace().collect();
    let start: u64 = fields.get(19)?.parse().ok()?;
    let raw = std::fs::read(dir.join("cmdline")).ok()?;
    Some(Process {
        parent: fields[1].parse().ok()?,
        session: fields[3].parse().ok()?,
        start,
        age: up - start as f64 / TICKS,
        words: String::from_utf8_lossy(&raw)
            .trim_end_matches('\0')
            .split('\0')
            .map(str::to_owned)
            .collect(),
    })
}

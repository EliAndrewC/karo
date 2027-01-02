// PROCESS: STALLED_SESSION_MARKED.unwatched_told
// Processes that nobody watches. On 2026-12-23, 42 `tail -f /dev/null` with no live process above them took 3.3 cores for up to an hour, and the
// Host found them. So promotion's runner looks once a minute, beside its step (`super::run::with_beside`): it runs where validation is held too.
//
// A group is a process whose parent is process 1, or is outside the container, with all under it. It is watched where a Claude Code is among
// them, or where its first process stands alone by design ([`BY_DESIGN`]). The others are summed by kind ([`kind`]), since 42 small ones are one
// fault. A kind past [`CORES`] or [`MEM_MB`] at every look for [`BOUND_S`] is said once, to the coordinating session, with its oldest
// command, that one's age and who started it. One whose starters all live is said at [`STARTER_S`], since a builder may run a script apart.
//
// Ended are the groups of such a kind that hold no work ([`NO_WORK`]) and whose session is gone: TERM, and KILL at the next look. Nothing
// else is: what a script does for somebody is not told from outside, so the line gives the `kill`. The sampler's `leftover.rs` ends what writes to an ended call.
// What is ended is said once too, as a wake: a form that comes back again and again has a cause to mend.
//
// The processor time is a group's own and that of the children it has waited for, so that a loop of short commands counts.

use std::collections::BTreeMap;
use std::path::Path;

use karo_lane::pair::Pair;
use karo_lane_facts::session_proc::runs_claude;
use karo_text::names::lane_dir;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::builder::{signal, Target, SIGKILL, SIGTERM};
use crate::log;

// The seconds between two looks: each reads four small files a process.
// PROCESS: GUESS
pub const CHECK_S: f64 = 60.0;
// GUESS: the cores a kind may take. The case took 3.3; of the kinds seen on 2027-01-02 that were left to run, most took under 0.2.
// PROCESS: STALLED_SESSION_MARKED.unwatched_told
const CORES: f64 = 0.5;
// GUESS: the megabytes of its own memory a kind may hold, about a compile's.
// PROCESS: STALLED_SESSION_MARKED.unwatched_told
const MEM_MB: f64 = 1024.0;
// GUESS: how long a kind may be past either.
// PROCESS: STALLED_SESSION_MARKED.unwatched_told
const BOUND_S: f64 = 600.0;
// GUESS: the same where every session that started it lives; the case stood for up to an hour.
// PROCESS: STALLED_SESSION_MARKED.unwatched_told
const STARTER_S: f64 = 1800.0;
// GUESS: a kind under both for this long is a new fault when it comes back.
// PROCESS: STALLED_SESSION_MARKED.unwatched_told
const AGAIN_S: f64 = 3600.0;

// The seconds a check or a hand-in may run on without its call: nothing else ends one that spins. The longest of 15,827 took 67 minutes
// (the stall watchdog's `BUILDER_RUN`, the same bound).
// PROCESS: STALLED_SESSION_MARKED.unwatched_told
const RUN_S: f64 = 7200.0;
// Such a run's first process.
const RUN: &[&str] = &["/last-run.sh"];

// What a look leaves for the next, in the lane's directory: a runner started anew goes on from it.
pub const STATE: &str = "unwatched.json";
// The mark of its lines in the lane's log.
pub const WHY: &str = "unwatched";

// What stands alone by design, by consecutive words of its first process, each the end of one: a file by its name, whatever its folder.
// PROCESS: STALLED_SESSION_MARKED.unwatched_told
const BY_DESIGN: [&[&str]; 23] = [
    // the lane's runners, their supervisor, the watchdog's stand-in and a job of `make quiet-job`
    &["lane", "--supervise"],
    &["lane", "--work"],
    &["lane", "watchdog"],
    &["lane", "--quiet-job"],
    // the page queues, and the page that shows the run list
    &["page-session", "--work"],
    &["karo-queue-page/snapshot.py"],
    // the samplers and sweeps
    &["measure", "sampler", "run"],
    &["--stall-watchdog"],
    &["--scratch-sweep"],
    &["gc", "--quiet"],
    // what a runner or the watchdog starts apart
    &["make", "-s", "process-looks"],
    &["make", "-s", "process-review"],
    &["make", "-s", "pace"],
    &["backup-push"],
    &["--refresh-work"],
    &["render-sync-runner"],
    // the builds of the shared tools, and the compiler cache
    &["/tool-source.sh"],
    &["/tool-refresh.sh"],
    &["/tool-counts.sh"],
    &["/sccache"],
    // the container's own: its first `sleep`, the sound and the terminals
    &["sleep", "infinity"],
    &["pulseaudio"],
    &["tmux"],
];

// The programs that hold no work: a group of these alone writes nothing that is read once its session is gone.
// PROCESS: STALLED_SESSION_MARKED.unwatched_told
const NO_WORK: [&str; 3] = ["sleep", "tail", "yes"];

// The programs whose kind is told by the script or command they run.
const RUNS: [&str; 9] = [
    "sh", "bash", "dash", "zsh", "python3", "node", "make", "setsid", "nice",
];

// Linux's clock ticks a second, and the pages in a megabyte.
// PROCESS: NONE (units, no process decision)
const TICKS: f64 = 100.0;
// PROCESS: NONE (units, no process decision)
const PAGES_MB: f64 = 256.0;
// The most letters of a command a line shows, the most of a kind's, and the most processes named to end.
// PROCESS: NONE (the width of a line, no process decision)
const SHOWN: (usize, usize, usize) = (160, 48, 12);

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    // when the look was made
    at: f64,
    // each group's processor seconds then, by its key
    used: BTreeMap<String, f64>,
    // since when each kind is past a bar
    over: BTreeMap<String, f64>,
    // when each kind that was said was last past a bar
    told: BTreeMap<String, f64>,
    // the processes sent TERM at that look, by their keys
    asked: Vec<String>,
}

struct Process {
    parent: u32,
    start: f64,
    // its processor seconds, with its waited children's
    used: f64,
    mb: f64,
    words: Vec<String>,
}

type Processes = BTreeMap<u32, Process>;

struct Group {
    top: u32,
    all: Vec<u32>,
    cores: f64,
    mb: f64,
    // the session that started it, where its environment names one, and whether that runs
    session: String,
    lives: bool,
}

// A look of the runner's at `now`. None is made by a test harness, which is no runner.
pub fn sweep(common: &Path, now: &str) {
    let looks = crate::gate::exe().is_some() && !left(common, karo_lane::pair::of(common).as_ref());
    look(looks, common, &super::proc(), now);
}

// Whether the look is the other runner's: of two projects worked both see the same processes, so the factory's looks while it lives.
fn left(common: &Path, pair: Option<&Pair>) -> bool {
    pair.is_some_and(|p| p.is_other(common) && crate::check_lock::holder(&p.factory).is_some())
}

// [`sweep`] on the processes of `proc`, where this runner looks; the lines it wrote.
fn look(looks: bool, common: &Path, proc: &Path, utc: &str) -> Vec<Value> {
    if !looks {
        return Vec::new();
    }
    let now = karo_os::iso::epoch(utc);
    let file = lane_dir(common).join(STATE);
    let was: State = std::fs::read(&file)
        .ok()
        .and_then(|t| serde_json::from_slice(&t).ok())
        .unwrap_or_default();
    let all = processes(proc);
    let asked = |pid: &u32| was.asked.contains(&key(*pid, &all[pid]));
    let deaf: Vec<Target> = all
        .keys()
        .filter(|p| asked(p))
        .map(|p| Target::Process(*p))
        .collect();
    signal(&deaf, SIGKILL);
    let mut state = State {
        at: now,
        ..State::default()
    };
    let mut kinds: BTreeMap<String, Vec<Group>> = BTreeMap::new();
    for g in groups(proc, &all, &was, now, &mut state.used) {
        kinds.entry(kind(&all[&g.top].words)).or_default().push(g);
    }
    state.told.clone_from(&was.told);
    let mut lines = Vec::new();
    for (kind, mut groups) in kinds {
        groups.sort_by(|a, b| all[&a.top].start.total_cmp(&all[&b.top].start));
        let sum = |of: &dyn Fn(&Group) -> f64| groups.iter().map(of).sum::<f64>();
        let (cores, mb) = (sum(&|g| g.cores), sum(&|g| g.mb));
        if cores < CORES && mb < MEM_MB {
            continue;
        }
        let since = was.over.get(&kind).copied().unwrap_or(now);
        state.over.insert(kind.clone(), since);
        let starters_live = groups.iter().all(|g| g.lives);
        if now - since < if starters_live { STARTER_S } else { BOUND_S } {
            continue;
        }
        let (ended, left): (Vec<&Group>, Vec<&Group>) = groups
            .iter()
            .partition(|g| !g.session.is_empty() && !g.lives && holds_no_work(&all, g));
        let end: Vec<u32> = ended.iter().flat_map(|g| g.all.iter().copied()).collect();
        let end: Vec<u32> = end.into_iter().filter(|p| !asked(p)).collect();
        let term: Vec<Target> = end.iter().map(|p| Target::Process(*p)).collect();
        signal(&term, SIGTERM);
        state.asked.extend(end.iter().map(|p| key(*p, &all[p])));
        // what was ended and what runs on are each news once: the one said does not stand for the other
        let mut news =
            |of: &str, is: bool| is && state.told.insert(format!("{of} {kind}"), now).is_none();
        let wakes = news("ended", !end.is_empty()) | news("left", !left.is_empty());
        if !wakes && end.is_empty() {
            continue;
        }
        let minutes = (now - since) / 60.0;
        let took = format!("{cores:.1} cores and {mb:.0} MB for {minutes:.0} minutes");
        let line = format!(
            "lane: nobody watches {} `{kind}`: {took}. {}. {}",
            groups.len(),
            oldest(&all, &groups[0], now),
            done(&ended, &left)
        );
        let mut owed = json!({"why": WHY, "line": line, "kind": kind, "ended": ended.len(), "left": left.len()});
        // what was said already asks nothing of the session
        if !wakes {
            owed[karo_lane::lane_wake::INFO] = json!(true);
        }
        lines.extend(log::written(common, utc, "owed", &owed));
    }
    state.told.retain(|_, at| now - *at < AGAIN_S);
    let _ = std::fs::write(&file, json!(state).to_string());
    lines
}

// The oldest of a kind, `g`, in words: its command, its age and who started it.
fn oldest(all: &Processes, g: &Group, now: f64) -> String {
    let by = match (g.session.as_str(), g.lives) {
        ("", _) => "by no session known".to_owned(),
        (id, true) => format!("by session {id}, which runs"),
        (id, false) => format!("by session {id}, which is gone"),
    };
    let command: String = all[&g.top].words.join(" ").replace('\n', " ");
    let command: String = command.chars().take(SHOWN.0).collect();
    let minutes = (now - all[&g.top].start) / 60.0;
    format!(
        "The oldest, pid {}, {minutes:.0} minutes old, was started {by}: {command}",
        g.top
    )
}

// What was done of it, and what is left to do.
fn done(ended: &[&Group], left: &[&Group]) -> String {
    let pids: Vec<String> = left
        .iter()
        .flat_map(|g| &g.all)
        .take(SHOWN.2)
        .map(u32::to_string)
        .collect();
    let more = left.iter().map(|g| g.all.len()).sum::<usize>() - pids.len();
    let more = if more == 0 {
        String::new()
    } else {
        format!(" (and {more} more of the kind)")
    };
    let ended = match ended.len() {
        0 => String::new(),
        n => format!("{n} held no work and had no session left: ended. Find what leaves them running, and file it. "),
    };
    if left.is_empty() {
        return ended.trim_end().to_owned();
    }
    format!(
        "{ended}Look whether anybody waits for it; if nobody does, end it: kill {}{more}",
        pids.join(" ")
    )
}

fn key(pid: u32, p: &Process) -> String {
    format!("{pid}:{:.2}", p.start)
}

// The groups of `all` that nobody watches, each with what it took since the look `was`; its processor time is put down in `used`.
fn groups(
    proc: &Path,
    all: &Processes,
    was: &State,
    now: f64,
    used: &mut BTreeMap<String, f64>,
) -> Vec<Group> {
    let mut by_top: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for pid in all.keys().filter(|p| **p != 1) {
        by_top.entry(top(all, *pid)).or_default().push(*pid);
    }
    let claude = |p: &u32| runs_claude(all[p].words.join("\0").as_bytes());
    let mut out = Vec::new();
    for (top, members) in by_top {
        let first = &all[&top];
        let runs_on = is(&first.words, RUN) && now - first.start < RUN_S;
        if runs_on || by_design(&first.words) || members.iter().any(claude) {
            continue;
        }
        let sum = |of: &dyn Fn(&Process) -> f64| members.iter().map(|p| of(&all[p])).sum::<f64>();
        let (spent, mb) = (sum(&|p| p.used), sum(&|p| p.mb));
        let key = key(top, &all[&top]);
        // one not seen before has its whole time in this span where it began in it; else what it took in it is not known
        let before = was.used.get(&key).copied();
        let before = before.or((all[&top].start >= was.at).then_some(0.0));
        let cores = before.map_or(0.0, |b| (spent - b).max(0.0) / (now - was.at).max(1.0));
        used.insert(key, spent);
        let (session, pid) = starter(&proc.join(top.to_string()));
        let lives = all.iter().any(|(p, c)| {
            (Some(*p) == pid || !session.is_empty() && c.words.contains(&session)) && claude(p)
        });
        out.push(Group {
            top,
            all: members,
            cores,
            mb,
            session,
            lives,
        });
    }
    out
}

// The first process above `pid`, or itself: its parent is process 1 or is not among `all`.
fn top(all: &Processes, pid: u32) -> u32 {
    let mut at = pid;
    while let Some(p) = all.get(&at).filter(|p| p.parent > 1) {
        if !all.contains_key(&p.parent) {
            break;
        }
        at = p.parent;
    }
    at
}

// The session in whose shell the process of `dir` was started, and the process id of its Claude Code, as its environment says.
fn starter(dir: &Path) -> (String, Option<u32>) {
    let env = std::fs::read(dir.join("environ")).unwrap_or_default();
    let env = String::from_utf8_lossy(&env);
    let of = |name: &str| {
        env.split('\0')
            .find_map(|kv| kv.strip_prefix(name)?.strip_prefix('='))
    };
    (
        of("CLAUDE_CODE_SESSION_ID").unwrap_or_default().to_owned(),
        of("CLAUDE_PID").and_then(|p| p.parse().ok()),
    )
}

fn by_design(words: &[String]) -> bool {
    BY_DESIGN.iter().any(|d| is(words, d))
}

// Whether `words` hold the consecutive `ends`, each the end of its word.
fn is(words: &[String], ends: &[&str]) -> bool {
    words
        .windows(ends.len())
        .any(|w| w.iter().zip(ends).all(|(word, end)| word.ends_with(end)))
}

fn holds_no_work(all: &Processes, g: &Group) -> bool {
    g.all.iter().all(|p| NO_WORK.contains(&name(&all[p].words)))
}

// The name of the program that `words` run.
fn name(words: &[String]) -> &str {
    let first = words.first().map(String::as_str).unwrap_or_default();
    first.rsplit('/').next().unwrap_or_default()
}

// The kind of a command: its program, and of a shell or the like the script or command it runs too, each number a `#`, so that
// copies which differ by a pid or a folder's number are one.
fn kind(words: &[String]) -> String {
    let program = name(words);
    let mut out = program.to_owned();
    if RUNS.contains(&program) {
        // the command of a call's shell is past what Claude Code puts before it
        let asked = |w: &str| w.split_once("&& eval '").map_or(w, |(_, t)| t).to_owned();
        let run = words.iter().skip(1).find(|w| !w.starts_with('-'));
        let run = run.map(|w| asked(w)).unwrap_or_default();
        // a script is known by its file, whatever its folder
        let file = run.rsplit('/').next().filter(|_| !run.contains(' '));
        let run = file.unwrap_or(&run);
        out = format!("{out} {run}");
    }
    let mut said = String::new();
    for c in out.replace(['\n', '`'], " ").chars().take(SHOWN.1) {
        let c = if c.is_ascii_digit() { '#' } else { c };
        if c != '#' || !said.ends_with('#') {
            said.push(c);
        }
    }
    said.trim_end().to_owned()
}

fn processes(proc: &Path) -> Processes {
    let boot = std::fs::read_to_string(proc.join("stat")).unwrap_or_default();
    let boot = boot.lines().find_map(|l| l.strip_prefix("btime "));
    let boot = boot.and_then(|b| b.trim().parse().ok()).unwrap_or(0.0);
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let pid = e.file_name().to_str()?.parse().ok()?;
            Some((pid, of(&e.path(), boot)?))
        })
        .collect()
}

// The process in `dir`, the machine started at `boot`; the fields of its `stat` are counted past its name, which is its command where
// it has no other.
fn of(dir: &Path, boot: f64) -> Option<Process> {
    let stat = String::from_utf8_lossy(&std::fs::read(dir.join("stat")).ok()?).into_owned();
    let (head, rest) = stat.rsplit_once(')')?;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let seconds = |n: usize| Some(fields.get(n)?.parse::<f64>().ok()? / TICKS);
    let line = std::fs::read(dir.join("cmdline")).unwrap_or_default();
    let line = String::from_utf8_lossy(&line).into_owned();
    let line = line.trim_end_matches('\0');
    let line = if line.is_empty() {
        head.split_once('(')?.1
    } else {
        line
    };
    let pages = std::fs::read_to_string(dir.join("statm")).unwrap_or_default();
    let pages: Vec<f64> = pages
        .split_whitespace()
        .filter_map(|f| f.parse().ok())
        .collect();
    Some(Process {
        parent: fields.get(1)?.parse().ok()?,
        start: boot + seconds(19)?,
        used: seconds(11)? + seconds(12)? + seconds(13)? + seconds(14)?,
        // what it shares with others is not counted to each
        mb: pages.get(1).zip(pages.get(2)).map_or(0.0, |(r, s)| r - s) / PAGES_MB,
        words: line.split('\0').map(str::to_owned).collect(),
    })
}

#[cfg(test)]
mod tests;

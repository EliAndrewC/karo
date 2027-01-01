// Busy loops, load made on purpose by whatever script: found by the processor time a shell uses itself, and ended past a bound. `make
// under-load` bounds its own run alone, and a builder that wrote its own loop script held 14 to 36 loops for hours beside builders whose
// compiles waited for a processor (S3402, 2026-12-31).
//
// A shell's work is done by the programs it starts, so one that has itself used [`BUSY_S`] of processor time, at [`SHARE`] of a core or more
// over its life, is a busy loop however it is written (`yes` and `stress` are the same by name). Found so, not by its words, a loop in a
// subshell or a script file is seen too; and the shell is known by the program it runs (`/proc/<pid>/exe`), since a script run directly, by its
// `#!` line, bears its own file's name. A loop in another language is not seen: its process looks like honest work.
//
// While a tree other than a loop's own compiles, [`BESIDE`] of the loops on the machine may run, the oldest. The rest are sent TERM, and KILL
// at the next sample if still there. With nobody compiling they run on, to the hour that `make under-load` allows. A copy of that target's
// CMD is left alone, since its sentinel bounds it and its end here would read as a red. The holder of a loop's tree is told
// (`karo_lane_facts::busy_loops`), and each sample's `busy_loops` counts those found.

use std::path::{Path, PathBuf};

use karo_lane_facts::busy_loops;
use karo_os::signal::{send, Target, SIGKILL, SIGTERM};
use karo_text::builder_pool::{self, Tree};
use serde_json::{json, Value};

use super::{began, read, rustc, utc, Env};

// The busy loops that may run while other trees compile. A GUESS: under a fifth of 22 cores, where 14 took 9 of them.
// PROCESS: COMPILER_RUNS_SUPERVISED.load_bounded
const BESIDE: usize = 4;
// The seconds of its own processor time from which a shell is judged, and the least share of a core over its life. GUESSES: 14 loops at once
// each had two thirds of a core, and the busiest honest shell of 2026-12-31 used 46 s over hours, the next 7 s.
// PROCESS: COMPILER_RUNS_SUPERVISED.load_bounded
const BUSY_S: f64 = 10.0;
// PROCESS: COMPILER_RUNS_SUPERVISED.load_bounded
const SHARE: f64 = 0.1;
// The seconds a loop may live whoever compiles: `make under-load`'s longest bound, and a minute for its own ending.
// PROCESS: COMPILER_RUNS_SUPERVISED.load_bounded
const LONGEST_S: f64 = 3660.0;
// The programs whose own processor time is no work.
const IDLE_WORK: [&str; 7] = ["sh", "bash", "dash", "zsh", "yes", "stress", "stress-ng"];
// Linux's clock ticks a second, in which `/proc/<pid>/stat` gives its times.
// PROCESS: NONE (a unit, no process decision)
pub(super) const TICKS: f64 = 100.0;

// A busy loop: its pid and start, which name it for good, its age in seconds and where it works.
struct Loop {
    id: (u32, u64),
    age: f64,
    cwd: PathBuf,
}

// The loops sent TERM at the last sample.
#[derive(Default)]
pub struct Busy {
    asked: Vec<(u32, u64)>,
}

impl Busy {
    // PROCESS: COMPILER_RUNS_SUPERVISED.load_bounded
    // The loops of this moment counted on `row`, those past the bound ended and their trees' holders told; a line for each tree's.
    pub fn after(&mut self, env: &Env, row: &mut Value, at: u64) -> Vec<String> {
        let loops = found(&env.proc);
        row["busy_loops"] = json!(loops.len());
        let pool = builder_pool::read(&env.common);
        let compiling: Vec<PathBuf> = rustc(&env.proc)
            .into_iter()
            .filter_map(|p| cwd(&env.proc.join(p.to_string())))
            .collect();
        let (mut kept, mut told, mut asked) = (0, Vec::new(), Vec::new());
        for l in &loops {
            let tree = pool.iter().find(|t| l.cwd.starts_with(&t.tree));
            let own = tree.map_or(&l.cwd, |t| &t.tree);
            let beside = compiling.iter().any(|c| !c.starts_with(own));
            if l.age <= LONGEST_S && (!beside || kept < BESIDE) {
                kept += 1;
                continue;
            }
            let again = self.asked.contains(&l.id);
            send(
                Target::Process(l.id.0),
                if again { SIGKILL } else { SIGTERM },
            );
            asked.push(l.id);
            if !again {
                told.push((tree.map(Tree::holder), l.age > LONGEST_S));
            }
        }
        self.asked = asked;
        tell(env, told, at)
    }
}

// The word written for each holder in `told`, a row a loop ended with whether it was too old, and a line of `sampler.log` for each.
fn tell(env: &Env, mut told: Vec<(Option<String>, bool)>, at: u64) -> Vec<String> {
    told.sort();
    told.chunk_by(|a, b| a == b)
        .map(|same| {
            let (holder, old) = &same[0];
            let why = if *old {
                "a busy loop may run an hour at most".to_owned()
            } else {
                format!("{BESIDE} may run on the machine while other trees compile")
            };
            if let Some(holder) = holder {
                let file = busy_loops::file(&env.common, holder);
                let unread = serde_json::from_str::<Value>(&read(&file)).unwrap_or_default();
                let ended = unread["ended"].as_u64().unwrap_or(0) + same.len() as u64;
                let word = json!({"utc": utc(at), "ended": ended, "why": why});
                // the folder made as it is first needed
                let _ = file.parent().map(std::fs::create_dir_all);
                let _ = std::fs::write(&file, word.to_string());
            }
            let whose = holder.as_deref().unwrap_or("no builder");
            format!(
                "{} {} busy loops of {whose} ended: {why}",
                utc(at),
                same.len()
            )
        })
        .collect()
}

// The seconds the machine has been up.
pub(super) fn uptime(proc: &Path) -> f64 {
    let text = read(&proc.join("uptime"));
    let first = text.split_whitespace().next();
    first.and_then(|w| w.parse().ok()).unwrap_or(0.0)
}

// Every busy loop under `proc`, the oldest first.
fn found(proc: &Path) -> Vec<Loop> {
    let up = uptime(proc);
    let mut out: Vec<Loop> = std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| of(proc, e.file_name().to_str()?.parse().ok()?, up))
        .collect();
    out.sort_by_key(|l| (l.id.1, l.id.0));
    out
}

// Process `pid` where it is a busy loop, the machine `up` seconds.
#[expect(
    clippy::cast_precision_loss,
    reason = "ticks since the machine started, far under 2^52"
)]
fn of(proc: &Path, pid: u32, up: f64) -> Option<Loop> {
    let dir = proc.join(pid.to_string());
    let exe = std::fs::read_link(dir.join("exe")).ok()?;
    if !IDLE_WORK.contains(&exe.file_name()?.to_str()?) {
        return None;
    }
    let start = began(proc, pid)?;
    let age = up - start as f64 / TICKS;
    let used = own_time(&dir);
    let copy = std::fs::read(dir.join("environ"))
        .is_ok_and(|e| String::from_utf8_lossy(&e).contains("KARO_UNDER_LOAD_COPY="));
    (used >= BUSY_S && used >= SHARE * age && !copy).then_some(Loop {
        id: (pid, start),
        age,
        cwd: cwd(&dir)?,
    })
}

// The seconds of processor time the process in `dir` used itself, its children's left out: the 12th and 13th fields of its `stat` past the
// name.
fn own_time(dir: &Path) -> f64 {
    let stat = read(&dir.join("stat"));
    let rest = stat.rsplit_once(')').map_or("", |(_, rest)| rest);
    let ticks = rest.split_whitespace().skip(11).take(2);
    ticks.filter_map(|f| f.parse::<f64>().ok()).sum::<f64>() / TICKS
}

pub(super) fn cwd(dir: &Path) -> Option<PathBuf> {
    std::fs::read_link(dir.join("cwd")).ok()
}

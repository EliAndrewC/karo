// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed`
// A LIVE BUILDER WHOSE KEY RAN OUT, ENDED SO THAT IT IS RESUMED. A `claude -p` refused for want of credit waits for its background runs
// before it ends, and can do nothing with what they print: 536 T11's stood idle from 00:23:34Z to 00:33:50Z on 2027-01-02, was refused
// again, and was resumed only then. So [`end`] reads the refusal in a live builder's transcript (`account::refused::found`) and ends its
// `claude` at once, by a KILL, since a TERM would let it end its runs first. The runs go on ([`is_run`]), and [`kept`] names them to
// the builder resumed. Whatever else stood under it, such as a hook's waiter, is ended with it.
//
// A builder with a hand-in under it is left until that ends: the hand-in may let its tree go, and the end is then read as any other's.

use std::path::Path;

use karo_gate_task_tree::builder_tree::occupied;
use karo_lane_facts::agent;
use serde_json::{json, Value};

use super::{live, moves, REAP};
use crate::dispatch::account::refused;
use crate::dispatch::builder::{
    descendants, descendants_outside, handing_in, signal, Target, SIGKILL,
};
use crate::dispatch::run::restart::At;
use crate::log;

// Why a live builder refused for want of credit is ended, its `reap` move's `why`.
pub const REFUSED: &str = "its API key has no credit left";
// GUESS knob: the seconds a refusal stands before its builder is ended. One with no background run ends by itself within them, as it
// always did, and is resumed the same.
// PROCESS: GUESS
pub const STANDS_S: f64 = 10.0;
// What the command line of a shell that Claude Code's Bash tool starts holds: the snapshot of the user's shell it reads first.
const SNAPSHOT: &str = "/shell-snapshots/";
// The most characters of a run's command the resumed builder is shown.
// PROCESS: NONE - the length of a line of text
const SHOWN: usize = 200;

// The command line of process `pid` in `proc`.
fn line_of(proc: &Path, pid: u32) -> String {
    let cmd = std::fs::read(proc.join(pid.to_string()).join("cmdline")).unwrap_or_default();
    String::from_utf8_lossy(&cmd).replace('\0', " ")
}

// Whether process `pid` in `proc` is a run of a builder's own, a shell its Bash tool started.
fn is_run(proc: &Path, pid: u32) -> bool {
    line_of(proc, pid).contains(SNAPSHOT)
}

// Ends each live builder whose key was refused (see the module's comment), its key marked; the move lines written. `at.now` is the
// sweep's moment and `proc` the `/proc` read.
#[must_use]
pub fn end(at: At<'_>, proc: &Path) -> Vec<Value> {
    let Some(clock) = karo_os::iso::parse(at.now) else {
        return Vec::new();
    };
    let lines = log::read(at.common);
    let mut made = Vec::new();
    for b in live(at.common, &lines, proc) {
        let Some(since) = refused::found(at, &b.out).and_then(|f| f.since()) else {
            continue;
        };
        if clock - since < STANDS_S || handing_in(proc, &descendants(proc, b.pid)) {
            continue;
        }
        let under = descendants_outside(proc, b.pid, &|p| is_run(proc, p));
        let all = std::iter::once(b.pid).chain(under);
        let targets: Vec<Target> = all.map(Target::Process).collect();
        signal(&targets, SIGKILL);
        let mut fields = json!({"move": REAP, "pid": b.pid, "agent_log": b.out, "why": REFUSED, "signal": "KILL", "below": targets.len() - 1});
        fields[b.key.0] = json!(b.key.1);
        made.extend(log::written(at.common, at.now, moves::MOVE, &fields));
    }
    made
}

// The runs of the builder with marker `marker` that go on in `tree`, as the builder resumed there is told of them; empty where none does.
#[must_use]
pub fn kept(proc: &Path, tree: &Path, marker: &str) -> String {
    let mut runs: Vec<u32> = occupied::standing(proc, tree)
        .into_iter()
        .map(|(pid, _)| pid)
        .filter(|p| agent::lives(proc, u64::from(*p), marker) && is_run(proc, *p))
        .collect();
    // a subshell of a run has its command line too
    let inner: Vec<u32> = runs.iter().flat_map(|p| descendants(proc, *p)).collect();
    runs.retain(|p| !inner.contains(p));
    if runs.is_empty() {
        return String::new();
    }
    let said = runs.iter().map(|p| {
        let line = line_of(proc, *p);
        let cmd = line.split_once("eval ").map_or(line.as_str(), |(_, c)| c);
        format!(
            "- pid {p}: {}\n",
            cmd.trim().chars().take(SHOWN).collect::<String>()
        )
    });
    format!("STILL RUNNING, started by you before the change: do not start it again, and no notice will come of its end. Wait with `timeout 170 tail --pid=<pid> -f /dev/null`, then read its output file.\n{}", said.collect::<String>())
}

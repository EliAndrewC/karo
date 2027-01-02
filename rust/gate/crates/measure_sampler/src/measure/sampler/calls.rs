// A Bash call whose processes together hold more than one call may is ended, that call alone, before the memory all containers share is full
// and memguard ends whoever is largest. Each of a call's programs can be small: on 2027-01-02 eight greps of one builder held 411 MB each, and
// two minutes later another's script had compiler places of its own, eight rustc beside the machine's (S1121).
//
// A call is the shell Claude Code starts for it, the leader of its session, and what it started, by parent. What is not counted:
// - a compiler in the machine's shared places, with the linker it runs: the pool bounds them, and a check's own may pass the bound. One whose
//   `HOME` or places were set aside is counted;
// - an agent (`claude`) and what it runs, which has calls of its own;
// - a saved script with a bound of its own (`KARO_OWN_SCRIPT_MIB`, `scripts/gates/placed/own-script`).
// A check that goes on without its call has left the call's tree, and is in no sum.
//
// A call past the bound is sent TERM, every process of it but the agents', and KILL at the next sample if still there. Its session is told
// (`karo_lane_facts::ended_calls`). A sample is ten seconds, and a grep with a long count fills 400 MB in two, so that one is refused before
// it runs (`shell_check_hooks/long_repeat.rs`). Each sample's `call_most` is what the largest call held, in MiB.

use std::collections::BTreeMap;

use karo_lane_facts::ended_calls::{self, squeezed};
use karo_os::signal::{send, Target, SIGKILL, SIGTERM};
use serde_json::{json, Value};

use super::leftover::{processes, shown, Process, Processes, CALL};
use super::{off_pool, pss, read, utc, Env};

// The MiB that the processes of one Bash call may hold together.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.call_bounded
// PROCESS: GUESS
const MOST_MIB: u64 = 2048;
// The seconds a word nobody read is kept.
// PROCESS: NONE (the life of a file, no process decision)
const KEPT_S: u64 = 3600;

// Those sent TERM, each by its pid and start, kept while they live.
#[derive(Default)]
pub struct Calls {
    asked: Vec<(u32, u64)>,
}

// What a call's processes hold: every one it is ended with, and the bytes of those counted.
#[derive(Default)]
struct Held {
    all: Vec<u32>,
    bytes: u64,
    largest: (u64, u32),
}

impl Calls {
    // PROCESS: MEMORY_BOUGHT_WITH_TIME.call_bounded
    // The calls of this moment, the largest's sum put on `row`, those past the bound ended; a line of `sampler.log` for each.
    pub fn after(&mut self, env: &Env, row: &mut Value, at: u64) -> Vec<String> {
        let all = processes(&env.proc);
        self.asked
            .retain(|(pid, start)| all.get(pid).is_some_and(|p| p.start == *start));
        for (pid, _) in &self.asked {
            send(Target::Process(*pid), SIGKILL);
        }
        sweep(env, at);
        let calls = held(env, &all);
        let most = calls.values().map(|h| h.bytes >> 20).max();
        row["call_most"] = json!(most.unwrap_or(0));
        let mut lines = Vec::new();
        for (call, held) in calls {
            let shell = &all[&call];
            if held.bytes >> 20 <= MOST_MIB || self.asked.contains(&(call, shell.start)) {
                continue;
            }
            let largest = shown(&all[&held.largest.1]);
            let mib = held.bytes >> 20;
            // before the signal: the call's end is what its agent's hook is asked at
            tell(env, (call, shell), (mib, &largest), at);
            for pid in held.all {
                send(Target::Process(pid), SIGTERM);
                self.asked.push((pid, all[&pid].start));
            }
            lines.push(format!(
                "{} a Bash call past {MOST_MIB} MiB ended, {mib} MiB held, the largest `{largest}`: {}",
                utc(at),
                shown(shell)
            ));
        }
        lines
    }
}

// The word for the session of the call `pid`, which its next hook reads.
fn tell(env: &Env, (pid, shell): (u32, &Process), (mib, largest): (u64, &str), at: u64) {
    let session = off_pool::environ(&env.proc, pid)
        .iter()
        .find_map(|w| w.strip_prefix("CLAUDE_CODE_SESSION_ID="))
        .unwrap_or_default()
        .to_owned();
    let word = json!({
        "at": at, "utc": utc(at), "session": session, "mib": mib, "most": MOST_MIB, "largest": largest,
        "call": shown(shell), "command": squeezed(&shell.words.join(" "))
    });
    let dir = ended_calls::dir(&env.common);
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(
        dir.join(format!("{pid}-{}.json", shell.start)),
        word.to_string(),
    );
}

// The words older than [`KEPT_S`], removed.
fn sweep(env: &Env, at: u64) {
    let there = std::fs::read_dir(ended_calls::dir(&env.common));
    for entry in there.into_iter().flatten().flatten() {
        let word = serde_json::from_str::<Value>(&read(&entry.path())).unwrap_or_default();
        if at.saturating_sub(word["at"].as_u64().unwrap_or(0)) > KEPT_S {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

// Whether `p`, process `pid`, is the shell of a Bash call: read by its place on the command line, since an agent's prompt may hold the same
// text, and as its session's leader, since a subshell has the same command line.
fn is_call(pid: u32, p: &Process) -> bool {
    p.session == pid
        && p.words.get(1).is_some_and(|w| w == "-c")
        && p.words.get(2).is_some_and(|w| w.contains(CALL))
}

fn is_agent(p: &Process) -> bool {
    p.words[0].rsplit('/').next() == Some("claude")
}

// What each call of `all` holds, by the pid of its shell.
fn held(env: &Env, all: &Processes) -> BTreeMap<u32, Held> {
    let mut out: BTreeMap<u32, Held> = BTreeMap::new();
    for &pid in all.keys() {
        let Some(up) = to_call(all, pid) else {
            continue;
        };
        let call = out.entry(up[up.len() - 1]).or_default();
        call.all.push(pid);
        if apart(env, &up) {
            continue;
        }
        let bytes = pss::pss(&env.proc.join(pid.to_string())).unwrap_or(0);
        call.bytes += bytes;
        call.largest = call.largest.max((bytes, pid));
    }
    out
}

// Process `pid` and those above it, up to the shell of its call; none where it is in no call, or an agent or below one.
fn to_call(all: &Processes, pid: u32) -> Option<Vec<u32>> {
    let mut up = vec![pid];
    while up.len() < 60 {
        let at = up[up.len() - 1];
        let p = all.get(&at)?;
        if is_call(at, p) {
            return Some(up);
        }
        if is_agent(p) {
            return None;
        }
        up.push(p.parent);
    }
    None
}

// Whether the first of `up` is not counted: it or one above it is a compiler in the shared places, or it has a bound of its own.
fn apart(env: &Env, up: &[u32]) -> bool {
    let compiler = |pid: &u32| {
        read(&env.proc.join(pid.to_string()).join("comm")).trim() == "rustc"
            && off_pool::pooled(&env.proc, &env.slots, *pid)
    };
    let own = |w: &String| w.starts_with("KARO_OWN_SCRIPT_MIB=");
    up.iter().any(compiler) || off_pool::environ(&env.proc, up[0]).iter().any(own)
}

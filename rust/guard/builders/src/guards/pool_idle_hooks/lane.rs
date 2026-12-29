// PROCESS: `COORDINATOR_KEPT_AWAKE`
//
// THE LANE RULE of the pool-idle Stop: the coordinating session may not end its turn while a review dispatch it owes is not made,
// whatever runs, nor while the lane or its owed list needs it and nothing runs to wake it. The opening comment of
// `pool_idle_hooks.rs` says where this rule stands among the Stop's others.

use std::path::{Path, PathBuf};

use serde_json::Value;

#[cfg(test)]
use super::common_of;
use super::launched;
use karo_base::state::field;
use karo_guard_run_state::guards::stall_watchdog_hooks::pass;
use karo_lane::{lane_wake, stop_pass};

// The escape a command that starts a second wait takes (`again.rs`); a Stop hold is passed by `make stop-pass`.
pub(super) const LANE_TOKEN: &str = "LANE_WAIT_OK";

// What the lane rule says of one stop. Its `Held` and `Stalled` holds are `COORDINATOR_KEPT_AWAKE.lane_wait_running`, its
// `Unwoken` hold `COORDINATOR_KEPT_AWAKE.unwoken_stop`, its `Owed` hold `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Lane {
    // Not held, nothing recorded.
    Quiet,
    // Held: what the lane holds, and the clone whose `make lane-wait` would wake the session.
    Held { why: String, clone: PathBuf },
    // Held: a tier review or a fix-up check is owed and this session has not dispatched it. It holds the lane's `owed` line that
    // names it.
    Owed(String),
    // Held: the lane's work has waited the heartbeat's ceiling to reach `develop` (`karo_lane::lane_wake::heartbeat`) and nothing
    // runs that would tell the session, whatever says that the runners will wake it. It holds the stall's
    // line and the clone.
    Stalled { line: String, clone: PathBuf },
    // Held: the owed list holds open items and nothing runs to wake the session - no `make lane-wait` or `make watchdog` of the
    // clone, no agent or background task of the session's own. It holds the items' ids and the clone whose watchdog would wake
    // it.
    Unwoken { ids: Vec<usize>, clone: PathBuf },
}

// The verdict of the lane rule on one stop of the session whose clone is `clone`, `/proc` at `proc`: [`judge_lane_in`] with a
// reading of the lane of its own and no recorded hold.
#[cfg(test)]
pub(crate) fn judge_lane(input: &Value, clone: Option<&Path>, proc: &Path) -> Lane {
    let read = clone.map(|c| lane_wake::Reading::new(common_of(c)));
    judge_lane_in(input, clone, proc, read.as_ref(), false)
}

// The verdict of the lane rule on one stop of the session whose clone is `clone`, with `/proc` at `proc`. `read` is the Stop's
// one reading of the clone's lane, which the hold rule shares so that the log is parsed once a Stop. `held` says that a recorded
// hold of the lane stands.
//
// A `make lane-wait` or a watchdog counts when its working directory lies in the clone, whichever session started it: one session
// works a clone.
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`
// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop`
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
pub(super) fn judge_lane_in(
    input: &Value,
    clone: Option<&Path>,
    proc: &Path,
    read: Option<&lane_wake::Reading>,
    held: bool,
) -> Lane {
    if !field(input, "agent_id").is_empty() {
        return Lane::Quiet;
    }
    let (Some(clone), Some(read)) = (clone, read) else {
        return Lane::Quiet;
    };
    // The owed dispatch is read first: a lane-wait that runs does not pass it.
    let transcript = Path::new(field(input, "transcript_path"));
    // The dispatch may have been made by another session or by an agent, which this transcript does not show, so the clone's
    // event logs are read too.
    let events = karo_text::layout::log_path(clone, "");
    let events = events.parent().unwrap_or(clone);
    // Under a hold no other question reads the lane's log, so a cheap look at a few of its lines comes before the whole.
    let owed = (!held || lane_wake::owed::may_owe(read.common()))
        .then(|| lane_wake::owed::dispatch_owed_in(read))
        .flatten()
        .filter(|o| {
            // Both are read back only to the time of the owed line.
            !lane_wake::owed::dispatched(transcript, &o.bundle, &o.since)
                && !lane_wake::owed::logged(events, &o.bundle, &o.since)
        });
    // A hold that `make stop-pass` was given for passes; another is kept as what the next pass answers.
    let over = |key: &str, lane: Lane| {
        if stop_pass::given(read.common(), stop_pass::LANE, key).is_some() {
            return Lane::Quiet;
        }
        stop_pass::hold(read.common(), key);
        lane
    };
    let stalled = |s: lane_wake::heartbeat::Stall| {
        // The block shows the stall's line, so this ceiling is recorded as said and the wait that the block asks for sleeps to
        // the next one. Where the log cannot be written, that wait only wakes the session once more, so the error is ignored.
        let _ = s.record_shown_in(read, karo_os::iso::now());
        // its clock's start is its own for as long as it stands, its line's minutes are not
        let key = stop_pass::stalled(&s.fields()["since"].to_string());
        let clone = clone.to_path_buf();
        let line = s.line();
        over(&key, Lane::Stalled { line, clone })
    };
    // Under a recorded hold the lane rests because someone chose it, so its waiting work is no stall
    // (`COORDINATOR_KEPT_AWAKE.deliberate_stop`). The owed dispatch and the owed list's wake source are still asked for.
    let stall = || {
        if held {
            return None;
        }
        lane_wake::heartbeat::stall_in(read, karo_os::iso::now(), lane_wake::heartbeat::bound())
    };
    // A lane-wait that has just exited is gone from `/proc` while its notice, which wakes the session, is still on its way: the
    // transcript tells of that one.
    let waiting = || waits(proc, clone) || launched::launched(transcript, clone, proc);
    // A RUNNING WATCHDOG takes the steps of `make lane-wait` itself (the lane crate's `wake::step`): it passes on the lane's owed
    // lines and writes the heartbeat each ceiling that a stall lasts. So it passes every hold that a lane-wait passes. One that
    // this Stop's own restart is starting counts too (`starting.rs`).
    let seen = std::cell::OnceCell::new();
    let watched = || {
        // Timed as a part of its own, so that `stop-timing.tsv` tells a wait for the watchdog from the rule's own work.
        *seen.get_or_init(|| {
            karo_hooks::protocol::timing::part("watchdog-wait", || {
                use super::starting::{watched, REAL, START_WAIT_S};
                watched(read.common(), clone, proc, START_WAIT_S, REAL)
            })
        })
    };
    if let Some(o) = owed {
        return over(&stop_pass::owed(&o.line), Lane::Owed(o.line));
    }
    // A lane-wait that runs passes the stall too: it writes its line each ceiling that the stall lasts, and so wakes the session.
    // This is one match because a `let ... else` after the checks above would hold a branch that no input reaches.
    match (
        stall(),
        (!held).then(|| lane_wake::holds_in(read)).flatten(),
    ) {
        // A quiet lane still leaves the owed list to ask of.
        (None, None) => match unwoken(read, clone, transcript, &waiting, &watched) {
            Lane::Unwoken { ids, clone } => {
                over(&format!("unwoken {ids:?}"), Lane::Unwoken { ids, clone })
            }
            quiet => quiet,
        },
        _ if waiting() => Lane::Quiet,
        (Some(_), _) if watched() => Lane::Quiet,
        (Some(s), _) => stalled(s),
        (None, Some(_)) if watched() => Lane::Quiet,
        (None, Some(why)) => {
            let clone = clone.to_path_buf();
            over(&why.clone(), Lane::Held { why, clone })
        }
    }
}

// PROCESS: `COORDINATOR_KEPT_AWAKE`
//
// THE OWED LIST NEEDS A WAKE SOURCE. With the lane otherwise quiet, an open item of the owed list under `read`'s common directory
// holds the Stop unless something runs to wake the session: a `make lane-wait` of `clone` (`waiting`), a watchdog of the clone,
// running or starting (`watched`), or an agent or background task of the session's own (`set_down_hooks::running_briefs`), whose
// notice wakes it. An item that is not yet due counts, since one that waits on an event is the session's to act on when the event
// comes. Without this the session can sit idle for hours over an item that nothing will bring back to it.
//
// The cheap reads come first: the list is one file, then the wait, then the transcript. A scheduled wakeup is not read, because
// `wakeup_hooks` refuses one outside a live `/loop`; a cron is said by `make stop-pass`.
// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop`
fn unwoken(
    read: &lane_wake::Reading,
    clone: &Path,
    transcript: &Path,
    waiting: &dyn Fn() -> bool,
    watched: &dyn Fn() -> bool,
) -> Lane {
    let ids = karo_lane::owed_due::open_ids(read.common());
    let own = || {
        let path = Some(transcript).filter(|t| !t.as_os_str().is_empty());
        path.is_some_and(|t| {
            karo_set_down::guards::set_down_hooks::running_briefs(t).is_ok_and(|b| !b.is_empty())
        })
    };
    if ids.is_empty() || waiting() || watched() || own() {
        return Lane::Quiet;
    }
    Lane::Unwoken {
        ids,
        clone: clone.to_path_buf(),
    }
}

// Whether a `make lane-wait`, or the `karo-gate lane wait` it runs, works in `clone`.
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
fn waits(proc: &Path, clone: &Path) -> bool {
    waiter(proc, clone).is_some()
}

// The lowest pid of a `make lane-wait`, or of the `karo-gate lane wait` it runs, working in `clone`. The make counts from its
// start, since `karo-gate.sh` may still be building the binary. The refusal of a second wait names this pid.
pub(super) fn waiter(proc: &Path, clone: &Path) -> Option<u64> {
    process(proc, clone, &|argv| {
        pass::waits_on_lane(argv) || pass::lane_wait_make(argv)
    })
}

// The lowest pid in `proc` whose argv `is` takes and whose working directory lies in `clone`.
pub(super) fn process(proc: &Path, clone: &Path, is: &dyn Fn(&[String]) -> bool) -> Option<u64> {
    let all = std::fs::read_dir(proc).into_iter().flatten().flatten();
    all.filter_map(|d| {
        let pid = d.file_name().to_string_lossy().parse::<u64>().ok()?;
        Some((pid, d))
    })
    .filter(|(_, d)| {
        let bytes = std::fs::read(d.path().join("cmdline")).unwrap_or_default();
        let argv: Vec<String> = bytes
            .split(|c| *c == 0)
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect();
        is(&argv) && std::fs::read_link(d.path().join("cwd")).is_ok_and(|c| c.starts_with(clone))
    })
    .map(|(pid, _)| pid)
    .min()
}

// The lane rule's block; none where the stop passes.
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`
// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop`
pub(crate) fn lane_refusal(lane: &Lane) -> Option<String> {
    match lane {
        Lane::Quiet => None,
        Lane::Held { why, clone } => Some(format!(
            "pool-idle: {why} on the lane, and no watchdog of this clone runs, so nothing wakes this session when the lane owes it a line. Start it before this turn ends, with run_in_background: true:\n  make -C {} watchdog\nOr, nothing of it in the message: make stop-pass RULE=pool-idle WHY=\"<why not: 2+ words, under 100 characters>\"\n",
            clone.display()
        )),
        Lane::Owed(owed) => Some(format!(
            "pool-idle: a tier review dispatch is owed on the lane, and this session has not made it - the batch's critical path waits on it (464 T66):\n  {owed}\nDispatch it before this turn ends. make stop-pass RULE=pool-idle WHY= passes it only for a stop the GM asked for or the soft cap's set-down, which WHY= names.\n"
        )),
        Lane::Stalled { line, clone } => Some(format!(
            "pool-idle: the lane has stalled, and no runner's line has said so (464 T160):\n  {line}\nAct on what it waits on, and start the watchdog, which wakes this session each hour the stall lasts, with run_in_background: true:\n  make -C {} watchdog\nmake stop-pass RULE=pool-idle WHY= passes it only for a stop the GM asked for or the soft cap's set-down, which WHY= names.\n",
            clone.display()
        )),
        Lane::Unwoken { ids, clone } => {
            let ids: Vec<String> = ids.iter().map(|i| format!("#{i}")).collect();
            Some(format!(
                // The watchdog alone is named: it takes the wait's steps too, so a lane-wait beside it would only wake the
                // session twice.
                "pool-idle: the owed list holds open item(s) {} (make owed names them), and nothing will wake this session (no watchdog, agent or background task). Start the watchdog now, which wakes it when it sits idle over work, with run_in_background: true:\n  make -C {} watchdog\nOr, nothing of it in the message: make stop-pass RULE=pool-idle WHY=\"<why nothing need wake this session: 2+ words, under 100 characters>\"\n",
                ids.join(", "),
                clone.display()
            ))
        }
    }
}

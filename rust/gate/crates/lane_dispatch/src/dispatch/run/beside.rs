// THE SWEEPS BESIDE A RUNNER'S LOOP: the threads that read the builders' ends and start the next ones while the runner's own step runs, so
// a gate's minutes hold no free tree idle. What each sweep does is `run.rs`'s and its neighbors'.

use std::path::Path;

use serde_json::json;

use super::{ends_until, handouts_until, policy, several, tells, WHY};
use crate::dispatch::builder::tier;
use crate::supervised::Which;
use crate::{log, moves};

// `work` (the loop of the runner `which`) run with the threads of [`with_beside_as`] beside it, all stopped and joined before `work`'s
// end is returned and acted on: the runner's `exec` onto a moved tool would drop a brief half made. The briefs under way ([`super::several`]) are waited
// for and no other begun: one sweep filled four trees over 9 minutes while promotion waited (2026-12-24T02:37Z).
pub fn with_beside<T>(common: &Path, which: Which, poll_s: f64, work: impl FnOnce() -> T) -> T {
    with_beside_as(
        common,
        which,
        &|k: &str| karo_text::env::opt(k),
        poll_s,
        work,
    )
}

// How often a sweep's wait looks whether it is woken ([`beside`]): the read of one small file.
// PROCESS: NONE
const WOKEN: std::time::Duration = std::time::Duration::from_millis(20);

// A sweep that nothing wakes before its poll.
// One named function, since a closure at each sweep is called by a run that outlasts a poll alone
fn never() -> bool {
    false
}

// The runner's environment as its sweeps' threads read it.
pub type Env<'a> = &'a (dyn Fn(&str) -> Option<String> + Sync);

// The sweeps' stop, set as `work` ends or unwinds. A panic in `work` that left it unset kept the scope waiting on its threads for good,
// the runner alive with its lock held and no other started in its place.
struct Stops<'a>(&'a std::sync::atomic::AtomicBool, Vec<std::thread::Thread>);

impl Drop for Stops<'_> {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
        // each sweep's wait between its runs is ended, not sat out
        self.1.iter().for_each(std::thread::Thread::unpark);
    }
}

// GUESS knob: the least seconds between two of a sweep's runs, whatever the runner's poll: a poll of 0 would run it without a pause.
// PROCESS: GUESS
const POLL_MIN_S: f64 = 0.1;

// GUESS knob: the seconds between two runs of the tells ([`tells`]), whatever the runner's poll: one takes some 20 s of processor time.
// PROCESS: GUESS
const TELL_S: f64 = 60.0;

// [`with_beside`] with its environment `env` given (a test's knobs and stand-in programs). The ends have a thread of their own
// because a sweep's briefs take a minute or more, and an end read on the same thread would wait for them all.
//
// The ends and the handouts are made by the one runner that starts the pool's builders, promotion's. The lane's runner makes what
// follows its batch's fix-up builder (`moves::fixups`) and the coordinating session's restart onto an update.
pub fn with_beside_as<T>(
    common: &Path,
    which: Which,
    env: Env<'_>,
    poll_s: f64,
    work: impl FnOnce() -> T,
) -> T {
    // the runner's memory arenas are capped before its sweeps' threads are started (`karo_base`'s `arena.rs`)
    karo_os::arena::cap();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let starts = || which == Which::Check;
    let poll_s = poll_s.max(POLL_MIN_S);
    let stopping = || stop.load(std::sync::atomic::Ordering::Relaxed);
    // set as a builder's end is read, which wakes the handouts
    let ended = std::sync::atomic::AtomicBool::new(false);
    // the ranking, made ahead by one thread for the picks of the other
    let ranking = policy::sweep::Shared::default();
    std::thread::scope(|s| {
        let mut sweeps = Vec::new();
        let ends = s.spawn(|| {
            beside((common, "ends"), poll_s, (&stop, &never), &|now| {
                let proc = &crate::dispatch::proc();
                if starts() {
                    let made = ends_until((common, env), now, proc, &stopping);
                    if made.iter().any(|l| l["move"] == super::ENDED) {
                        ended.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                if which == Which::Lane {
                    let _ = moves::fixups(common, env, now, proc);
                }
            });
        });
        sweeps.push(ends.thread().clone());
        let handouts = s.spawn(|| {
            // the ranking is kept from one pass to the next, so that a place that comes free is given it as it stands
            let _one = policy::sweep::Sweep::over(&ranking);
            let seen = std::cell::RefCell::new(Vec::new());
            let woken = || woken(common, &ended, &seen.borrow());
            beside((common, "handouts"), poll_s, (&stop, &woken), &|now| {
                seen.replace(several::free(common));
                // the other project worked has its builders started by the factory's runner, while that one can
                if starts() && !super::other::scheduled(common, env) {
                    let _ = handouts_until(common, env, now, &stopping);
                }
            });
        });
        sweeps.push(handouts.thread().clone());
        // on a thread of its own, since a place that comes free while a ranking is made would else wait for it
        let ahead = s.spawn(|| {
            let _one = policy::sweep::Sweep::over(&ranking);
            beside((common, "ranking"), poll_s, (&stop, &never), &|_| {
                if starts() && !super::other::scheduled(common, env) {
                    warm(common, env);
                }
            });
        });
        sweeps.push(ahead.thread().clone());
        let telling = s.spawn(|| {
            let poll_s = poll_s.max(TELL_S);
            beside((common, "tells"), poll_s, (&stop, &never), &|now| {
                if starts() {
                    let _ = tells(common, env, now, &stopping);
                }
            });
        });
        sweeps.push(telling.thread().clone());
        let disk = s.spawn(|| {
            beside(
                (common, "disk-sweep"),
                crate::dispatch::disk::CHECK_S,
                (&stop, &never),
                &|_| {
                    crate::dispatch::disk::sweep(common, env);
                    crate::dispatch::git_cleanup::sweep(common);
                },
            );
        });
        sweeps.push(disk.thread().clone());
        let unwatched = s.spawn(|| {
            let every = crate::dispatch::unwatched::CHECK_S;
            beside((common, "unwatched"), every, (&stop, &never), &|now| {
                if starts() {
                    crate::dispatch::unwatched::sweep(common, now);
                }
            });
        });
        sweeps.push(unwatched.thread().clone());
        // promotion's repairs have a thread of their own: its step leaves their builders' starts to it, and behind the handouts one would
        // wait for every brief of a sweep, up to 9 minutes for four trees
        let _beside = (which == Which::Check).then(|| {
            let repairs = s.spawn(|| {
                beside((common, "repairs"), poll_s, (&stop, &never), &|_| {
                    let _ = tier::unheld(common, env);
                });
            });
            sweeps.push(repairs.thread().clone());
            tier::Beside::of(common)
        });
        // the coordinating session's restart onto an update is looked for beside the step as the ends are
        if which == Which::Lane {
            let respawn = s.spawn(|| {
                beside(
                    (common, "respawn"),
                    crate::dispatch::respawn::CHECK_S,
                    (&stop, &never),
                    &|_| {
                        let _ = crate::dispatch::respawn::sweep(common, env);
                    },
                );
            });
            sweeps.push(respawn.thread().clone());
        }
        let _stops = Stops(&stop, sweeps);
        work()
    })
}

// Whether the handouts are to run again at once: a builder's end was read since (`ended`, taken in here), or a tree stands free that is none
// of `seen`, those free as their last pass began.
pub(super) fn woken(
    common: &Path,
    ended: &std::sync::atomic::AtomicBool,
    seen: &[std::path::PathBuf],
) -> bool {
    ended.swap(false, std::sync::atomic::Ordering::Relaxed) || several::freed(common, seen)
}

// The next pick's ranking made ahead of the place that takes it (`policy::sweep::warm`), where the runner may start a builder at all.
pub(super) fn warm(common: &Path, env: Env<'_>) {
    let may = karo_lane::tiers::run_dispatches(common)
        && karo_lane::pool_hold::run::dispatching(common).is_some()
        && karo_lane::lane_hold::winding(common).is_none()
        && crate::offer::runner_pause(common, super::soft_cap::passes(common, env)).is_none();
    if may {
        let read = karo_lane::lane_wake::Reading::new(common.to_path_buf());
        policy::sweep::warm(&crate::git::pool_tree(common), &read);
    }
}

// A sweep beside the runner's step: `sweep`, called `name`, given the time every `poll_s` until `stop` is set, which is read
// between sweeps and where the thread is unparked ([`Stops`]). It runs on a thread of the runner's own, so a gate's minutes in the step hold no free tree idle and
// leave no end unread. The next one begins as soon as `woken` says so, looked for every [`WOKEN`], the poll its fallback.
//
// A sweep that panics is said on the lane's log of `common`, a wake, and the next one runs: the thread would else end alone, the
// runner going on with no builder started and nothing said. The same words are said once, not at every poll.
pub(super) fn beside(
    (common, name): (&Path, &str),
    poll_s: f64,
    (stop, woken): (&std::sync::atomic::AtomicBool, &dyn Fn() -> bool),
    sweep: &dyn Fn(&str),
) {
    use std::sync::atomic::Ordering;
    let poll = std::time::Duration::from_secs_f64(poll_s);
    let mut told = String::new();
    while !stop.load(Ordering::Relaxed) {
        let now = karo_gate_core::record::repo::utc_now();
        let swept = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sweep(&now)));
        if let Err(p) = swept {
            let words = p.downcast_ref::<String>().cloned();
            let words = words.or_else(|| p.downcast_ref::<&str>().map(|w| (*w).to_owned()));
            let line = format!(
                "lane: the runner's {name} sweep panicked - {}; it is tried again every {poll_s:.0} s, and until it passes the work it does is not done",
                words.unwrap_or_default()
            );
            if line != told {
                let _ = log::append(common, &now, "owed", &json!({"why": WHY, "line": line}));
                told = line;
            }
        }
        // the sweep's parsed logs are freed; this gives their pages back (`karo_base`'s `arena.rs`)
        karo_os::arena::trim();
        let until = std::time::Instant::now() + poll;
        while !stop.load(Ordering::Relaxed) {
            let left = until.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() || woken() {
                break;
            }
            std::thread::park_timeout(left.min(WOKEN));
        }
    }
}

// What `make pool-run`, `make pool-start`, `make designate` and `make work-mode SET=` start. It is here and not with the run list's own module
// (`rust/gate/crates/lane_dispatch/src/dispatch/run.rs`), because only this crate stands above the runner's and can start the
// runner.

use std::path::Path;

use karo_gate_core::Reply;

use crate::asks::{Asks, Programs};
use crate::locks::START_WAIT_S;
use crate::runner;

// `done`, the answer of the task verb `verb` run from `cwd`, with the runner started where a `pool-run`, a `pool-start`, a `designate` or a `work-mode SET=` succeeded. Only the
// lane's runner sweeps the run list, a hand-in starts it, and it ends by itself when idle ([`crate::locks::LANE_IDLE_S`]).
// Without this, a run list set while no runner is alive would start nothing until someone briefed a task by hand.
//
// The runner is started as a hand-in starts it, and only where a run list stands, or for a `pool-start` its stand-in, and the `run-dispatch` knob is `runner`. What the start says follows the verb's
// own words, and its failure does not change the verb's exit. `make builder-done ALREADY_BUILT=` needs nothing here:
// it is `karo-gate land --hand-in`, whose success starts the runner already (the binary's `land_or_hand_in`). PROCESS: `POOL_TREES_KEPT_BUSY`
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
#[must_use]
pub fn after_verb(verb: &str, done: Reply, cwd: &Path, exe: &Path) -> Reply {
    let env = |k: &str| std::env::var(k).ok();
    after_in(verb, done, exe, (&Programs(cwd), &env))
}

// [`after_verb`] in the clone `asks` names, the verb's own words read from `env`. A `pool-start` with no pause standing starts its tasks here, and
// says what became of each on the last lines.
fn after_in(
    verb: &str,
    mut done: Reply,
    exe: &Path,
    (asks, env): (&dyn Asks, &dyn Fn(&str) -> Option<String>),
) -> Reply {
    if !["pool-run", "pool-start", "designate", "work-mode"].contains(&verb) || done.code != 0 {
        return done;
    }
    // the mode only asked for starts nothing
    if verb == "work-mode" && env("WORK_MODE_SET").unwrap_or_default().is_empty() {
        return done;
    }
    let Ok(Some(common)) = asks.clone_dir() else {
        return done;
    };
    let word = |k: &str| env(k).filter(|_| verb == "pool-start").unwrap_or_default();
    let names = karo_lane::pool_hold::parse(&word("POOL_START_TASKS")).unwrap_or_default();
    let mut each = String::new();
    if !names.is_empty() && karo_lane::pool_hold::paused(&common).is_none() {
        let now = karo_gate_core::record::repo::utc_now();
        let gm = word("POOL_START_GM");
        each = crate::dispatch::run::named::by_the_gm(&common, env, &now, (&names, &gm));
    }
    if !(karo_lane::tiers::run_dispatches(&common)
        // a pause that stands beside designated work keeps it unworked, so it starts no runner
        && (!["designate", "work-mode"].contains(&verb) || karo_lane::pool_hold::paused(&common).is_none())
        && (verb == "pool-start" || karo_lane::pool_hold::run::read(&common).is_some()))
    {
        done.stdout += &each;
        return done;
    }
    let exe = runner::runner_exe(&common, exe);
    let started = runner::start(&common, &exe, "setsid", START_WAIT_S);
    done.stdout += &started.stdout;
    done.stdout += &each;
    done.stderr += &started.stderr;
    done
}

#[cfg(test)]
mod tests;

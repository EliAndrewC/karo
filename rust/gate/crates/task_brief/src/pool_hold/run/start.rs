// PROCESS: `POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing`
// `karo-gate pool-start`: tasks the GM names started while the weekly soft cap's pause stands, and nothing else. `make pool-start TASKS="S3083"
// GM="<his words>"` keeps them in the pause's record (`karo_lane::pool_hold::start`), where the lane's runner finds them; bare, it lists them;
// `CLEAR=1` takes them off, a builder at work going on. They end with the pause.
//
// THE NAME IS THE GO: each one's `make pool-hold` hold is lifted, and it is taken into the designated work or the run list where one stands,
// since the ranking offers nothing outside those. What a named task waits on is not started with it, only said: he named what is to run.
//
// Refused with no pause of the soft cap: with none the ranking starts tasks itself, and a pause for another reason is the GM's own stop.

use std::path::Path;

use karo_gate_core::Reply;
use karo_lane::pool_hold::{self, designated, start};
use karo_lane::tiers;
use karo_queue::builder_queue::light::Lights;
use karo_queue::builder_queue::policy;
use karo_queue::builder_queue::policy::run::{left_out, left_research, mark, Mark};

use crate::builder_tree::{log_in, pool, refused, Pool};
use crate::reply;

// `karo-gate pool-start` from `cwd`, its words read from `POOL_START_TASKS`, `POOL_START_GM` and `POOL_START_CLEAR`.
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let var = |k: &str| std::env::var(format!("POOL_START_{k}")).unwrap_or_default();
    run(
        cwd,
        (&var("TASKS"), &var("GM"), !var("CLEAR").is_empty()),
        &karo_gate_core::record::repo::utc_now(),
    )
}

// The verb over the clone of `cwd` at `utc`: the tasks `words` started on the GM's words `gm`, or with `clear` every one taken off.
#[must_use]
pub fn run(cwd: &Path, (words, gm, clear): (&str, &str, bool), utc: &str) -> Reply {
    let done = pool(cwd).map_err(|no| no.to_string()).and_then(|p| {
        if clear {
            start::change(&p.common, &Vec::clear)?;
            return Ok("pool-start: no task is started under the pause any more; a builder at work goes on\n".to_owned());
        }
        if words.trim().is_empty() {
            return Ok(listed(&p));
        }
        started(&p, words, gm.trim(), utc)
    });
    match done {
        Ok(out) => reply(out, String::new(), 0),
        Err(no) => refused(format!("pool-start: {no}; nothing started\n")),
    }
}

// What stands started under `p`'s pause.
fn listed(p: &Pool) -> String {
    let names = pool_hold::paused(&p.common).map_or_else(Vec::new, |z| z.start);
    if names.is_empty() {
        return "pool-start: no task is started under a pause of the weekly soft cap - make pool-start TASKS=\"<F> T<n> ...\" GM=\"<his words>\"\n".to_owned();
    }
    said(p, &names)
}

// The tasks `words` started at `utc`: what is said of them.
//
// # Errors
// Why none is: a word that names no open task, no words of the GM's, no pause of the soft cap, or a record that cannot be written.
fn started(p: &Pool, words: &str, gm: &str, utc: &str) -> Result<String, String> {
    let names = pool_hold::parse(words)?;
    for n in &names {
        if !n.contains(' ') {
            return Err(format!("{n} is no task: a feature is started task by task, and a lane repair starts by itself"));
        }
        match mark(&p.clone, n) {
            Mark::Open => {}
            Mark::Ticked => return Err(format!("{n} is done")),
            Mark::Absent => {
                return Err(format!(
                    "{n} has no open box (a wrong id, or not on staging yet)"
                ))
            }
        }
    }
    if gm.is_empty() {
        return Err(
            "GM=\"<his words>\" is missing: only the GM starts work past the cap".to_owned(),
        );
    }
    // the pause first: with none to start them under, no hold is lifted and no list changed
    let all = start::change(&p.common, &|to| add(to, &names))
        .map_err(|e| format!("{e} (with no pause make prioritize puts a task first; a pause for another reason is the GM's own stop)"))?;
    let mut out = String::new();
    let lifted = pool_hold::clear(&p.common, &names, "make pool-start")?;
    if !lifted.is_empty() {
        out = format!(
            "pool-start: {} lifted from make pool-hold's hold\n",
            lifted.join(", ")
        );
    }
    // his own on the priority's list too, at every later write of it
    for n in &names {
        pool_hold::named::set(&p.common, n, gm, utc)?;
    }
    taken_in(p, &names, utc)?;
    log_in(
        &p.common,
        &serde_json::json!({"utc": utc, "event": "pool-start", "names": names, "gm": gm}),
    );
    Ok(out + &said(p, &all))
}

// `names` added to `to`, each once.
fn add(to: &mut Vec<String>, names: &[String]) {
    for n in names {
        if !to.contains(n) {
            to.push(n.clone());
        }
    }
}

// `names` taken into the designated work standing over `p`'s clone, or put at the head of its run list; neither standing, nothing.
fn taken_in(p: &Pool, names: &[String], utc: &str) -> Result<(), String> {
    if designated::read(&p.common).is_some() {
        return designated::change(&p.common, |d| {
            if let Some(d) = d {
                d.last.retain(|n| !names.contains(n));
                add(&mut d.names, names);
                utc.clone_into(&mut d.changed);
            }
        });
    }
    if pool_hold::run::worked(&p.common).is_none() {
        return Ok(());
    }
    let knob = |n: &str| tiers::whole(&p.common, n);
    let depth = knob(tiers::RUN_FOLLOW_DEPTH)?;
    let asked: Vec<_> = names.iter().map(|n| (n.clone(), None)).collect();
    let (given, kinds) = super::kinded(&p.clone, &asked, (depth, knob(tiers::RUN_FOLLOW_CAP)?));
    let given: Vec<_> = given
        .into_iter()
        .map(|(n, d)| (n, d.unwrap_or(depth)))
        .collect();
    // at the head as they are named, by no number: the runner starts them now, on the GM's words
    pool_hold::run::prioritize(&p.common, &given, &kinds, &|l| l).map(|_| ())
}

// Why the lane's runner would start `name` in no tree though the ranking offers it: its walk (`offer.rs` of the runner's crate) leaves research
// with no list naming it and a task that only ticks others, and starts nothing where the session dispatches. None where it would.
fn runner_leaves(p: &Pool, lights: &Lights, name: &str) -> Option<&'static str> {
    let run = pool_hold::run::dispatching(&p.common).filter(|_| tiers::run_dispatches(&p.common));
    let Some(run) = run else {
        return Some("the session hands tasks out, not the runner (make tiers, run-dispatch) - make builder-brief starts it");
    };
    let (key, task) = name.split_once(' ')?;
    let tasks = [task.to_owned()];
    if left_research(&run, lights, key, &tasks) {
        return Some("research, which no builder does - it is worked in a pages tree");
    }
    lights
        .ticks(key, &tasks)
        .then_some("it only ticks other tasks - make tick does it")
}

// Each of `names` with whether the ranking offers it and the runner takes it, and why not.
fn said(p: &Pool, names: &[String]) -> String {
    let r = policy::ranked(&p.clone, "");
    let lights = Lights::at(&p.clone, &p.common, tiers::lights(&p.common));
    let mut out = "pool-start: started under the weekly soft cap's pause, and nothing else but the lane's repairs (make pool-start CLEAR=1 takes them off, the pause's end does too):\n".to_owned();
    for n in names {
        let why = if mark(&p.clone, n) == Mark::Ticked {
            "done".to_owned()
        } else {
            let not = left_out(&r, n).map(|why| format!("not offered now: {why}"));
            let left =
                || runner_leaves(p, &lights, n).map(|why| format!("not started by this: {why}"));
            not.or_else(left)
                .unwrap_or_else(|| "the runner starts it as a tree is free".to_owned())
        };
        out += &format!("pool-start:   {n} - {why}\n");
    }
    super::super::held_off(p, names, &mut out);
    out
}

#[cfg(test)]
mod tests;

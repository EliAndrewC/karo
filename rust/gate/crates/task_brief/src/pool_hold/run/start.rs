// PROCESS: `POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing`
// `karo-gate pool-start`: tasks the GM names started while the weekly soft cap's pause stands, and nothing else. `make pool-start TASKS="S3083"
// GM="<his words>"` keeps them in the pause's record (`karo_lane::pool_hold::start`), where the lane's runner finds them; bare, it lists them;
// `CLEAR=1` takes them off, a builder at work going on. They end with the pause.
//
// THE NAME IS THE GO: each one's `make pool-hold` hold is lifted, and it is taken into the designated work or the run list where one stands,
// since the ranking offers nothing outside those. What a named task waits on is not started with it, only said: he named what is to run.
//
// WITH NO PAUSE the same words put the tasks at the front of the queue in the order given, as `make prioritize` does, marked with the GM's words
// ([`put_first`]); the lane's after-step then starts each that a free builder can take and says of each what became of it
// (`karo_gate_lane_dispatch::dispatch::run::named::by_the_gm`). A pause for another reason is the GM's own stop, and refuses.

use std::path::Path;

use karo_gate_core::Reply;
use karo_lane::pool_hold::{self, designated, start};
use karo_lane::tiers;
use karo_queue::builder_queue::light::Lights;
use karo_queue::builder_queue::policy;
use karo_queue::builder_queue::policy::run::{left_out, left_research, mark, Mark};

use crate::builder_brief::offered;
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
        started(&p, cwd, words, gm.trim(), utc)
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
// Why none is: a word that names no open task, no words of the GM's, the GM's own pause, or a record that cannot be written.
fn started(p: &Pool, cwd: &Path, words: &str, gm: &str, utc: &str) -> Result<String, String> {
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
            "GM=\"<his words>\" is missing: only the GM starts work past the cap or the queue"
                .to_owned(),
        );
    }
    if pool_hold::paused(&p.common).is_none() {
        return put_first(p, cwd, &names, gm, utc);
    }
    // the pause first: under another than the soft cap's, no hold is lifted and no list changed
    let all = start::change(&p.common, &|to| add(to, &names)).map_err(|e| {
        format!(
            "{e} (a pause for another reason is the GM's own stop, which make pool-resume ends)"
        )
    })?;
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

// `names` put at the front of `p`'s queue in the order given, no pause standing: what `make prioritize` says of each.
//
// # Errors
// A record that cannot be written, or a name `make prioritize` refuses.
fn put_first(
    p: &Pool,
    cwd: &Path,
    names: &[String],
    gm: &str,
    utc: &str,
) -> Result<String, String> {
    // marked before any is put: his own stand ahead of the rest, the last put first
    for n in names {
        pool_hold::named::set(&p.common, n, gm, utc)?;
    }
    // their go, a hold that waited for it ending here: `make prioritize` puts no task first while one stands
    let lifted = pool_hold::clear(&p.common, names, "make pool-start")?;
    if designated::read(&p.common).is_some() {
        taken_in(p, names, utc)?;
    }
    let mut out = String::new();
    if !lifted.is_empty() {
        out = format!(
            "pool-start: {} lifted from make pool-hold's hold\n",
            lifted.join(", ")
        );
    }
    for (key, task) in names.iter().rev().filter_map(|n| n.split_once(' ')) {
        let put = super::prioritize::run(cwd, (task, key, false), utc);
        if put.code != 0 {
            return Err(put.stderr.trim_end().to_owned());
        }
        out += &put.stdout;
    }
    log_in(
        &p.common,
        &serde_json::json!({"utc": utc, "event": "pool-start", "names": names, "gm": gm}),
    );
    let all = names.join(", ");
    Ok(out
        + &format!(
            "pool-start: no pause stands - at the front of the queue, in this order: {all}\n"
        ))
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
fn runner_leaves(common: &Path, lights: &Lights, name: &str) -> Option<&'static str> {
    let run = pool_hold::run::dispatching(common).filter(|_| tiers::run_dispatches(common));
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

// Why each of `names` cannot start now: the ranking of `clone` leaves it out, the runner's walk does, its brief would refuse it as built already,
// or every handout is refused for the clone itself. None of one that waits for a free builder alone.
#[must_use]
pub fn kept_back(clone: &Path, common: &Path, names: &[String]) -> Vec<Option<String>> {
    let r = policy::ranked(clone, "");
    let lights = Lights::at(clone, common, tiers::lights(common));
    let staged = karo_os::work_base::tiered(common);
    let mut specs = std::collections::BTreeMap::new();
    let mut built = |n: &String| {
        let (key, task) = n.split_once(' ')?;
        offered::built(clone, common, key, &[task.to_owned()], staged, &mut specs)
    };
    let every = karo_lane::clone_refused::standing(common).map(|r| r.take());
    let why = |n: &String| {
        let not = left_out(&r, n).map(|why| format!("not offered now: {why}"));
        let left =
            || runner_leaves(common, &lights, n).map(|why| format!("not started by this: {why}"));
        not.or_else(left)
            .or_else(|| built(n))
            .or_else(|| every.clone())
    };
    names.iter().map(why).collect()
}

// Each of `names` with whether the ranking offers it and the runner takes it, and why not.
fn said(p: &Pool, names: &[String]) -> String {
    let mut out = "pool-start: started under the weekly soft cap's pause, and nothing else but the lane's repairs (make pool-start CLEAR=1 takes them off, the pause's end does too):\n".to_owned();
    for (n, not) in names.iter().zip(kept_back(&p.clone, &p.common, names)) {
        let why = if mark(&p.clone, n) == Mark::Ticked {
            "done".to_owned()
        } else {
            not.unwrap_or_else(|| "the runner starts it as a tree is free".to_owned())
        };
        out += &format!("pool-start:   {n} - {why}\n");
    }
    super::super::held_off(p, names, &mut out);
    out
}

#[cfg(test)]
mod tests;

// A snapshot's checks run (step 3): the quick ones first (`order.rs`), all of them, and the ones that can compile after them, at once (`together.rs`).
//
// A quick check that fails is said at once, in a `failed` line, and the run ends once the quick ones are done, before anything compiles:
// the snapshot cannot be promoted, and the one builder it is given to (`whole.rs`) runs the rest.
//
// The checks left so are named on the `run` line (`unrun`) beside what ended it (`ended`), so nothing takes them for passed.

use std::path::Path;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::now_stamp;
use serde_json::{json, Value};

use super::asked::{self, Answer};
use super::{line, minutes_since, order, timed, together, untested, Tier, REPORTED};

// A snapshot about to be checked.
pub(super) struct At<'a> {
    pub id: &'a str,
    pub s: &'a str,
    pub d: &'a str,
    pub tree: &'a Path,
    pub attempt: &'a Path,
    // the commit its Rust tests are taken from in place of `develop` (`untested.rs`)
    pub since: Option<&'a str>,
    // when the snapshot was taken up, by the tier's clock
    pub began: f64,
}

// What a snapshot's checks came to.
#[derive(Default)]
pub(super) struct Ran {
    // the first red check's exit, 0 for none
    pub code: i32,
    pub red: Vec<String>,
    pub reported: Vec<String>,
    // each check's entry on the `run` line, in the order they ran
    pub checks: Vec<Value>,
    // what ended the run before its last check, and the checks so left, a reported one not among them
    pub ended: Option<Vec<String>>,
    pub unrun: Vec<String>,
    // when its own last check ended, where a wait for `develop`'s answers came after it: the events log is read up to here
    pub until: Option<String>,
    // the tier's clock as the last check ended, before the wait for `develop`'s answers
    pub over: Option<f64>,
    // what `develop` answered beside the run (`asked.rs`)
    pub asked: Vec<Answer>,
}

impl Ran {
    // The snapshot held by the runner's own questions (`questions.rs`), red in `held`: no check is run.
    pub(super) fn held(t: &Tier, held: &[String]) -> Self {
        Self {
            code: 1,
            red: held.to_vec(),
            ended: Some(held.to_vec()),
            unrun: judged(t.checks),
            ..Self::default()
        }
    }

    // Keeps what `target` came to on the snapshot: its exit where it is red, a reported check's left out.
    fn keep(&mut self, target: &str, (exit, said): (i32, Value)) -> Option<i32> {
        self.checks.push(said);
        if exit == 0 {
            return None;
        }
        if REPORTED.contains(&target) {
            self.reported.push(target.to_owned());
            return None;
        }
        self.red.push(target.to_owned());
        if self.code == 0 {
            self.code = exit;
        }
        Some(exit)
    }
}

// `checks` without the reported ones, whose red holds no snapshot.
fn judged(checks: &[String]) -> Vec<String> {
    let judged = checks.iter().filter(|c| !REPORTED.contains(&c.as_str()));
    judged.cloned().collect()
}

// The snapshot's checks run.
//
// # Errors
//
// A line that could not be written.
// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first
pub(super) fn checks(t: &Tier, at: &At) -> Result<Ran, String> {
    let order = order::of(t, at.tree, t.checks);
    let words = |target: &String| untested::words(target, at.since);
    let mut ran = Ran::default();
    for target in &order.quick {
        let came = timed(t, at.tree, &words(target), at.attempt);
        if let Some(code) = ran.keep(target, came) {
            line(
                t.common,
                "failed",
                &json!({"id": at.id, "snapshot": at.s, "check": target, "code": code,
                        "minutes": minutes_since(t, at.began), "attempt": at.attempt.to_string_lossy()}),
            )?;
        }
    }
    if !ran.red.is_empty() {
        ran.ended = Some(ran.red.clone());
        ran.unrun = judged(&order.slow);
        return Ok(ran);
    }
    let run = || {
        let slow: Vec<String> = order.slow.iter().map(words).collect();
        let came = together::run(t, at.tree, &slow, at.attempt);
        for (target, came) in order.slow.iter().zip(came) {
            ran.keep(target, came);
        }
        (now_stamp(SystemTime::now()), (t.now)())
    };
    let ((until, over), asked) = asked::beside(t, at, run)?;
    (ran.until, ran.over, ran.asked) = (Some(until), Some(over), asked);
    Ok(ran)
}

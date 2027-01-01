// The seconds past which each hook is slow: by its own expected time, as `make step-times` holds it to (`.settings/step-estimates.json`, the
// `hook:` rows). One figure for all of them let a hook of a hundredth of a second take three and be in time (S3470).
//
// An event with an estimate (`hook:Stop`) is judged as a whole by it, a guard by the guard's. What has none goes by the flat figure.
//
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said

use std::collections::BTreeMap;
use std::path::Path;

use karo_gate_step_times::steps::settings::{estimates, Estimate, Settings};

use super::{Run, OUTSIDE, PROMPT_S};

// GUESS: how many times its expected time makes a hook slow, as of a step (`above` in `.settings/step-times.json`) and of a guard suite (535 FR-007).
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
const TIMES: f64 = 3.0;
// GUESS: the seconds over its expected time that it must take as well, so that a few tenths are not called slow. Guards of a call that took
// under a second leave no row, so a lower figure would see no more.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
const GAP_S: f64 = 1.0;
// GUESS: how many times its expected time one prompt takes to be said at once: 7 s for the 0.7 of today. Of 4,372 prompts of the three
// days to 2027-01-01 one took as long, 8.3 s.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
const FELT_TIMES: f64 = 10.0;

// The seconds past which a hook with no estimate is slow, and the expected seconds of each that has one: a guard or an event, by its name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bars {
    pub flat: f64,
    pub own: BTreeMap<String, f64>,
}

impl Bars {
    // The bars by the estimates of `tree`; where they cannot be read, the flat one for every hook, which [`super::tally`] counts.
    #[must_use]
    pub fn read(tree: &Path, flat: f64) -> Self {
        let held = Settings::read(tree).map(|set| {
            let (all, _) = estimates(tree, &set);
            let own = |(step, e): (&String, &Estimate)| top(&set, step, e);
            all.iter().filter_map(own).collect()
        });
        Self {
            flat,
            own: held.unwrap_or_default(),
        }
    }

    // The bar of the hook that `step`, its name or that of a part of it, is of.
    fn of(&self, step: &str) -> Option<f64> {
        let own = self.own.get(step.split('/').next()?)?;
        Some((own * TIMES).max(own + GAP_S))
    }

    // `r` where it was slow, with the bar that it was past: the whole past its event's, or else the slowest of the guards past their own, with
    // that guard's seconds alone.
    #[must_use]
    pub(super) fn slow(&self, r: Run) -> Option<Run> {
        let event = r.on.split(' ').next().unwrap_or_default();
        // another program's hook has no part in what ours are expected to take
        let ours = r.counted == r.on || r.step == OUTSIDE;
        let whole = self.of(event).filter(|_| ours).unwrap_or(self.flat);
        if r.secs > whole {
            let own = self.own.get(event).filter(|_| ours);
            let felt = own.map_or(PROMPT_S, |own| own * FELT_TIMES);
            let felt = event == "UserPromptSubmit" && r.secs >= felt;
            return Some(Run {
                bar: whole,
                felt,
                ..r
            });
        }
        let past = |(step, secs): &(String, f64)| Some((step.clone(), *secs, self.of(step)?));
        let past = r.guards.iter().filter_map(past).filter(|g| g.1 > g.2);
        let (step, secs, bar) = past.max_by(|a, b| a.1.total_cmp(&b.1))?;
        Some(Run {
            step,
            secs,
            bar,
            ..r
        })
    }
}

// The hook whose estimate `step` is, with the top of its size in seconds; none for a step that is no hook.
fn top(set: &Settings, step: &str, e: &Estimate) -> Option<(String, f64)> {
    let hook = step.strip_prefix("hook:")?;
    Some((hook.to_owned(), set.sizes[e.size].1))
}

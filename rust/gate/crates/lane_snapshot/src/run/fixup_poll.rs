// What the step does with an open batch that awaits its fix-up: the order of the calls is decided by [`next`], a function of their
// outcomes alone, so it is tested with no git and no `make`; [`act`] makes each call.

use std::collections::BTreeSet;

use serde_json::json;

use crate::log::{Batch, BatchState};
use crate::run::fixup::{head, stuck, unbriefed, waits, KIND};
use crate::run::seam::{drive, Action};
use crate::run::{again, orphan, Lane};

// The calls. The outcome of each is whether it did, or found, what its comment says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the end of an attempt that a killed runner left is written first (`orphan`)
    Adopt,
    // a head start, the lane's own lint fixes where they answer the whole repair, is kept back until the gate
    // is in, and then taken as the fix-up
    Held,
    // a fix-up whose brief the runner put off to the gate's end, and never wrote, is briefed now ([`unbriefed`])
    Brief,
    // the fix-up's commit is still waited for
    Waits,
    // the batch is ended, because main holds every change of it ([`stuck`])
    Supersede,
    // past the ceiling of the wait, the fix-up is asked for again
    Reowe,
    // the attempt is run; the batch reads `gating` from here
    Run,
}

// The next call after `outs`, or the end: whether the step's turn went to the batch. `fixing` is whether the batch awaits a fix-up.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "a decider `drive` calls, which hands every description by reference"
)]
pub(in crate::run) fn next(fixing: &bool, outs: &[(Do, bool)]) -> Action<Do, bool> {
    if !fixing {
        return Action::End(false);
    }
    let Some(last) = outs.last() else {
        return Action::Do(Do::Adopt);
    };
    match last {
        (Do::Adopt | Do::Supersede, true) | (Do::Run, _) => Action::End(true),
        (Do::Adopt, false) => Action::Do(Do::Held),
        (Do::Reowe, _) => Action::End(false),
        (Do::Held, false) => Action::Do(Do::Brief),
        (Do::Held, true) | (Do::Brief, _) => Action::Do(Do::Waits),
        (Do::Waits, true) => Action::Do(Do::Supersede),
        (Do::Waits, false) => Action::Do(Do::Run),
        (Do::Supersede, false) => Action::Do(Do::Reowe),
    }
}

// The open batch `b` asked, under the step's lock of the lane's tree: where it awaits its fix-up and the commit has arrived, its
// changes are run as its next attempt with the commit on top. True where that ran, where the end of a killed runner's attempt was
// written, or where every change is on `origin/main` already and the batch was ended as superseded.
//
// # Errors
//
// The run's own.
pub(in crate::run) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    drive(&(b.state == BatchState::Fixing), next, |a| {
        Ok((a, act(l, b, a)?))
    })
}

// One call over the batch `b`.
fn act(l: &Lane, b: &Batch, a: Do) -> Result<bool, String> {
    match a {
        Do::Adopt => orphan::adopt(l, b, std::process::id()),
        Do::Held => head::held(l, b),
        Do::Brief => unbriefed::brief(l, b),
        Do::Waits => Ok(waits(l, b)),
        Do::Supersede => stuck::superseded(l, b),
        Do::Reowe => stuck::reowe(l, b).map(|()| true),
        Do::Run => {
            l.append("taken", &json!({"batch": b.id, "why": KIND}))?;
            let left = crate::left::remaining(b, &BTreeSet::new());
            again(l, b, &left).map(|()| true)
        }
    }
}

#[cfg(test)]
mod tests;

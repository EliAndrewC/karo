// Reads an attempt's gate as it runs. Lint and format answer within a gate's first moments and its slowest phase takes minutes, so
// a batch's fix-up builder that is asked for only at the gate's end starts minutes after its work was known.
//
// While the gate runs ([`wait`]) the attempt is read every [`EVERY_S`] seconds (or the environment's [`KNOB`]): its output so far,
// and the red Phase lines that the gate's units have written to the event log since it began, the same record that
// [`crate::attribute::reds`] reads at its end. The fix-up is owed at once ([`super::fixup::early`]) at the first red that one pass
// fixes ([`step::owing`]): a crate's red `lint` or `format` line, or a file the cover step lists, placed on a change of the set. A
// first-pass row and an over-long guard message do not count, since the attempt's end routes those by rules of their own. No halving
// may be under way, and the batch's one fix-up must not have been asked for yet. The fix-up gets its ref, its one repair entry, a
// `fixup` line marked early and one `owed` line, while the tests still run.
//
// At `lane-dispatch` `session` that line lets the session brief a builder. At `runner` the runner starts the builder itself, once
// the lint head start, made in a tree of its own, leaves something red (`fixup::head::beside`). A head start that would answer the
// repair whole starts no builder yet: it is taken up at the gate's end. Owing the
// fix-up does not stop the gate, and the fix-up's commit is taken only at a later step
// (`rust/gate/crates/lane_snapshot/src/run/fixup_poll.rs`), so the batch's next attempt waits for both.
//
// At the attempt's end the fix-up already owed answers the attempt, whatever else it shows (`fixup::owed`, `read_refusal`). A red
// of another kind is not ejected first, as it would be were the reds all read at the end: the builder is already at work on the
// batch as carried, and an ejection would leave its commit on a base that is gone. The next attempt reads that red again, at the
// cost of one more gate, the algorithmically easier route.
//
// Once the fix-up is owed the reading goes on, and is made once more at the gate's end ([`later`]). Each red that the repair lacks
// and one pass fixes - another crate's lint, or the cover step's files, which always come after lint - is added to the same repair
// entry in place, so that the builder at work mends it in the same pass. Left out, it would meet the next attempt with the fix-up
// spent, and be ejected or halved.
//
// Reds that come together get one wake. One shared crate's error turns every crate built on it red, a crate a reading, and each
// would wake the coordinating session by itself. So a later reading amends the repair at once, for a builder that reads the entry
// meanwhile, but holds the wake ([`Held`]) until no red has been added for [`WAKE_S`] seconds (or the environment's
// [`WAKE_KNOB`]), or until the gate's end; it then names every red held. Where every red crate of the repair builds on one of
// them, the wake names that one as the likely root ([`root::of`]).

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant, SystemTime};

use super::seam::drive;
use super::{change_of, fixup, HandIn, Lane};
use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_text::layout::log_path_in;

mod root;
mod step;
use crate::attribute::{self, Change, Red};
use crate::log;
use crate::place::Place;
use step::{Desc, Do, Held, Outcome, What};

// The environment's knob for the seconds between two readings of a running gate.
pub const KNOB: &str = "KARO_LANE_STREAM_S";
// Its default, a guess: lint and format answer in seconds, and a reading costs one read of the attempt and one of the feature's
// event log.
pub const EVERY_S: f64 = 5.0;
// The environment's knob for the seconds that a later red's wake is held for another red to join it.
pub const WAKE_KNOB: &str = "KARO_APPEND_WAKE_S";
// Its default, a guess (`docs/process/audits/lane-append-wake.md`): the sixteen wakes that one shared crate's error gave came 5 to
// 70 s apart, so 90 s holds such a run as one. The cost is up to that long before a builder at work hears of the first red held.
pub const WAKE_S: f64 = 90.0;
// How often the running `make` is asked whether it ended. The attempt's end is read at most this late.
const TICK: Duration = Duration::from_millis(100);

// The attempt being watched: batch `id`'s attempt `n` of `todo` in `tree`, its output in the file `attempt`, begun at `t0` (the
// event log's stamp), its Phase lines filed under `spec`. `mixed` says that the set is of several features.
pub struct Watch<'a> {
    pub id: &'a str,
    pub tree: &'a Path,
    pub todo: &'a [&'a HandIn],
    pub n: usize,
    pub halving: bool,
    pub attempt: &'a Path,
    pub t0: &'a str,
    pub spec: &'a str,
    pub mixed: bool,
}

// The seconds that the environment's `knob` gives, or `default` where it gives no number of 0 or more.
fn seconds(l: &Lane, knob: &str, default: f64) -> f64 {
    let value = (l.env)(knob).and_then(|v| v.trim().parse::<f64>().ok());
    value
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(default)
}

// Waits for `child`, the attempt's `make`, and reads the attempt as it runs: its exit status. The order is the decider's
// ([`step::next`]) and the calls are [`act`]'s.
//
// # Errors
//
// The error of the wait on the gate.
pub fn wait(l: &Lane, w: &Watch, mut child: Child) -> std::io::Result<ExitStatus> {
    let began = Instant::now();
    drive(&described(l, w), step::next, |a| {
        let what = act(l, w, (&mut child, began), a)?;
        let at = began.elapsed().as_secs_f64();
        Ok(Outcome { at, what })
    })
    .map_err(std::io::Error::other)?;
    // it has been reaped already, and this gives its status again
    child.wait()
}

// The reader: what the decider reads before the gate is waited on ([`Desc`]).
fn described(l: &Lane, w: &Watch) -> Desc {
    Desc {
        every: seconds(l, KNOB, EVERY_S),
        hold: seconds(l, WAKE_KNOB, WAKE_S),
        reads: !w.halving && !fixup::Fix::read(l, w.id).spent,
    }
}

// The actor: the one call `a` over the gate `child`, on a clock that was 0 at `began`. A line that could not be written is an
// outcome, for the decider to read; only a failed wait on the gate is an error.
fn act(l: &Lane, w: &Watch, (child, began): (&mut Child, Instant), a: Do) -> Result<What, String> {
    Ok(match a {
        Do::Watch(until) => watched(child, began, until, TICK)?,
        Do::Say(held) => What::Said(say(l, w, &held).is_ok()),
        Do::Early => early(l, w).map_or(What::Failed, What::Owed),
        Do::Later => later(l, w).map_or(What::Failed, |(r, added)| What::Added(r, added)),
    })
}

// The words of a failed wait on the gate.
#[expect(
    clippy::needless_pass_by_value,
    reason = "`map_err` hands the error over whole"
)]
fn words(e: std::io::Error) -> String {
    e.to_string()
}

// Waits on the gate `child` until it ends or the clock begun at `began` reads `until`, asking it every `tick`.
fn watched(child: &mut Child, began: Instant, until: f64, tick: Duration) -> Result<What, String> {
    loop {
        if child.try_wait().map_err(words)?.is_some() {
            return Ok(What::Ended);
        }
        std::thread::sleep(tick);
        if began.elapsed().as_secs_f64() >= until {
            return Ok(What::Due);
        }
    }
}

// Says the wake `held` as one `owed` line (`fixup::wake`), with the likely root of the entry's red crates in the watched tree.
fn say(l: &Lane, w: &Watch, held: &Held) -> Result<(), String> {
    let units = fixup::units_of(&fixup::entry_of(l, &held.repair));
    let root = root::of(w.tree, &units);
    fixup::wake(
        l,
        w.id,
        &held.repair,
        (&held.units, held.how),
        root.as_deref(),
    )
}

// The text of every red step of `make static` so far ([`attribute::static_reds`]; `scripts/gates/static-run.sh` writes one line a
// step as it ends): the step's kept log under the common git directory `common`, or its first findings where that cannot be read.
// It is read beside the attempt's output, because `make done` can keep static's output back until the tests end, and the files of
// a red cover step would then reach the attempt's file only at the end.
#[must_use]
pub fn steps(
    common: &Path,
    events: &[serde_json::Value],
    span: (&str, &str),
    place: &Place,
) -> String {
    let mut text = String::new();
    for (log, findings) in attribute::static_reds(events, span, place) {
        let kept = (!log.is_empty())
            .then(|| std::fs::read_to_string(common.join(&log)).ok())
            .flatten();
        text.push('\n');
        text.push_str(&kept.unwrap_or_else(|| findings.join("\n")));
    }
    text
}

// The red hook suites of attempt `n` of batch `id` since `t0`, a line each, worded as `make hooks-test` names them at its end.
// They are read from the file that each red suite adds itself to as it ends (`red_at_attempt` in `tests/hooks/hookrun.sh`), so a
// run killed before its summary still names them. A gate beside the review shares its number with the next attempt, so a suite
// whose kept log was stamped before `t0` is the other gate's.
#[must_use]
pub fn hook_reds(common: &Path, (id, n): (&str, usize), t0: &str) -> String {
    let file = common.join("hooks-test/reds").join(format!("{id}-{n}"));
    let since: String = t0.chars().filter(|c| !matches!(c, '-' | ':')).collect();
    let since = since.trim_end_matches('Z');
    let mut text = String::new();
    for line in std::fs::read_to_string(file).unwrap_or_default().lines() {
        let Some((job, log)) = line.split_once(' ') else {
            continue;
        };
        let stamp = log.rsplit('/').next().unwrap_or_default();
        if stamp >= since {
            let log = common.join(log);
            let _ = write!(
                text,
                "\nHOOK TESTS FAILED: {job} (whole log kept: {})\n",
                log.display()
            );
        }
    }
    text
}

// The attempt's reds so far, the changes of its set, and the text they were read from.
fn so_far(l: &Lane, w: &Watch) -> (Vec<Red>, Vec<Change>, String) {
    let output = std::fs::read_to_string(w.attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(w.tree, w.spec, l.env));
    let now = now_stamp(SystemTime::now());
    let place = Place::read(w.tree, &events);
    let output = output
        + &steps(l.common, &events, (w.t0, &now), &place)
        + &hook_reds(l.common, (w.id, w.n), w.t0);
    let changes: Vec<Change> = w
        .todo
        .iter()
        .map(|h| change_of(w.tree, h, w.mixed))
        .collect();
    (
        attribute::reds(&events, (w.t0, &now), &place, &output),
        changes,
        output,
    )
}

// One reading of the running attempt: true where it owed the fix-up.
fn early(l: &Lane, w: &Watch) -> Result<bool, String> {
    // what is red with the external drive gone is no change's, and the attempt is run again (`Stop::Drive`)
    if crate::drive::away(w.tree) {
        return Ok(false);
    }
    let (reds, changes, _) = so_far(l, w);
    // the reds so far, as the lint head start reads them. Where the runner starts the builder it is made now, since the builder
    // then starts at this red with the head start made first
    let lint = fixup::head::of(&reds);
    let units = step::owing(&reds, &changes);
    if units.is_empty() {
        return Ok(false);
    }
    let at = w.attempt.to_string_lossy();
    let side = karo_lane::tiers::runner_dispatches(l.common);
    fixup::early(
        l,
        (w.id, w.tree),
        w.todo,
        w.n,
        &units,
        (&at, w.t0, side.then_some(&lint)),
    )?;
    Ok(true)
}

// A later reading of an attempt whose fix-up is owed. Every red that one pass fixes and the repair lacks is amended into it
// (`fixup::amend`), whether or not the record places it, since the fix-up answers each wherever it is placed. Gives the repair's
// id and the units added ([`step::joining`]), whose wake [`Held`] says.
fn later(l: &Lane, w: &Watch) -> Result<(String, Vec<String>), String> {
    let at = w.attempt.to_string_lossy();
    let (reds, _, output) = so_far(l, w);
    let units = step::joining(&reds, &output);
    // only where this attempt's own early fix-up is owed and there is a red to add
    let asked = fixup::early_at(l.common, w.id, w.n, &at).filter(|_| !units.is_empty());
    asked.map_or(Ok((String::new(), Vec::new())), |asked| {
        let r = asked["repair"].as_str().unwrap_or_default().to_owned();
        fixup::amend(l, &asked, &units).map(|added| (r, added))
    })
}

#[cfg(test)]
mod tests;

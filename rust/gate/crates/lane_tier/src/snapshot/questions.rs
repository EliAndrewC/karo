// What the runner itself asks of a snapshot (step 3a), before any check: whether it uses a task id twice, whether it reverts a hand-in
// that `develop` holds (`reverts.rs`), whether it closes a feature with work owed (`closes.rs`).
//
// Each is read from git in seconds. Each is asked against `develop`, which so cannot have the fault itself, and each is put right by a
// builder, never by an ejection. So one that finds something ends the run, and the snapshot is given to the one builder of a red
// (`whole.rs`). All three are asked, so that one run names all it is held for.

use std::path::Path;

use super::{append_to, closes, reverts, REVERTS};
use crate::tier::{CLOSES, TAKEN};

// What the three questions found.
pub(crate) struct Found {
    taken: Vec<String>,
    reverts: reverts::Reading,
    closing: Vec<String>,
}

// The questions asked of the snapshot `s` over `develop` `d`, its chain `changes`, in `tree`; what each found is put in `attempt`.
//
// # Errors
//
// Task lines that could not be read, or an attempt file that could not be written.
// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first
pub(crate) fn ask(
    tree: &Path,
    attempt: &Path,
    (s, d): (&str, &str),
    changes: &[String],
) -> Result<Found, String> {
    // a task id on a second task line that `develop` did not have holds the snapshot red
    let taken = karo_gate_land_base::taken_ids::introduced(tree, d, s)?;
    if !taken.is_empty() {
        append_to(attempt, &format!("== {TAKEN} ==\n{}\n", taken.join("\n")))?;
    }
    // a lane eject still reverting a hand-in develop holds is held as a taken id is
    let reverts = reverts::standing(tree, d, s, changes);
    // an eject that a later repair of its task cancels: its net change against develop, as information alone
    if !reverts.repaired.is_empty() {
        let repaired = reverts.repaired.join("\n");
        let text = format!("== {REVERTS}: cancelled by a repair (information) ==\n{repaired}\n");
        append_to(attempt, &text)?;
    }
    if !reverts.held.is_empty() {
        let held = reverts.held.join("\n");
        append_to(attempt, &format!("== {REVERTS} ==\n{held}\n"))?;
    }
    // a feature closed without what closing owes, held the same way
    let closing = closes::owing(tree, d, s, changes);
    if !closing.is_empty() {
        closes::noted(attempt, &closing)?;
    }
    Ok(Found {
        taken,
        reverts,
        closing,
    })
}

impl Found {
    // What the snapshot is red in by them, as its `run` line names it; empty where they found nothing.
    pub(crate) fn red(&self) -> Vec<String> {
        [
            (TAKEN, self.taken.is_empty()),
            (REVERTS, self.reverts.held.is_empty()),
            (CLOSES, self.closing.is_empty()),
        ]
        .into_iter()
        .filter(|(_, clear)| !clear)
        .map(|(name, _)| name.to_owned())
        .collect()
    }

    // Each thing found, in words.
    pub(crate) fn said(&self) -> Vec<String> {
        [&self.taken, &self.reverts.held, &self.closing]
            .into_iter()
            .flatten()
            .cloned()
            .collect()
    }
}

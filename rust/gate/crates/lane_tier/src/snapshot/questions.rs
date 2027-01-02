// What the runner itself asks of a snapshot (step 3a), before any check: whether it uses a task id twice, whether it reverts a hand-in
// that `develop` holds (`reverts.rs`), whether it closes a feature with work owed (`closes.rs`), whether it changes code that nothing would
// test, by the project's `build.toml` ([`untested`]), whether it lacks code that `develop` holds, which `staging` could not take in
// (`develop_held.rs`), and, where the setting `line-bar-at` asks it here, whether it leaves a source file past the line bar.
//
// Each is read from git in seconds. Each is asked against `develop`, which so cannot have the fault itself, and each is put right by a
// builder, never by an ejection. So one that finds something ends the run, and the snapshot is given to the one builder of a red
// (`whole.rs`). All are asked, so that one run names all it is held for.

use std::path::Path;

use karo_gate_land_base::branches::short;
use karo_gate_land_filing::fast_track::lacks_code;
use karo_gate_land_filing::file_staged::scale;
use karo_project::build::{self, Build};

use super::{append_to, closes, reverts, REVERTS};
use crate::git::git;
use crate::tier::{CLOSES, LACKS, LONG, TAKEN, UNTESTED};

// What the questions found.
pub(crate) struct Found {
    taken: Vec<String>,
    reverts: reverts::Reading,
    closing: Vec<String>,
    untested: Vec<String>,
    lacks: Vec<String>,
    long: Vec<String>,
}

// Why the files that `s` changes over `d` may not pass as tested: one of a kind the project's `build.toml` does not know, or code in no package
// of it. A project with no such file, or a broken one, is asked nothing here: its tests are then run as the Rust runner's, which refuses.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.untested_code_refused
fn untested(tree: &Path, s: &str, d: &str) -> Option<String> {
    let build = Build::at(tree).ok()?;
    let changed = git(tree, &["diff", "--name-only", "-z", d, s])?;
    let paths = changed.split('\0').filter(|p| !p.is_empty());
    build::refused(tree, paths, |p| build.tests_code(tree, p))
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
    let untested: Vec<String> = untested(tree, s, d).into_iter().collect();
    if !untested.is_empty() {
        let why = untested.join("\n");
        append_to(attempt, &format!("== {UNTESTED} ==\n{why}\n"))?;
    }
    // without a mend `develop` holds, the snapshot is red again on what was mended, and its green could not be promoted
    let mut lacks = Vec::new();
    if lacks_code(tree, s, d)? {
        lacks.push(format!("the snapshot lacks code that develop {} holds, and staging could not take it in: the two do not merge clean - merge develop into the tree by hand", short(d)));
        append_to(attempt, &format!("== {LACKS} ==\n{}\n", lacks[0]))?;
    }
    // PROCESS: FILE_LINE_CAP.place_is_a_setting
    let long = scale::over(tree, d, scale::PROMOTION);
    if !long.is_empty() {
        append_to(attempt, &format!("== {LONG} ==\n{}\n", long.join("\n")))?;
    }
    Ok(Found {
        taken,
        reverts,
        closing,
        untested,
        lacks,
        long,
    })
}

impl Found {
    // What the snapshot is red in by them, as its `run` line names it; empty where they found nothing.
    pub(crate) fn red(&self) -> Vec<String> {
        [
            (TAKEN, self.taken.is_empty()),
            (REVERTS, self.reverts.held.is_empty()),
            (CLOSES, self.closing.is_empty()),
            (UNTESTED, self.untested.is_empty()),
            (LACKS, self.lacks.is_empty()),
            (LONG, self.long.is_empty()),
        ]
        .into_iter()
        .filter(|(_, clear)| !clear)
        .map(|(name, _)| name.to_owned())
        .collect()
    }

    // Each thing found, in words.
    pub(crate) fn said(&self) -> Vec<String> {
        [
            &self.taken,
            &self.reverts.held,
            &self.closing,
            &self.untested,
            &self.lacks,
            &self.long,
        ]
        .into_iter()
        .flatten()
        .cloned()
        .collect()
    }
}

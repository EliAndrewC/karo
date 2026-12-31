// A measurement's record at its hand-in.

use karo_gate_plan::plan::read_by_another;
use karo_text::measurements::{self, PLACES};

use super::{must, Asked};

// A measurement hands in its record, beside its plan section: its hand-in is refused where the work, staged against `base`, holds
// no saved measurement (`karo_text::measurements`, the places the brief's STOP POINT names), or one that nobody but its writer has read
// where that is owed (`read_by_another.rs`).
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.analysis_read_by_another
pub(super) fn record_refusal(asked: &Asked) -> Option<String> {
    // the lane briefs most measurements as a `fix`: 73 of 78 (2026-12-30), so the reading goes by the task's own file as well
    let briefed = asked.kind == "measurement";
    let dir = karo_gate_task_base::place::spec_dir(asked.tree, asked.feature)?;
    let read = read_by_another::owing(&dir, asked.tasks, briefed);
    if !briefed && read.is_none() {
        return None;
    }
    let staged = match must(
        asked.tree,
        &["diff", "--cached", "--name-only", asked.base, "--"],
    ) {
        Ok(staged) => staged,
        Err(why) => {
            return Some(format!(
                "a measurement's record could not be looked for: {why}"
            ))
        }
    };
    // a decision's measuring at its trigger is saved by its moment, under `results/`, and not by its day
    let saved = |p: &&str| measurements::unit(p).is_some() || p.contains("/measurements/results/");
    let records: Vec<&str> = staged.lines().filter(saved).collect();
    if !briefed || !records.is_empty() {
        return read_by_another::refusal(asked.tree, &read?, &records);
    }
    Some(format!("a measurement hands in its record beside its plan section, and the work holds none in {PLACES} - write the record (its commands, figures and units) at <date>/<topic>/results.md there, in {}, then run make builder-done again", asked.tree.display()))
}

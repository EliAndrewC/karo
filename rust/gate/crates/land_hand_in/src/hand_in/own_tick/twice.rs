// A task id that a hand-in would put on a second task line of its feature, where its base had it on one: two writers took one id, each
// where the other's was not yet to be seen. And tasks that it would make wait on each other, none of which could then start; and a task's file
// in a form the tools at work do not read. All are asked after the ticks, of the tree the commit is made of.

use std::path::Path;

use karo_gate_land_base::{taken_ids, task_forms, wait_rounds};

use super::super::{must, staging};

// Everything in `tree` staged, and judged against the commit `base`.
//
// # Errors
// Each such id, round of waits and file with its fix, or a git call that failed.
// PROCESS: SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move
pub(super) fn refused(tree: &Path, base: &str) -> Result<(), String> {
    staging::all(tree)?;
    let now = must(tree, &["write-tree"])?;
    let mut found = taken_ids::introduced(tree, base, now.trim())?;
    let rounds = wait_rounds::introduced(tree, base, now.trim())?;
    let fix = |r: &String| {
        format!("{r}: none of them could start - take one wait out of its task's waits-on")
    };
    found.extend(rounds.iter().map(fix));
    let forms = task_forms::introduced(tree, base, now.trim())?;
    found.extend(task_forms::refusal(&forms));
    if found.is_empty() {
        return Ok(());
    }
    Err(found.join("\n"))
}

#[cfg(test)]
mod tests;

// WHAT A TASK TAKES FROM ITS FEATURE'S SHAPE, as it is filed: the field `shape` (`Overhaul, trials`) and the question that phase puts to its
// tasks, after those of the task's types. `SHAPE=<phase>` names another phase of the shape, since a plan's tasks are filed together at the
// start and most belong to a later one; `SHAPE=no:"<why>"` says the task has nothing to do with the shape.
//
// A standalone task, and one of a feature with no shape, gets nothing and is told nothing, but for the filing that gives such a feature its
// tenth task ([`told`]): that many are often one change made many times over, and nobody has said so. No other filing pays for that.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase

use std::path::Path;

use karo_gate_plan::plan::questions::shape::added;
use karo_records::features::shape::{names, of, Now, LINE};

use super::{one_line, speed_up};
use crate::tick::Env;

// The field.
pub(super) const FIELD: &str = "shape";

// The task of a feature by which it is asked about a shape: the GM's session's own example, a GUESS.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase
const REMINDED_AT: usize = 10;

// What a filing takes: the field's value, the questions' block with `{T}` for the id, and the list that block is of; "" for none.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Taken {
    pub(super) field: String,
    pub(super) block: String,
    pub(super) list: &'static str,
}

// What a filing in the feature at `d` takes, none for a standalone task.
//
// # Errors
// Why it is refused: a `SHAPE=` that is no phase of the feature's shape, or given where there is none; or a spec or a page that does not read.
pub(super) fn asked(root: &Path, d: Option<&Path>, env: Env) -> Result<Taken, String> {
    let given = one_line(env("TASK_SHAPE").unwrap_or_default().trim()).into_owned();
    let Some(now) = d.map_or(Ok(None), of)? else {
        if given.is_empty() {
            return Ok(Taken::default());
        }
        return Err(
            "SHAPE= names a phase of the feature's shape, and this task is of none: leave it out"
                .to_owned(),
        );
    };
    if speed_up::said_no(&given) {
        return Ok(Taken {
            field: given,
            ..Taken::default()
        });
    }
    let phases = now.shape.phases;
    let at = phases.iter().position(|p| p.eq_ignore_ascii_case(&given));
    let now = match at {
        Some(at) => Now { at, ..now },
        None if given.is_empty() => now,
        None => {
            let phases = phases
                .iter()
                .map(|p| format!("{p} or "))
                .collect::<String>();
            return Err(format!("SHAPE={given}: the feature is {}: give {phases}no:\"<why it has nothing to do with the shape>\"", now.told()));
        }
    };
    let block = added(root, now)?;
    Ok(Taken {
        field: now.told(),
        list: if block.is_some() { now.shape.name } else { "" },
        block: block.unwrap_or_default(),
    })
}

// What is said as the feature `name` at `d` comes to hold `held` tasks: "" but at the tenth of one that has no shape.
pub(super) fn told(d: &Path, held: usize) -> String {
    if held != REMINDED_AT || !matches!(of(d), Ok(None)) {
        return String::new();
    }
    format!("task-add: this feature now holds {held} tasks and has no shape. Is it one change made many times over (an overhaul), or a new way in place of an old one (a changeover)? Then name it on its spec's `{LINE}` line ({}; docs/process/question-lists/shapes.md): it is proven on one piece before the rest, and may need far fewer tasks\n", names())
}

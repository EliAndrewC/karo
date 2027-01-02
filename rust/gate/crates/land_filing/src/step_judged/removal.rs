// THE TASK THAT TAKES A REFUSED STEP OUT, PUT NEXT. A step that its reader refused runs in every builder until some task removes it, so the task
// its row names goes to the head of the priority's list as the verdict is filed. On 2026-12-28 readers refused 27 standing steps, and the tasks
// that remove them stood behind speed-ups of steps all morning.
//
// Ahead of it go only the GM's own names, and the removals on the list whose refused rows take more minutes a day: the list's own order
// ([`karo_gate_task_brief::pool_hold::run::order`]), kept at every later write of it.
// PROCESS: BUILDER_STEP_WEIGHED.refused_taken_out_next

use std::path::Path;

use karo_gate_task_brief::pool_hold::run::order::listed;
use karo_gate_task_brief::pool_hold::run::prioritize;
use karo_lane::pool_hold::{named, run};
use serde_json::Value;

// The task that the refused row of `step` in the list `text` names, put on the priority's list of `tree`'s clone at `utc`; what was done, in words.
pub(super) fn placed(tree: &Path, text: &str, step: &str, utc: &str) -> String {
    let whole: Value = serde_json::from_str(text).unwrap_or_default();
    let rows = whole["steps"].as_array().cloned().unwrap_or_default();
    let row = rows.iter().find(|r| r["step"] == step);
    let Some(id) = row.and_then(|r| r["task"].as_str()) else {
        return "; its row names no task, so nothing is put first: file the task that takes the step out, name it in the row's \"task\", and run this again".to_owned();
    };
    let name = listed(id);
    let common = karo_gate_core::codeid::common_git_dir(tree).unwrap_or_default();
    let list = || {
        let stands = || run::Run {
            priority: run::standing_priority(&common),
            ..run::Run::default()
        };
        run::worked(&common).unwrap_or_else(stands).priority
    };
    let marked = named::read(&common).iter().any(|n| n.name == name);
    if marked && list().contains(&name) {
        return format!("; {name}, which takes it out, is on the list on the GM's word already");
    }
    let (feature, task) = name.split_once(' ').unwrap_or(("", &name));
    let put = prioritize::run(tree, (task, feature, false), utc);
    if put.code != 0 {
        return format!("; {name}, which its row names, was not put first ({}): name the open task that takes the step out in the row's \"task\", and run this again", put.stderr.trim());
    }
    let at = list().iter().position(|n| *n == name).map_or(0, |i| i + 1);
    format!("; {name}, which takes it out, stands at place {at} of the priority's list")
}

#[cfg(test)]
mod tests;

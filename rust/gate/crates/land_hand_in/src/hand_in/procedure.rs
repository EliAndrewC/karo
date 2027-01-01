// What a hand-in asks of a task whose procedure replaces the plan review. It has no section, and its close-out comes after the hand-in,
// so its box waits for the close-out's record (`own_tick.rs`).

use std::path::Path;

use karo_gate_task_tick::tick::spec_dir;

// Why each task of `tasks` whose procedure replaces the plan review is held for its question lists: its own tick, which asks every
// other task, comes after its close-out, when its builder is gone.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked
pub(super) fn unanswered(tree: &Path, feature: &str, tasks: &[String]) -> Vec<String> {
    let ours = tasks.iter().filter_map(|task| {
        let (feature, id) = karo_text::names::own(feature, task);
        let dir = spec_dir(tree, feature)?;
        karo_gate_plan::plan::replaces_plan_review(&dir, id)
            .then(|| karo_gate_plan::plan::questions::refusal(&dir, id, None, true))?
    });
    ours.collect()
}

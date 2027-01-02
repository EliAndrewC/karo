// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.research_on_login`
// A RESEARCH TASK IS STARTED ON NO API KEY. Research is a task whose own work searches for sources (its `research:` field names
// `sources`) or works the research record (the kind tag `docs/map`). Under a list that names one, a builder is briefed on it as on any
// other task, so the start asks here once its account is chosen, before its brief takes a tree.
//
// - The key may come from the setting or from the runner's own environment, which a start on the login passes through: both refuse it.
// - The refusal is of the task alone (`karo_lane_facts::builder_brief::of_its_task`), so the next pick starts, and it clears once builders
//   start on the login.
// - A lane repair of a research task's hand-in mends a red check and is no research.
// - The page sessions are the map project's own, and their runner keeps them off a key itself.

use std::path::Path;

use karo_lane::pool_hold::category;
use karo_lane_facts::builder_brief::NO_KEY;
use karo_queue::builder_queue::light;
use karo_records::features::open_work::{OpenWork, SOURCES};

use super::{Chosen, KEY_VAR};

// Whether the open task `w` is research.
fn is(w: &OpenWork) -> bool {
    w.kind == light::RESEARCH || w.research.iter().any(|r| r == SOURCES)
}

// Why the run list's `name` is not started on the account `on` by a runner of the environment `env`; none where it may be.
#[must_use]
pub fn refused(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    on: &Chosen,
    name: &str,
) -> Option<String> {
    let (key, clears) = if on.keyed() {
        let clears = format!(
            "start it on the login: make builders-start TASKS=\"{name}\" ACCOUNT={} REASON=",
            karo_lane::tiers::INHERIT
        );
        (on.said(), clears)
    } else {
        env(KEY_VAR).filter(|k| !k.is_empty())?;
        let clears = format!("start the runner with no {KEY_VAR} set");
        (format!("the {KEY_VAR} of the runner's environment"), clears)
    };
    // a repair's name holds no feature and ids alone
    let (feature, ids) = name.split_once(' ').filter(|(_, ids)| !ids.contains(' '))?;
    let open = category::open_tasks(common);
    let found = ids.split(',').find_map(|id| {
        let (feature, id) = karo_text::names::own(feature, id);
        let task = format!("{feature} {id}");
        open.iter().find(|w| w.name == task && is(w))
    })?;
    Some(format!(
        "{} {NO_KEY}, and it would start on {key} - {clears}",
        found.name
    ))
}

#[cfg(test)]
mod tests;

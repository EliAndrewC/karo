// A FEATURE WITH NOTHING LEFT TO WORK, said unasked (S3456): one in progress whose every open task waits for something not soon
// (`karo_lane::pool_hold::later`), by whatever route it came to that, a hand-in, a tick, a withdrawal or a hold. It is said once for the tasks
// it has left, with the one command that moves them out and closes it, and again only once those are others: a reader who has judged that it
// stays open is not asked each day. `make open-features` lists it all the while.
// PROCESS: FEATURE_TASK_CAP.moved_only_at_close

use std::path::Path;

use karo_lane::pool_hold::later;
use karo_text::layout::Layout;
use serde_json::{json, Value};

use super::{stall, Finding};

// The finding's kind in the watchdog's log.
pub const KIND: &str = "feature-nothing-left";

// Each such feature of the coordinator's tree, whose git common directory is `common`, that `log`, the watchdog's, has not said.
#[must_use]
pub fn found(common: &Path, log: &[Value]) -> Vec<Finding> {
    let root = Layout::from_common(common).coordinator();
    let idle = later::idle(&root, Some(common)).into_iter();
    idle.map(|i| (format!("{}: {}", i.name, i.ids.join(" ")), i.said))
        .filter(|(key, _)| !stall::said(log, KIND, key))
        .map(|(key, said)| Finding {
            kind: KIND,
            line: format!("watchdog: {said}"),
            evidence: json!({"key": key}),
        })
        .collect()
}

#[cfg(test)]
mod tests;

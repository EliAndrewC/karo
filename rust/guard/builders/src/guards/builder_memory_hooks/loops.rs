// The sampler's word that it ended busy loops of the builder's own (`karo_lane_facts::busy_loops`), without which a builder timing its work
// under load would take the figures of a quieter machine for those of the load it had asked for.

use std::path::Path;

use super::taken;
use karo_base::state::field;
use karo_lane_facts::busy_loops;

// PROCESS: COMPILER_RUNS_SUPERVISED.load_bounded
// The word standing for the tree `holder` holds, taken away as it is read.
pub(super) fn ended(common: &Path, holder: &str) -> Option<String> {
    let said = taken(&busy_loops::file(common, holder))?;
    Some(format!(
        "busy-loops: {} busy loops run from your tree were ended, the last at {}: {}. What you timed since then ran without them. Start no more \
         by hand: other builders' work is load enough while they compile, so time beside it and note the load of /proc/loadavg. For a \
         failure that shows only under load: `make under-load`.",
        said["ended"],
        field(&said, "utc"),
        field(&said, "why"),
    ))
}

#[cfg(test)]
mod tests {
    use karo_lane_facts::busy_loops;
    use serde_json::json;

    use crate::guards::builder_confine_hooks::tests::{put, world};
    use crate::guards::builder_memory_hooks::tests::ask;

    // Asserts COMPILER_RUNS_SUPERVISED.load_bounded.
    // Would catch a builder left to read its times as taken under a load that was ended, or told of another's.
    #[test]
    fn loops_ended_are_said_once_to_the_tree_s_own_builder() {
        let w = world("loops", &["T06"], "");
        let word = json!({"utc": "2026-12-31T19:14:00Z", "ended": 26, "why": "4 may run while others compile"});
        let file = busy_loops::file(&w.clone.join(".git"), "470 T06");
        put(&file, &word.to_string());
        assert!(ask(&w, "").is_empty() && ask(&w, "a9").is_empty());
        let said = ask(&w, "a1");
        assert_eq!(said.len(), 1);
        assert!(said[0].starts_with(
            "busy-loops: 26 busy loops run from your tree were ended, the last at 2026-12-31T19:14:00Z: 4 may run while others compile. What"
        ));
        assert!(ask(&w, "a1").is_empty());
    }
}

// The passes that `make stop-pass` gives a Stop hold, and what the lane rule last held over. A pass stands for one hold's key, so a Stop
// held over something else asks again, and its reason stands in no message to the GM.

use std::path::{Path, PathBuf};

use karo_base::state::field;
use serde_json::Value;

// The lane rule's name in `RULE=`, its guard's in the guard log.
pub const LANE: &str = "pool-idle";

// The passes given, one row each: `utc`, `rule`, `why` and `key`.
#[must_use]
pub fn file(common: &Path) -> PathBuf {
    common.join("karo-stop-passes.jsonl")
}

// The reason the hold of `rule` over `key` was passed with; none where it was not.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
#[must_use]
pub fn given(common: &Path, rule: &str, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(file(common)).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|r| field(r, "rule") == rule && field(r, "key") == key)
        .map(|r| field(&r, "why").to_owned())
}

fn last(common: &Path) -> PathBuf {
    common.join("karo-lane-stop-held")
}

// Keeps `key` as what the lane rule last held over. Where it cannot be written a pass finds nothing to pass, and says so.
pub fn hold(common: &Path, key: &str) {
    let _ = std::fs::write(last(common), key);
}

// What the lane rule last held over; "" where it has held nothing.
#[must_use]
pub fn held(common: &Path) -> String {
    std::fs::read_to_string(last(common)).unwrap_or_default()
}

// The keys of the lane rule's two holds that leave the work waiting on this session: a review dispatch it owes, and a stall.
#[must_use]
pub fn owed(line: &str) -> String {
    format!("owed {line}")
}
#[must_use]
pub fn stalled(since: &str) -> String {
    format!("stalled {since}")
}

// Whether `why` passes the hold over `key`: an owed dispatch or a stall passes only for a stop the GM asked for or the soft cap's
// set-down.
// PROCESS: COORDINATOR_KEPT_AWAKE.owed_dispatch_stop
// PROCESS: COORDINATOR_KEPT_AWAKE.lane_wait_running
#[must_use]
pub fn excuses(key: &str, why: &str) -> bool {
    let low = why.to_lowercase();
    let words = [
        "soft cap",
        "soft-cap",
        "set-down",
        "set down",
        "setting down",
    ];
    !(key.starts_with("owed ") || key.starts_with("stalled "))
        || why.contains("GM")
        || words.iter().any(|w| low.contains(w))
}

#[cfg(test)]
mod tests {
    use super::{excuses, file, given, held, hold, owed, stalled};

    // Would catch a pass taken for another hold than the one it was given to.
    // Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
    #[test]
    fn a_pass_is_read_for_its_rule_and_key_alone() {
        let d = karo_os::tempdir::TempDir::new("lane-stop-pass");
        assert_eq!((held(&d).as_str(), given(&d, "owed", "k")), ("", None));
        hold(&d, "k");
        assert_eq!(held(&d), "k");
        std::fs::write(
            file(&d),
            "{\"rule\":\"owed\",\"key\":\"k\",\"why\":\"w w\"}\n",
        )
        .unwrap();
        assert_eq!(given(&d, "owed", "k").as_deref(), Some("w w"));
        assert_eq!((given(&d, "owed", "j"), given(&d, "x", "k")), (None, None));
    }

    // Would catch an owed dispatch or a stall passed on a claim that the runners will wake the session.
    // Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
    // Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
    #[test]
    fn an_owed_dispatch_and_a_stall_pass_on_two_grounds_alone() {
        for key in [owed("a line"), stalled("1")] {
            assert!(!excuses(&key, "the runners will wake me"));
            assert!(excuses(&key, "the GM asked to stop"));
            assert!(excuses(&key, "the Soft Cap was met"));
        }
        assert!(excuses("batch 1 is open", "the runners will wake me"));
    }
}

// PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
// Each setting and each lift of a hold, a line of the pool's log: the tasks held with the reason and what ends the hold, or lifted with what
// lifted them, so that a hold lost by mistake is found there and can be set again, and how long one stood can be told. The line goes before
// the change, and a change that cannot be logged is not made.

use std::path::Path;

use serde_json::json;

// The event of a lift's line, in the pool's log.
pub const EVENT: &str = "hold-lifted";

// That of a setting's line.
pub const SET: &str = "hold-set";

// The events of a category's hold ([`super::category`]): names of their own, so that no reader of the two above takes a category's tasks
// for tasks held or lifted by name.
pub const CATEGORY_SET: &str = "hold-category-set";
pub const CATEGORY_LIFTED: &str = "hold-category-lifted";

// The hold of `category` about to be set (`event` [`CATEGORY_SET`], `tasks` the open tasks it covers then, `for` its reason) or lifted.
//
// # Errors
// The log's path and the write's error.
pub(super) fn category(
    common: &Path,
    event: &str,
    (category, tasks): (&str, &[&str]),
) -> Result<(), String> {
    let utc = karo_os::iso::utc(karo_os::iso::now_secs());
    line(
        common,
        &json!({"utc": utc, "event": event, "category": category, "names": tasks}),
    )
}

// The holds of `names` under `common` about to be set for `reason`, ending at `until` (epoch seconds) or by the conditions `on`.
//
// # Errors
// The log's path and the write's error.
pub(super) fn set(
    common: &Path,
    names: &[String],
    reason: &str,
    (until, on): (Option<u64>, &[String]),
) -> Result<(), String> {
    let utc = karo_os::iso::utc(karo_os::iso::now_secs());
    let until = until.map(karo_os::iso::utc);
    line(
        common,
        &json!({"utc": utc, "event": SET, "names": names, "reason": reason, "on": on, "until": until}),
    )
}

// The holds of `names` under `common` about to be lifted by `by`, a command or a reason.
//
// # Errors
// The log's path and the write's error.
pub(super) fn lifted(common: &Path, names: &[String], by: &str) -> Result<(), String> {
    let utc = karo_os::iso::utc(karo_os::iso::now_secs());
    line(
        common,
        &json!({"utc": utc, "event": EVENT, "names": names, "by": by}),
    )
}

// The holds of `names` under `common` about to be taken out because their ends, `ends` in the same order, came.
//
// # Errors
// The log's path and the write's error.
pub(super) fn ended(common: &Path, names: &[String], ends: &[String]) -> Result<(), String> {
    let utc = karo_os::iso::utc(karo_os::iso::now_secs());
    line(
        common,
        &json!({"utc": utc, "event": EVENT, "names": names, "by": "its end came", "ends": ends}),
    )
}

// `line` appended to the pool's log under `common`.
//
// # Errors
// The log's path and the write's error.
pub(super) fn line(common: &Path, line: &serde_json::Value) -> Result<(), String> {
    use std::io::Write as _;
    let log = common.join(karo_text::names::POOL_LOG);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()))
        .map_err(|e| format!("{}: {e}", log.display()))
}

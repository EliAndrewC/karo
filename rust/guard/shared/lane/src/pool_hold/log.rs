// PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
// Each lift of a hold, a line of the pool's log: the tasks lifted and what lifted them, so that a hold lost by mistake is found there
// and can be set again. The line goes before the lift, and a lift that cannot be logged is not made.

use std::path::Path;

use serde_json::json;

// The event of the line, in the pool's log.
pub const EVENT: &str = "hold-lifted";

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

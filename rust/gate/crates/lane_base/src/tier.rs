// The correctness tier's lines on the lane's log: its name, its lines written and read, and the lane's own lines without them.

use std::path::Path;

use serde_json::{json, Value};

use crate::log;

// Every line of the correctness tier carries this as its `tier`.
pub const TIER: &str = "check";

// What a snapshot is red in where it puts a task id on a second task line: its `run` line's red unit and its `owed` line's `why`.
pub const TAKEN: &str = "taken-ids";

// What a snapshot is red in where it closes a feature that owes what closing owes: its `run` line's red unit and its `owed` line's `why`.
pub const CLOSES: &str = "closing-owed";
// The red of a snapshot that changes code which nothing would test, by the project's `build.toml`.
pub const UNTESTED: &str = "untested-code";
// The red of a snapshot that lacks code `develop` holds, where the two do not merge.
pub const LACKS: &str = "lacks-develop";
// The red of a snapshot that leaves a source file it changes past the line bar, where the setting `line-bar-at` asks it of a promotion.
pub const LONG: &str = "line-bar";

// A line of the tier's: `tier` first, then `fields`.
pub fn line(common: &Path, event: &str, fields: &Value) -> Result<(), String> {
    let mut v = json!({ "tier": TIER });
    for (k, x) in fields.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    log::append(common, &karo_gate_core::record::repo::utc_now(), event, &v)
}

// The tier's own lines of `all`, the lane's log as [`log::read`] gives it: lent, since a copy took 20.9 MB at each call
// (S3578, 2027-01-01). Whoever holds the log holds its kept rows too, so let it go before a check of minutes (`tail::release`).
#[must_use]
pub fn lines(all: &[Value]) -> Vec<&Value> {
    all.iter().filter(|l| l["tier"] == TIER).collect()
}

// An I/O result on the lane's file `path`, its error said as the lane says one: `lane: <path>: <error>`.
pub fn at<T>(path: &Path, r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("lane: {}: {e}", path.display()))
}

// The `why` of the repair entry of a red that is `develop`'s own and no change's. Older `eject` lines of the log hold it too.
pub const DEVELOP_RED: &str = "develop";

// The lane's own lines of `all`, the correctness tier's left out, so that the start and stop of the tier's runner are never read
// as the lane runner's. Copied: its one reader, the session's wait, asks it of the few hundred rows it keeps (`wake/seen.rs`). What reads only
// batches needs it not, since no batch is formed by a line of the tier's.
#[must_use]
pub fn lane_only(all: &[Value]) -> Vec<Value> {
    all.iter().filter(|l| l["tier"] != TIER).cloned().collect()
}

#[cfg(test)]
mod tests;

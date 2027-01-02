// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over`
// The keys the API refused for want of credit, one JSON line a refusal in [`FILE`] of the lane's agents' directory, beside the launches. A
// key so marked is tried by no start until its month turns ([`super::month`]). One refused in the month's first two days is tried again a
// day after the refusal, since the month's credits can come back some hours late - but not one that had served requests in the month by
// then: its credit had come back, and is used up. Where two projects are worked both records are read.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::month;

// The record of refused keys, in the lane's agents' directory.
pub const FILE: &str = "key-spent.jsonl";
// The seconds from the month's turn in which a refusal may be of credits not back yet: its first two days.
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over`
const EARLY_S: f64 = 172_800.0;
// The seconds a key refused so early stays marked, where it had not served in the month.
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over`
const AGAIN_S: f64 = 86_400.0;

fn path(common: &Path) -> PathBuf {
    karo_lane_facts::launched::path(common).with_file_name(FILE)
}

// Marks `account`'s key refused at `utc`, once for that moment, however often its builder's end is read.
//
// # Errors
//
// The record that cannot be written.
pub fn mark(common: &Path, account: &str, utc: &str) -> std::io::Result<()> {
    let line = json!({"utc": utc, "account": account}).to_string();
    let file = path(common);
    let held = std::fs::read_to_string(&file).unwrap_or_default();
    if held.lines().any(|l| l == line) {
        return Ok(());
    }
    let mut to = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)?;
    to.write_all(format!("{line}\n").as_bytes())
}

// When `account`'s key was refused, where that refusal still marks it spent at `now`; `served` says whether it had
// served a request in its month before a moment ([`super::spend::served`]).
#[must_use]
pub fn standing(
    common: &Path,
    account: &str,
    now: &str,
    served: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let pair = karo_lane::pair::of(common);
    let beside = pair.as_ref().map(|p| path(p.beside(common)));
    let mut refused: Vec<String> = std::iter::once(path(common))
        .chain(beside)
        .flat_map(|f| karo_lane::lane_log::lines_of(&f))
        .filter(|l| l["account"] == account)
        .filter_map(|l| l["utc"].as_str().map(str::to_owned))
        .collect();
    // the newest first, since `served` reads transcripts
    refused.sort();
    refused.into_iter().rfind(|at| stands(at, now, served))
}

// Whether a refusal at `at` still marks its key at `now`.
fn stands(at: &str, now: &str, served: &dyn Fn(&str) -> bool) -> bool {
    let month = month::of(now);
    if month::of(at) != month {
        return false;
    }
    let s = karo_os::iso::epoch;
    s(at) - s(&month::turn(&month)) >= EARLY_S || s(now) - s(at) < AGAIN_S || served(at)
}

#[cfg(test)]
mod tests;

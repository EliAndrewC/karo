// PROCESS: `POOL_TREES_KEPT_BUSY.wishes_outside_said`
// A WISH OF THE GM'S THAT NOBODY DESIGNATED, said once in an `owed` line that wakes the session (`policy::wishes`). Each is said once ever, so the
// names said are kept in a file of the lane's: the designation's record ends with its week.

use std::path::Path;

use karo_queue::builder_queue::policy::wishes;
use serde_json::{json, Value};

use super::WHY;

// The move it logs.
pub const WISHES: &str = "run-wishes";
// When the wishes were last looked for, and the names said, in the lane's directory.
const FILE: &str = "gm-wishes.json";
// How long a look stands, in seconds: it reads every open task, and a wish has stood for days. A GUESS, a knob.
// PROCESS: GUESS
const EVERY_S: f64 = 3_600.0;

// The line at `now` with its move; none under a pause that holds the runner (`keyed` as `crate::offer::runner_pause` takes it), when none could
// be started.
#[must_use]
pub fn said(common: &Path, now: &str, keyed: bool) -> Vec<Value> {
    let at = karo_text::names::lane_dir(common).join(FILE);
    let text = std::fs::read_to_string(&at).unwrap_or_default();
    let kept: Value = serde_json::from_str(&text).unwrap_or_default();
    let secs = karo_os::iso::parse(now).unwrap_or_default();
    let fresh = kept["looked"].as_f64().is_some_and(|t| secs - t < EVERY_S);
    if fresh || crate::offer::runner_pause(common, keyed).is_some() {
        return Vec::new();
    }
    let Some(mut new) = wishes::told(common, secs) else {
        return Vec::new();
    };
    let mut names: Vec<Value> = kept["said"].as_array().cloned().unwrap_or_default();
    new.retain(|w| !names.contains(&json!(w.name)));
    let tasks: Vec<&String> = new.iter().map(|w| &w.name).collect();
    names.extend(tasks.iter().map(|n| json!(n)));
    // written first: one that cannot be would be said at every sweep
    let note = json!({"looked": secs, "said": names}).to_string();
    if karo_os::file_swap::put(&at, note.as_bytes()).is_err() || new.is_empty() {
        return Vec::new();
    }
    let line = format!("lane: {}", wishes::said(&new));
    let mv = json!({"move": WISHES, "tasks": tasks});
    super::said(common, now, &json!({"why": WHY, "line": line}), &mv)
}

#[cfg(test)]
mod tests;

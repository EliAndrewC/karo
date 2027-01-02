// THE FULL GATE OF AN EXPEDITE on the owed list: a change that `make expedite` pushed to main before its full gate (the gate's
// `ci/expedite.rs`). It is due from the moment it is written, so the session's turn is held over it, and the session closes it once that
// gate is green (`make owed-done`).
//
// PROCESS: EXPEDITE_BYPASSES_FULL_GATE.gate_excused

use std::path::Path;

use serde_json::json;

use super::mend::{ended, lines, write};
use super::{locked, stamp};

// Writes the gate of `commit`, expedited for `reason`, as owed from `now`: the item's id.
//
// # Errors
// The list cannot be written.
pub fn owe(common: &Path, now: u64, commit: &str, reason: &str) -> Result<usize, String> {
    let short = commit.get(..10).unwrap_or(commit);
    let note = format!("TELL THE GM, then run the full make done on main at or past {short} and fix what it finds: the change was expedited past it - {reason}");
    let row = json!({"utc": stamp(now), "at": now, "note": note, "when": stamp(now), "state": "open", "reminded": 0});
    locked(common, || {
        let mut all = lines(common);
        all.push(row.to_string());
        write(common, &all).map(|()| all.len())
    })
}

// Closes the item `id` at `now`: its change never reached main.
//
// # Errors
// The list cannot be read or written.
pub fn unowe(common: &Path, now: u64, id: usize) -> Result<(), String> {
    locked(common, || {
        let mut all = lines(common);
        let row = id.checked_sub(1).and_then(|i| all.get_mut(i));
        let row = row.ok_or_else(|| format!("the owed list holds no #{id}"))?;
        let mut item = serde_json::from_str(row).map_err(|e| format!("owed #{id}: {e}"))?;
        ended(&mut item, now, "nothing was pushed");
        *row = item.to_string();
        write(common, &all)
    })
}

#[cfg(test)]
mod tests;

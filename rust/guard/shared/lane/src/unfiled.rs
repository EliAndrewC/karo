// What the Stop rule on unfiled work (`escalation_hooks/promise/unfiled.rs`) is told of the coordinator's tree by those who work there beside the
// session: since when a helper of its desk does, who files what it makes as it goes, and that the last filing of the tree's commits stopped, and why.
// PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`

use std::path::{Path, PathBuf};

use karo_lane_facts::agent::{desk, lives};
use serde_json::{json, Value};

use crate::owed_due::{DESK, DESK_ASKS};

// How long a helper of the desk may take before the watchdog ends it (`watchdog/desk.rs`); one older than that is none.
// PROCESS: GUESS
pub const HELPER_S: f64 = 1800.0;
// How much of a stopped filing's words is kept, in characters: the rest is said again by the next filing.
// PROCESS: GUESS
const SHOWN: usize = 400;

// When the first of the desk's helpers now at work, none of them its reader, which files nothing, under `common` by `proc` (`/proc`) began; none where none works at `now`.
#[must_use]
pub fn helper_since(common: &Path, proc: &Path, now: f64) -> Option<f64> {
    let dir = karo_text::names::lane_dir(common).join(DESK);
    let runs = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let runs = runs.filter(|f| f.path().extension().is_some_and(|x| x == DESK_ASKS[2]));
    let began = runs.filter_map(|f| {
        let text = std::fs::read_to_string(f.path()).ok()?;
        let r: Value = serde_json::from_str(&text).ok()?;
        let at = r["t"].as_f64().filter(|t| now - t <= HELPER_S)?;
        let agent = r["agent"].as_str().filter(|a| *a == desk::DESK)?;
        // one that took over what another left unfinished files that one's work too
        lives(proc, r["pid"].as_u64()?, agent).then(|| r["since"].as_f64().unwrap_or(at))
    });
    began.min_by(f64::total_cmp)
}

// A filing of a tree's commits that stopped: the commit it was to file, its own words, and when the first of a run of such filings did.
#[derive(Debug, PartialEq)]
pub struct Stopped {
    pub head: String,
    pub why: String,
    pub since: f64,
}

fn file(git_dir: &Path) -> PathBuf {
    git_dir.join("karo-filing-stopped.json")
}

// The stopped filing of the tree whose own git directory is `git_dir`; none where the last one went well.
#[must_use]
pub fn stopped(git_dir: &Path) -> Option<Stopped> {
    let text = std::fs::read_to_string(file(git_dir)).ok()?;
    let r: Value = serde_json::from_str(&text).ok()?;
    let of = |k: &str| r[k].as_str().map(str::to_owned);
    Some(Stopped {
        head: of("head")?,
        why: of("why")?,
        since: r["since"].as_f64()?,
    })
}

// Notes how the filing of `head` ended at `now`: `why` it stopped, or none where it went well, which ends the note.
pub fn ended(git_dir: &Path, head: &str, why: Option<&str>, now: f64) {
    let Some(why) = why else {
        let _ = std::fs::remove_file(file(git_dir));
        return;
    };
    let since = stopped(git_dir).map_or(now, |s| s.since);
    let why = why.trim().trim_start_matches("file-staged: ");
    let why: String = why.chars().take(SHOWN).collect();
    let note = json!({"head": head, "why": why, "since": since}).to_string();
    let _ = karo_os::file_swap::put(&file(git_dir), note.as_bytes());
}

#[cfg(test)]
mod tests;

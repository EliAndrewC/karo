// Tasks that wait on each other, asked where a commit reaches `staging`: by the hand-in before it commits and by `make file-staged`
// before it moves the branch, so that a wait written by hand is refused as `make task-add` refuses it
// (`karo_records::features::lookup::round`). Only a wait that the later commit adds is asked.

use std::path::Path;

use karo_records::features::lookup::{is_task_id, round, waited_on, At};

use super::branches::short;
use super::unfinished::git;

// Each round of waits that a wait of `to`, which `from` lacks, closes; none where there is none.
//
// # Errors
//
// A diff git cannot make (a commit missing).
// PROCESS: `POOL_TREES_KEPT_BUSY.unread_wait_refused`
pub fn introduced(tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    let (rc, out) = git(
        tree,
        &["diff", "--name-only", from, to, "--", "specs/open/"],
    )?;
    if rc != 0 {
        let (from, to) = (short(from), short(to));
        return Err(format!("git diff {from} {to} failed: {}", out.trim()));
    }
    // a file one of the two lacks reads as empty
    let waits = |rev: &str, path: &str| -> Result<Vec<String>, String> {
        let (rc, text) = git(tree, &["show", &format!("{rev}:{path}")])?;
        Ok(if rc == 0 {
            waited_on(&text)
        } else {
            Vec::new()
        })
    };
    let mut found = Vec::new();
    for path in out.lines().filter(|p| !p.contains("/closed/")) {
        let name = path.rsplit('/').next().unwrap_or_default();
        let Some(id) = name.strip_suffix(".md").filter(|id| is_task_id(id)) else {
            continue;
        };
        let mut new = waits(to, path)?;
        if !new.is_empty() {
            let stood = waits(from, path)?;
            new.retain(|w| !stood.contains(w));
            found.extend(round(At::Rev(tree, to), id, &new));
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests;

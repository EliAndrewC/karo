// THE POOL'S LISTS OVER A MOVE: the run list and the holds, the priority's list and the GM's marks, which name their tasks alike. A hold is
// carried whole, or the move is refused, since a task without its hold is handed to a builder against the GM's word (S3417).

use std::path::Path;

use karo_lane::pool_hold;
use serde_json::{json, Value};

use super::{id_key, renamed, write_file, Settled};

// How the report of a hold lost during a move opens.
pub(super) const LOST: &str = "task-move: the move stands, but ";

// PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
// The moved tasks of `m` renamed in every list under `common`; the new names of those held.
//
// # Errors
// Why the lists' lock cannot be had, or a list read or written. Each is written beside its own before the first is swapped in, so where one
// cannot be, none is changed.
pub(super) fn carried(common: &Path, m: &Settled) -> Result<Vec<String>, String> {
    let _lists = pool_hold::lock::taken(common)?;
    pool_hold::sound(common)?;
    let (mut kept, mut ready) = (Vec::new(), Vec::new());
    for file in [
        pool_hold::FILE,
        pool_hold::run::PRIORITY_FILE,
        pool_hold::named::FILE,
    ] {
        let path = common.join(file);
        let names: Value = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        if names.is_null() {
            continue;
        }
        let mut new = renamed(&names, &m.closing, &m.moved);
        if file == pool_hold::FILE {
            kept = held(&names, &mut new, m);
        }
        // swapped in by a rename, since a reader takes no lock and would find no hold in a file half written
        let scratch = common.join(format!("{file}.{}.tmp", std::process::id()));
        write_file(&scratch, format!("{new}\n").as_bytes())?;
        ready.push((scratch, path));
    }
    for (scratch, path) in ready {
        std::fs::rename(&scratch, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(kept)
}

// The holds of `new`, the hold file `old` with its moved tasks renamed: each of a moved task given the name it had too, and a task that only
// its whole feature's hold held given one of its own, in that one's words. A hold that covers the task by an earlier name, the move of a run cut
// short, takes the name of this one, which may be another. The new names of the tasks held.
fn held(old: &Value, new: &mut Value, m: &Settled) -> Vec<String> {
    let mut kept = Vec::new();
    let (Some(old), Some(rows)) = (old["tasks"].as_array(), new["tasks"].as_array_mut()) else {
        return kept;
    };
    let add_was = |row: &mut Value, was: &Value| {
        let mut all = row["was"].as_array().cloned().unwrap_or_default();
        all.push(was.clone());
        row["was"] = json!(all);
    };
    // an entry with a `state` is an old pass, no hold
    for (was, row) in old.iter().zip(rows.iter_mut()) {
        // the earlier names stand as they were, a task of this move among them or not
        if let Some(names) = was.get("was") {
            row["was"] = names.clone();
        }
        if was["name"] != row["name"] && was.get("state").is_none() {
            add_was(row, &was["name"]);
            kept.extend(row["name"].as_str().map(str::to_owned));
        }
    }
    let whole = old.iter().find(|h| h["name"] == m.closing.as_str());
    for (o, _) in m.taken.iter().flatten() {
        let Some((f, n)) = m.moved.get(&id_key(o)) else {
            continue;
        };
        let (name, was) = (format!("{f} {n}"), json!(format!("{} {o}", m.closing)));
        if kept.contains(&name) {
            continue;
        }
        let covers = |row: &&mut Value| row["was"].as_array().is_some_and(|a| a.contains(&was));
        if let Some(row) = rows.iter_mut().find(covers) {
            row["name"] = json!(name);
        } else if let Some(whole) = whole {
            let mut row = whole.clone();
            row["name"] = json!(name);
            add_was(&mut row, &was);
            rows.push(row);
        } else {
            continue;
        }
        kept.push(name);
    }
    kept
}

// Whether each of the tasks `kept` is held under `common` still, asked once the move is made.
//
// # Errors
// The tasks whose hold is gone, and the command that holds them again.
pub(super) fn read_back(common: &Path, kept: &[String]) -> Result<(), String> {
    let now = pool_hold::recorded(common);
    let gone: Vec<&str> = kept
        .iter()
        .filter(|n| !now.iter().any(|h| h.name == **n))
        .map(String::as_str)
        .collect();
    if gone.is_empty() {
        return Ok(());
    }
    let names = gone.join(" ");
    Err(format!("{LOST}the hold it carried is no more in {} for: {names}. Unless its lift was meant (the last `{}` lines of the pool's log say by what), hold them again: make pool-hold TASKS=\"{names}\" ON=session REASON=\"<why>\"", pool_hold::path(common).display(), pool_hold::log::EVENT))
}

#[cfg(test)]
mod tests;

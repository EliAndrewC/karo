// A task handed in owes no plan review: the hand-in records each of its plan bundles as a dropped dispatch, so that the Stop hook
// that holds a turn over a refused one (the map project's `pair_hooks/dropped.rs`) does not ask a builder for `make
// dispatch-dropped` after its work went in, as it did where the round arbiter's accept closed a review the cap on rounds refused.

use std::io::Write as _;
use std::path::Path;

use serde_json::json;

// The file the hook reads in the git common directory, and the agents a plan bundle is handed to.
const DROPPED: &str = "dropped-dispatches.jsonl";
const AGENTS: [&str; 4] = [
    "plan-review",
    "rule-check",
    "spec-fidelity",
    "spec-fidelity-verify",
];

// Is the bundle directory `name` one of `task`'s of `feature`? `plan-<feature>-<task>-<8 hex>`, or a plan delta's
// `plan-<feature>-blocks-<task>-<task>-<8 hex>`; the feature's directory may carry a slug after its key.
fn of_task(name: &str, feature: &str, task: &str) -> bool {
    let Some(rest) = name.strip_prefix(&format!("plan-{feature}-")) else {
        return false;
    };
    let Some((head, hex)) = rest.rsplit_once('-') else {
        return false;
    };
    if hex.len() != 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    // `head` begins with the rest of the feature's directory name where the key is not the whole of it
    let dashed = format!("-{head}");
    match dashed.split_once("-blocks-") {
        Some((_, label)) => label.split('-').any(|t| t == task),
        None => dashed.ends_with(&format!("-{task}")),
    }
}

// Each plan bundle under `bundles` of `tasks` of `feature`, recorded dropped in `common`. Nothing is said and nothing fails: the
// hand-in is through, and a row not written leaves the hook asking as before.
pub(super) fn record(bundles: &Path, common: &Path, feature: &str, tasks: &[String]) {
    let Ok(entries) = std::fs::read_dir(bundles) else {
        return;
    };
    let t = karo_os::iso::utc(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    );
    let mut rows = String::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(task) = tasks.iter().find(|task| of_task(&name, feature, task)) else {
            continue;
        };
        let manifest = entry.path().join("MANIFEST.md");
        for agent in AGENTS {
            let row = json!({"type": agent, "bundle": manifest.display().to_string(), "why": format!("{task} is handed in, its review closed"), "t": t});
            rows += &format!("{row}\n");
        }
    }
    if rows.is_empty() {
        return;
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(common.join(DROPPED));
    if let Ok(mut file) = file {
        let _ = file.write_all(rows.as_bytes());
    }
}

#[cfg(test)]
mod tests;

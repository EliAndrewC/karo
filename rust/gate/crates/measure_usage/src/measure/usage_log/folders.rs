// THE OTHER CONFIGURATION FOLDERS: the sessions of this project that run with a `CLAUDE_CONFIG_DIR` of their own, or with another `HOME`,
// whose transcripts stand under that folder and not under the user's `~/.claude`, and whose login may be another account's (S3082, S3171). Kept at [`FOLDERS`] beside the log: each
// folder, the hours a session ran with it, and for each hour why the week of its account is not read, or nothing where it is.
//
// FOUND BY THE ENVIRONMENT of the running processes, as the sampler looks: a session is a process called `claude`, and one run in a
// folder of another project ([`super::sources::theirs`]) is none of ours. Not by the calls in the transcripts: a script starts a session as
// well as a call does.
//
// AN HOUR IS UNKNOWN ([`unseen`]) where a folder of it cannot be read, or where nobody read the week of the account it is logged in to: the
// account is not known, or its file of the usage hook is over an hour old. A session on an API key raises no week.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use karo_base::soft_cap::object;
use karo_os::iso;
use serde_json::{json, Map, Value};

use super::sources::{hour_of, theirs, HOUR};
use super::{account, at, secs, utc_of, Homes};

// The file, under the git common directory.
pub const FOLDERS: &str = "karo-events/usage/config-folders.json";
// How long an hour is kept in it.
// PROCESS: GUESS (longer than the ten days a transcript is kept)
const KEPT_S: f64 = 35.0 * 86_400.0;
// What an hour says of a folder whose account's week nobody read.
const NO_WEEK: &str = "the week of the account it is logged in to is not read";

// The words of the process directory `dir`'s file `name`.
fn words(dir: &Path, name: &str) -> Vec<String> {
    let held = std::fs::read(dir.join(name)).unwrap_or_default();
    let held = String::from_utf8_lossy(&held);
    held.split(['\0', '\n']).map(str::to_owned).collect()
}

// The configuration folder of its own that the process at `dir` runs a session of ours with, and whether an API key pays for it.
fn own_folder(dir: &Path, home: &Path) -> Option<(PathBuf, bool)> {
    if words(dir, "comm").first().map(String::as_str) != Some("claude") {
        return None;
    }
    let environ = words(dir, "environ");
    let set = |name: &str| {
        let value = environ.iter().find_map(|w| w.strip_prefix(name));
        value.filter(|v| !v.is_empty())
    };
    let cwd = std::fs::read_link(dir.join("cwd")).unwrap_or_default();
    // with no folder named, Claude Code takes `.claude` under its home
    let folder = match set("CLAUDE_CONFIG_DIR=") {
        Some(named) => cwd.join(named),
        None => cwd.join(set("HOME=")?).join(".claude"),
    };
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    // Claude Code names a transcripts' folder so
    let of = cwd.to_string_lossy();
    let of = of.replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    let ours = real(&folder) != real(home) && !theirs(Path::new(&of));
    ours.then(|| (folder, set("ANTHROPIC_API_KEY=").is_some()))
}

// Whether the week of the account that `folder` is logged in to was read in the hour before `now`.
fn week_read(folder: &Path, homes: &Homes, now: u64) -> bool {
    let login = Homes {
        credentials: Some(folder.join(".credentials.json")),
        ..homes.clone()
    };
    let id = account(&login).and_then(|a| a.get("uuid")?.as_str().map(str::to_owned));
    let file = id.zip(homes.cap.as_deref());
    let read = file.map(|(id, cap)| object(&cap.join(format!("account-{id}.json"))));
    let read = read.and_then(|r| at(&r, "at"));
    read.is_some_and(|t| secs(t) + HOUR >= secs(now))
}

// Keeps each other folder that a session of ours runs with at `now`, by the processes under `proc`.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub fn look(common: &Path, homes: &Homes, proc: &Path, now: u64) {
    let Some(home) = homes.projects.as_deref().and_then(Path::parent) else {
        return;
    };
    let each = std::fs::read_dir(proc).into_iter().flatten().flatten();
    let found: BTreeMap<PathBuf, bool> = each.filter_map(|p| own_folder(&p.path(), home)).collect();
    if found.is_empty() {
        return;
    }
    let file = common.join(FOLDERS);
    let before = object(&file);
    let mut all = before.clone();
    let hour = utc_of(hour_of(secs(now)));
    for (folder, key) in found {
        let read = key || week_read(&folder, homes, now);
        let hours = all
            .entry(folder.to_string_lossy())
            .or_insert_with(|| json!({}));
        hours[&hour] = if read { "" } else { NO_WEEK }.into();
    }
    for hours in all.values_mut().filter_map(Value::as_object_mut) {
        hours.retain(|h, _| iso::parse(h).is_some_and(|t| t + KEPT_S >= secs(now)));
    }
    if all != before {
        super::weeks::save(&file, &all);
    }
}

// Where the transcripts stand: `own`, the user's, then each other folder's.
#[must_use]
pub fn projects(common: &Path, own: &Path) -> Vec<PathBuf> {
    let kept = object(&common.join(FOLDERS));
    let others = kept.keys().map(|f| Path::new(f).join("projects"));
    [own.to_path_buf()].into_iter().chain(others).collect()
}

// The hours, each by its start, whose use is not all seen, and why.
// PROCESS: TASK_USAGE_LOGGED.unread_is_unknown
#[must_use]
pub fn unseen(common: &Path) -> BTreeMap<String, String> {
    let kept: Map<String, Value> = object(&common.join(FOLDERS));
    let mut out = BTreeMap::new();
    for (folder, hours) in &kept {
        let open = std::fs::read_dir(Path::new(folder).join("projects")).is_ok();
        for (hour, why) in hours.as_object().into_iter().flatten() {
            let why = if open {
                why.as_str().unwrap_or(NO_WEEK)
            } else {
                "its transcripts cannot be read"
            };
            if !why.is_empty() {
                out.insert(
                    hour.clone(),
                    format!("a session ran with the configuration folder {folder}, and {why}"),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;

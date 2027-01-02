// A WAIT THAT CAN NEVER END: a task's `waits-on` naming a task or a feature that nothing here holds, open or closed. The ranking holds
// such a task as it holds any wait, since reading the wait as met would start it early, so the fault has to be told: F532.T36 waited
// a night on S2909, which the split of the projects had left in the other project's queue (S3306).
//
// An id is looked for in the tree and on `staging`, where a task is filed before the tree has it, followed where it moved. What cannot
// be read is not called dead.

use std::path::Path;

use super::{feature, is_feature_id, standalone_home, task, At, Folder, Missed};
use crate::features::task_file;
use crate::features::tasks::{id_key, line_id, OPEN};

// A task and the word of its `waits-on` that names nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dead {
    pub task: String,
    pub on: String,
}

impl Dead {
    // The fault in one sentence, as every reader of it says it.
    #[must_use]
    pub fn said(&self) -> String {
        format!(
            "{} waits on {}, which no task file of this repository holds, open or closed - it can never start: correct its waits-on (a task of another project's queue cannot be waited on)",
            self.task, self.on
        )
    }
}

pub(super) fn staging() -> String {
    karo_project::text("refs/heads/{branches.staging}").to_owned()
}

// Whether `word` is found nowhere `at`; false where `at` cannot be read.
fn missing(at: At, word: &str) -> bool {
    let gone = |m: Option<bool>| m.unwrap_or(false);
    let nowhere = if is_feature_id(word) {
        feature(at, word)
            .err()
            .map(|m| !matches!(m, Missed::Unread(_) | Missed::Many(..)))
    } else {
        task(at, word)
            .err()
            .map(|m| !matches!(m, Missed::Unread(_) | Missed::Many(..)))
    };
    gone(nowhere) && !listed_open(at, word)
}

// Whether `word` is an open box of its feature's list, as a task stood before it was a file of its own.
fn listed_open(at: At, word: &str) -> bool {
    let Some((key, id)) = super::task_file(word) else {
        return false;
    };
    let Ok(home) = feature(at, key) else {
        return false;
    };
    let texts = at.texts(&home.path, &[OPEN.to_owned()]);
    let text = texts.get(OPEN).cloned().flatten().unwrap_or_default();
    text.lines()
        .any(|l| line_id(l).is_some_and(|own| id_key(own) == id_key(id)))
}

// Whether `word`, of a `waits-on` in the tree `root`, names nothing in it or on its `staging`.
#[must_use]
pub fn nowhere(root: &Path, word: &str) -> bool {
    let staging = staging();
    let staged = At::Rev(root, &staging);
    // `staging` first, which holds nearly every task: its names are listed once, the tree's folders at each ask
    (staged.listed().is_err() || missing(staged, word)) && missing(At::Tree(root), word)
}

// The words of the `waits-on` of the task file `text`, faulty or not.
#[must_use]
pub fn waited_on(text: &str) -> Vec<String> {
    let Ok((fields, _)) = task_file::split(text) else {
        return Vec::new();
    };
    fields
        .iter()
        .filter(|(k, _)| *k == "waits-on")
        .flat_map(|(_, v)| v.split([',', ' ']))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

// Where the open tasks of the tree `root` are read: `staging` where it can be read, else the tree itself.
pub(super) fn newest<'a>(root: &'a Path, staging: &'a str) -> At<'a> {
    let staged = At::Rev(root, staging);
    if staged.listed().is_ok() {
        staged
    } else {
        At::Tree(root)
    }
}

// The round that the waits `on` of the task `id`, about to be filed in the tree `root`, close ([`super::round`]).
#[must_use]
pub fn round_filed(root: &Path, id: &str, on: &[String]) -> Option<String> {
    super::round(newest(root, &staging()), id, on)
}

// Each open task file as `at` holds it: its id and the words of its `waits-on`.
pub(super) fn open_waits(at: At) -> Vec<(String, Vec<String>)> {
    let mut homes = vec![standalone_home()];
    let listed = at.listed().unwrap_or_default();
    homes.extend(listed.into_iter().filter(|f| f.folder == Folder::Open));
    let mut out = Vec::new();
    for home in &homes {
        let own = (home.name != standalone_home().name).then_some(home);
        for (dir, folder) in At::task_dirs(own) {
            if folder == Some(Folder::Closed) {
                continue;
            }
            let mut names = at.files_of(&dir).unwrap_or_default();
            names.retain(|n| {
                !n.contains('/') && Path::new(n).extension().is_some_and(|e| e == "md")
            });
            let texts = at.texts(&dir, &names);
            for name in &names {
                let text = texts.get(name).cloned().flatten().unwrap_or_default();
                let task = name.trim_end_matches(".md").to_owned();
                out.push((task, waited_on(&text)));
            }
        }
    }
    out
}

// Every dead wait of the open task files, as `staging` holds them where it can be read, else the tree `root`.
#[must_use]
pub fn dead_waits(root: &Path) -> Vec<Dead> {
    let staging = staging();
    let mut out = Vec::new();
    for (task, waits) in open_waits(newest(root, &staging)) {
        for on in waits {
            if nowhere(root, &on) {
                let task = task.clone();
                out.push(Dead { task, on });
            }
        }
    }
    out
}

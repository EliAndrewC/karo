// WHAT EACH FINISHED TASK SAYS IT WAITED ON, kept between two commands by the object it was read from. The walk asks it of some 2,000
// finished tasks for what came of them, and each `make builder-next` read and searched all their texts again: 886 of the set's 1,493 million
// instructions (S3802, 2027-01-02).
//
// Kept of a standalone task by its file's own id, so that a filing makes one anew, and of a feature's by the feature's stamp. Whether what it
// waited on is done is asked each time, and a text that names a range of tasks is read each time, since the open boxes fill it.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use karo_records::features::spec_dir::{answered, name, stamp};
use karo_text::names::STANDALONE;

use crate::builder_queue::between::{mark, place, Place};
use crate::builder_queue::facts::STAGING;

pub(super) struct Waited {
    clone: PathBuf,
    // None where nothing is kept.
    place: Option<Place>,
    // By the object, and a feature's task's id after it: what the last command left, and what this one asked.
    had: BTreeMap<String, Vec<String>>,
    now: BTreeMap<String, Vec<String>>,
    new: bool,
    // Each standalone task's file's id, and each feature's stamp in short.
    files: HashMap<String, String>,
    features: HashMap<String, Option<String>>,
}

impl Waited {
    // What the last command left under `common`; nothing where the walk will ask of no finished task (`asked`).
    pub(super) fn read(clone: &Path, common: &Path, asked: bool) -> Self {
        // the objects name themselves, so the whole is this build's alone
        let place = place(common, "waited-on", Some("")).filter(|_| asked);
        let home = place.as_ref().and_then(|_| stamp(clone, *STAGING, HOME));
        let had = place.as_ref().and_then(Place::read).unwrap_or_default();
        Self {
            clone: clone.to_path_buf(),
            place,
            had,
            now: BTreeMap::new(),
            new: false,
            files: files(&home.unwrap_or_default()),
            features: HashMap::new(),
        }
    }

    // What the finished task `task` waited on, as kept of the object that holds it, else as `said` reads it now: none where it has no line, and
    // whether its object alone says it.
    pub(super) fn on(
        &mut self,
        task: &str,
        said: impl FnOnce() -> Option<(Vec<String>, bool)>,
    ) -> Vec<String> {
        let of = self.object(task);
        let known = of.as_ref().and_then(|of| self.had.get(of));
        let waits = if let Some(waits) = known {
            waits.clone()
        } else {
            let (Some((waits, fixed)), true) = answered(said) else {
                return Vec::new();
            };
            if !fixed {
                return waits;
            }
            self.new |= of.is_some();
            waits
        };
        if let Some(of) = of {
            self.now.insert(of, waits.clone());
        }
        waits
    }

    // What names the object `task` is read from; none where nothing is kept or git names none.
    fn object(&mut self, task: &str) -> Option<String> {
        self.place.as_ref()?;
        let (key, id) = task.split_once(' ')?;
        if key == STANDALONE {
            return self.files.get(id).cloned();
        }
        let clone = &self.clone;
        let of = self.features.entry(key.to_owned()).or_insert_with(|| {
            let dir = super::run::feature_dir(clone, key)?;
            stamp(clone, *STAGING, &name(&dir)).map(|s| mark(&s))
        });
        Some(format!("{} {id}", of.as_ref()?))
    }

    // What was asked left for the next command, where any of it was read anew.
    pub(super) fn keep(&self) {
        if let Some(place) = self.place.as_ref().filter(|_| self.new) {
            place.put(&self.now);
        }
    }
}

// Each standalone task's file's id, by the task's, of the home's `stamp`: a closed file before an open one of the same task, as the ranking
// reads them.
fn files(stamp: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for (path, object) in stamp.lines().filter_map(|l| l.rsplit_once(' ')) {
        // what stands in a folder of its own there, as the rulings do, is no task
        let own = path
            .rsplit_once('/')
            .filter(|(f, _)| f.rsplit('/').next() == Some(HOME));
        let Some((folder, id)) = own.and_then(|(f, n)| Some((f, n.strip_suffix(".md")?))) else {
            continue;
        };
        if folder.starts_with("closed") || !out.contains_key(id) {
            out.insert(id.to_owned(), object.to_owned());
        }
    }
    out
}

// The standalone tasks' folder.
const HOME: &str = "standalone-tasks";

#[cfg(test)]
mod tests;

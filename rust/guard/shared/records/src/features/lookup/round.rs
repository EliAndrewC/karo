// TASKS THAT WAIT ON EACH OTHER: a wait that leads back, through the waits of the open tasks it names, to the task that has it. None of
// them can start, and each alone reads as an ordinary wait: 532 T24 waited on T64 and T64 on T24, and eight tasks stood behind the two
// (S2747). So the wait that closes the round is refused where it is written: by `make task-add`, `make builder-done WAITS=`, and for an
// edit by hand at the hand-in and the filing onto `staging`. Each of those reads one writer's tree, so a round whose two halves were
// written apart and met in a merge, or one made by a hold or a stopped builder's report, is looked for as it stands ([`standing_rounds`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::dead::{newest, open_waits, staging};
use super::{feature, is_feature_id, task, waited_on, At, Folder};

// The file name of the path `path` without its `.md`: a task's id.
fn stem(path: &str) -> String {
    let name = Path::new(path).file_stem().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

// The text of the file `path`, from the root, as `at` holds it.
fn text(at: At, path: &str) -> String {
    let (dir, name) = path.rsplit_once('/').unwrap_or_default();
    let found = at.texts(dir, &[name.to_owned()]).remove(name).flatten();
    found.unwrap_or_default()
}

// The id `word` stands under `at` now, and what it waits on: an open task its `waits-on`, an open feature each of its open tasks, since it
// closes with the last of them. A closed one, and one not found, waits on nothing.
fn next(at: At, word: &str) -> (String, Vec<String>) {
    if is_feature_id(word) {
        let open = feature(at, word).ok().filter(|f| f.folder == Folder::Open);
        let dirs = open.map_or_else(Vec::new, |f| At::task_dirs(Some(&f)));
        let files = dirs
            .iter()
            .flat_map(|(d, _)| at.files_of(d).unwrap_or_default());
        let tasks = files.filter(|f| !f.contains('/')).map(|f| stem(&f));
        return (word.to_owned(), tasks.collect());
    }
    match task(at, word) {
        Ok(t) if t.open => (stem(&t.path), waited_on(&text(at, &t.path))),
        _ => (word.to_owned(), Vec::new()),
    }
}

// The round that the waits `on` of the task `id` close among the tasks as `at` holds them, in one sentence; none where none leads back.
// `id` need not stand there yet.
#[must_use]
pub fn round(at: At, id: &str, on: &[String]) -> Option<String> {
    way_back(id, on, |word| next(at, word)).map(|way| sentence(id, &way))
}

// The way that leads from the waits `on` of the task `id` back to it, `id` its last step, each step taken by `next` ([`next`]).
fn way_back(
    id: &str,
    on: &[String],
    next: impl Fn(&str) -> (String, Vec<String>),
) -> Option<Vec<String>> {
    let mut seen = BTreeSet::new();
    let mut ways: Vec<Vec<String>> = on.iter().rev().map(|w| vec![w.clone()]).collect();
    while let Some(mut way) = ways.pop() {
        let (here, waits) = next(&way.pop().unwrap_or_default());
        way.push(here.clone());
        if here == id {
            return Some(way);
        }
        if seen.insert(here) {
            ways.extend(waits.into_iter().rev().map(|w| [&way[..], &[w]].concat()));
        }
    }
    None
}

fn sentence(id: &str, way: &[String]) -> String {
    format!("{id} waits on {}", way.join(", which waits on "))
}

// A round that stands: the tasks in it, in order of their ids, and the way round it in one sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    pub tasks: Vec<String>,
    pub said: String,
}

// Every round that stands among the open tasks, as `staging` holds them where it can be read, else the tree `root`: over their
// `waits-on` and the waits `more`, which no task file holds, each of a task or of every open task of a feature (`F5`). A task is named
// in one round alone, so where two rounds share a task the second is told by a task of its own.
#[must_use]
pub fn standing_rounds(root: &Path, more: &[(String, Vec<String>)]) -> Vec<Round> {
    let staging = staging();
    let at = newest(root, &staging);
    let mut waits: BTreeMap<String, Vec<String>> = open_waits(at).into_iter().collect();
    let members = |waits: &BTreeMap<String, Vec<String>>, word: &str| -> Vec<String> {
        let prefix = format!("{word}.");
        let own = waits.keys().filter(|k| k.starts_with(&prefix));
        own.cloned().collect()
    };
    for (who, on) in more {
        let tasks = if is_feature_id(who) {
            members(&waits, who)
        } else {
            vec![who.clone()]
        };
        for t in tasks {
            if let Some(own) = waits.get_mut(&t) {
                own.extend(on.iter().cloned());
            }
        }
    }
    // a word that is no open task's id as it stands, a task moved since it was written, is looked up once
    let mut moved = BTreeMap::new();
    for word in waits.values().flatten() {
        if !is_feature_id(word) && !waits.contains_key(word) && !moved.contains_key(word) {
            moved.insert(word.clone(), next(at, word).0);
        }
    }
    let step = |word: &str| {
        if is_feature_id(word) {
            return (word.to_owned(), members(&waits, word));
        }
        let here = moved.get(word).map_or(word, String::as_str);
        let on = waits.get(here).cloned().unwrap_or_default();
        (here.to_owned(), on)
    };
    let mut named = BTreeSet::new();
    let mut out = Vec::new();
    for (id, on) in &waits {
        if named.contains(id) {
            continue;
        }
        if let Some(way) = way_back(id, on, step) {
            let tasks: BTreeSet<String> =
                way.iter().filter(|w| !is_feature_id(w)).cloned().collect();
            named.extend(tasks.iter().cloned());
            out.push(Round {
                tasks: tasks.into_iter().collect(),
                said: sentence(id, &way),
            });
        }
    }
    out
}

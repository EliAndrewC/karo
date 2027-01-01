// TASKS THAT WAIT ON EACH OTHER: a wait that leads back, through the waits of the open tasks it names, to the task that has it. None of
// them can start, and each alone reads as an ordinary wait: 532 T24 waited on T64 and T64 on T24, and eight tasks stood behind the two
// (S2747). So the wait that closes the round is refused where it is written: by `make task-add`, `make builder-done WAITS=`, and for an
// edit by hand at the hand-in and the filing onto `staging`.

use std::collections::BTreeSet;
use std::path::Path;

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
    let mut seen = BTreeSet::new();
    let mut ways: Vec<Vec<String>> = on.iter().rev().map(|w| vec![w.clone()]).collect();
    while let Some(mut way) = ways.pop() {
        let (here, waits) = next(at, &way.pop().unwrap_or_default());
        way.push(here.clone());
        if here == id {
            return Some(format!("{id} waits on {}", way.join(", which waits on ")));
        }
        if seen.insert(here) {
            ways.extend(waits.into_iter().rev().map(|w| [&way[..], &[w]].concat()));
        }
    }
    None
}

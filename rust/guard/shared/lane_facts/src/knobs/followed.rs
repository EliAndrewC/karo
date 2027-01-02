// A SETTINGS FILE OF THE COORDINATOR'S TREE WITH WHAT `staging` HAS SET SINCE. Nobody moves the tree of a project no session works in, so a
// setting that a hand-in changed on `staging` is not in its file (S3542).
//
// Each entry is asked for itself, never the file whole as `karo_os::newest` asks it: a set made in a tree left behind gives its file a text
// that `staging` never held, and every other entry of that text would stay as old as the tree. An entry is behind where `staging` held the
// same one since the tree's commit and has replaced it. Any other is the tree's own, on no branch yet, and stands.
//
// A HOOK THAT READS A SETTING STARTS NO GIT FOR IT. Both commits are read from git's own files at every ask (`karo_os::known`), and the
// text made for the two and for the tree's own text is kept under the common directory, for every process. So git is asked once each time
// `staging` or the tree moves. One that fails leaves the tree's own text, and that is not kept.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use karo_os::{file_swap, newest, objects, ref_tips, sha1};
use karo_text::names::STAGING;
use karo_text::settings_file::{self, SWITCHES};
use serde_json::{Map, Value};

// How a file's text is read, and how one entry of it is put in, or taken out where there is none.
pub(super) struct Form {
    pub read: fn(&str) -> Option<Map<String, Value>>,
    pub put: fn(&str, &str, Option<&Value>) -> Option<String>,
}

// The switches' record, TOML.
const TOML: Form = Form {
    read: |text| settings_file::entries(text).ok(),
    put: |text, name, entry| settings_file::with(text, name, entry.and_then(Value::as_object)).ok(),
};

// What is kept of one file: the two commits and the tree's own text it was made of, and the text made. The own text stands whole, since a
// ranking asks the record 143 times and a hash of it at each ask was a thirtieth of the ranking's work (S1002).
struct Kept {
    commits: (String, String),
    own: String,
    text: String,
}

thread_local! {
    static KEPT: RefCell<HashMap<PathBuf, Kept>> = RefCell::default();
}

// The record's text `own` of the tree `clone`, with what `staging` has set since.
#[must_use]
pub fn record(clone: &Path, own: String) -> String {
    text(clone, SWITCHES, own, &TOML)
}

// The text `own` of the file `rel` of the tree `root`, with each entry that is behind `staging` made `staging`'s.
// PROCESS: TASK_TICK_BRANCH.waits_read_develop
pub(super) fn text(root: &Path, rel: &str, own: String, form: &Form) -> String {
    // a folder that only looks like a tree, as a test's may, is asked nothing
    if !karo_text::layout::common_dir(root).is_some_and(|c| c.join("HEAD").is_file()) {
        return own;
    }
    let at = |name: &str| ref_tips::id(root, name);
    let Some((head, tip)) = at("HEAD").zip(at(*STAGING)).filter(|(h, t)| h != t) else {
        return own;
    };
    let path = root.join(rel);
    let commits = (head, tip);
    let same = |k: &&Kept| k.commits == commits && k.own == own;
    let known = KEPT.with_borrow(|k| k.get(&path).filter(same).map(|k| k.text.clone()));
    if let Some(text) = known {
        return text;
    }
    let (head, tip) = &commits;
    let of = format!("{head} {tip} {}", sha1::hex(own.as_bytes()));
    let file = kept_at(root, rel);
    let stored = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
    let stored = stored.and_then(|s| Some(s.strip_prefix(&of)?.strip_prefix('\n')?.to_owned()));
    let text = match stored {
        Some(text) => text,
        None => {
            let Some(text) = made(root, rel, &own, form, head, tip) else {
                return own;
            };
            if let Some(file) = file {
                let _ = file.parent().map(std::fs::create_dir_all);
                let _ = file_swap::put(&file, format!("{of}\n{text}").as_bytes());
            }
            text
        }
    };
    let kept = Kept {
        commits,
        own,
        text: text.clone(),
    };
    KEPT.with_borrow_mut(|k| k.insert(path, kept));
    text
}

// Where the text made of the file `rel` is kept, a file for each tree asked of.
fn kept_at(root: &Path, rel: &str) -> Option<PathBuf> {
    let common = karo_text::layout::common_dir(root)?;
    let name = format!("followed-{}-{rel}", root.file_name()?.to_str()?);
    Some(
        common
            .join(karo_base::kept_file::CACHE)
            .join(name.replace('/', "-")),
    )
}

// [`text`] asked of git. None where git fails, or where the tree's own text does not parse.
fn made(root: &Path, rel: &str, own: &str, form: &Form, head: &str, tip: &str) -> Option<String> {
    let mine = (form.read)(own)?;
    // each commit's line of the file: `:<mode> <mode> <id before> <id after> <status><tab><path>`, a merge's against each parent
    let since = format!("{head}..{tip}");
    let log = [
        "log",
        "-m",
        "--raw",
        "--no-abbrev",
        "--no-renames",
        "--format=",
    ];
    let said = newest::git(root, &[&log[..], &[&since, "--", rel]].concat())?;
    let mut ids: Vec<&str> = said
        .lines()
        .flat_map(|l| l.split(' ').skip(2).take(2))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Some(own.to_owned());
    }
    let asked: String = ids.iter().map(|id| format!("{id}\n")).collect();
    let mut held = texts(&objects::batch(root, format!("{tip}:{rel}\n{asked}"))?).into_iter();
    // a file that `staging` took away, or moved, or broke, says nothing of its settings: the tree's own, and no git asked again
    let Some(now) = held.next()?.and_then(|t| (form.read)(&t)) else {
        return Some(own.to_owned());
    };
    // a commit without the file held each setting at its default
    let read = |t: Option<String>| t.map_or_else(|| Some(Map::new()), |t| (form.read)(&t));
    let was: Vec<Map<String, Value>> = held.filter_map(read).collect();
    let mut names: Vec<&String> = now.keys().chain(mine.keys()).collect();
    names.extend(was.iter().flat_map(Map::keys));
    let mut text = own.to_owned();
    let mut asked = std::collections::HashSet::new();
    for name in names.into_iter().filter(|n| asked.insert(*n)) {
        let (ours, theirs) = (mine.get(name), now.get(name));
        if ours != theirs && was.iter().any(|w| w.get(name) == ours) {
            text = (form.put)(&text, name, theirs)?;
        }
    }
    Some(text)
}

// The texts `git cat-file --batch` printed in `said`, in order; None for an object that is not there.
fn texts(mut said: &[u8]) -> Vec<Option<String>> {
    let mut all = Vec::new();
    while let Some(end) = said.iter().position(|b| *b == b'\n') {
        let head = String::from_utf8_lossy(&said[..end]).into_owned();
        said = &said[end + 1..];
        let size = head
            .rsplit(' ')
            .next()
            .and_then(|n| n.parse::<usize>().ok());
        all.push(size.map(|size| {
            let (body, rest) = said.split_at(size.min(said.len()));
            // past the line end git prints after a body
            said = rest.get(1..).unwrap_or_default();
            String::from_utf8_lossy(body).into_owned()
        }));
    }
    all
}

#[cfg(test)]
mod tests;

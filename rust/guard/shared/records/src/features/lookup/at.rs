// The lookup's two readers: a working tree's files, or a revision's through git.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use karo_text::py_text::is_standalone;

use super::words::same_standalone;
use super::{At, Feature, Folder, FEATURES, SPECS, STANDALONE};
use crate::features::recent::{is_id, Recent};
use crate::features::tasks;
use crate::features::tasks::{blobs, listed};

impl fmt::Display for At<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            At::Tree(_) => f.write_str("in this tree"),
            At::Rev(_, rev) => write!(f, "at {rev}"),
        }
    }
}

// A folder of features or of standalone tasks, from the root.
fn folder_path(folder: Folder, kind: &str) -> String {
    format!("{SPECS}/{}/{kind}", folder.name())
}

// The names in directory `dir` of a working tree, each with whether it is a directory; none where it is none.
pub(super) fn entries(dir: &Path) -> Vec<(String, bool)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            // the listing says what most entries are; only a link is followed, a read of the disk for each
            let dir = match e.file_type() {
                Ok(t) if !t.is_symlink() => t.is_dir(),
                _ => e.path().is_dir(),
            };
            (name, dir)
        })
        .collect()
}

// [`ls_tree`] of one word, for a test of its failure to start.
#[cfg(test)]
pub(super) fn entries_at(dir: &Path, rev: &str, word: &str) -> Result<Vec<(String, bool)>, String> {
    ls_tree(dir, rev, &[word])
}

// `git ls-tree -z <words>` under `dir`, the revision `rev` among the words: each entry's path, with whether it is a directory.
fn ls_tree(dir: &Path, rev: &str, words: &[&str]) -> Result<Vec<(String, bool)>, String> {
    let mut git = Command::new("git");
    // `--full-tree`: paths from the root wherever under it `dir` stands
    git.arg("-C")
        .arg(dir)
        .args(["ls-tree", "-z", "--full-tree"])
        .args(words);
    // its start retried, as the revision's other reads are
    let out = karo_os::spawn::output(&mut git);
    if !out.as_ref().is_ok_and(|o| o.status.success()) {
        listed::failed();
    }
    let out = out.map_err(|e| format!("git cannot list {rev}: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(format!("git cannot list {rev}: {why}"));
    }
    Ok(entries_of(&String::from_utf8_lossy(&out.stdout), '\0'))
}

// The entries `git ls-tree` prints, `<mode> <type> <oid>\t<path>` each, `end` after every one.
fn entries_of(said: &str, end: char) -> Vec<(String, bool)> {
    let rows = said.split(end).filter_map(|line| line.split_once('\t'));
    rows.map(|(head, path)| (path.to_owned(), head.contains(" tree ")))
        .collect()
}

// The features of the spec root `specs` as a working tree holds them, in number order, their paths from the root.
pub(super) fn tree_features(specs: &Path) -> Vec<Feature> {
    let mut found = Vec::new();
    for folder in Folder::ALL {
        let within = entries(&specs.join(folder.name()).join(FEATURES));
        let dirs = within.into_iter().filter(|(_, dir)| *dir);
        found.extend(dirs.map(|(name, _)| moved(folder, name)));
    }
    in_order(found)
}

fn moved(folder: Folder, name: String) -> Feature {
    Feature {
        path: format!("{}/{name}", folder_path(folder, FEATURES)),
        name,
        folder,
    }
}

// By number, then by name; a name that opens with no number last.
fn in_order(mut found: Vec<Feature>) -> Vec<Feature> {
    found.sort_by_cached_key(|f| {
        let end = f.name.bytes().take_while(u8::is_ascii_digit).count();
        let n = f.name[..end].parse().unwrap_or(u64::MAX);
        (n, f.name.clone(), f.path.clone())
    });
    found
}

type OfCommits = Recent<(PathBuf, String), Rc<Vec<Feature>>>;

thread_local! {
    // The features of the commits last asked by their ids, by the directory and the id: a filing asks both its ends for each feature it moves.
    // PROCESS: NONE
    static OF_COMMITS: RefCell<OfCommits> = const { RefCell::new(Recent::new()) };
}

// The features of `rev`, in number order, a commit's kept: a branch's too while a reading of the branches stands, as the commit it stood at.
fn rev_features(dir: &Path, rev: &str) -> Result<Vec<Feature>, String> {
    let rev = &karo_os::ref_tips::pinned(dir, rev);
    if !is_id(rev) {
        return listed_features(dir, rev);
    }
    let key = (dir.to_path_buf(), rev.to_owned());
    if let Some(kept) = OF_COMMITS.with_borrow_mut(|k| k.get(&key)) {
        return Ok(kept.to_vec());
    }
    let found = listed_features(dir, rev)?;
    OF_COMMITS.with_borrow_mut(|k| k.put(key, Rc::new(found.clone())));
    Ok(found)
}

// The features of `rev`, in number order: by the two folders' own objects, else by one `git ls-tree`.
fn listed_features(dir: &Path, rev: &str) -> Result<Vec<Feature>, String> {
    let folders = Folder::ALL.map(|f| (f, format!("{}/", folder_path(f, FEATURES))));
    let homes = folders.each_ref().map(|(_, at)| at.clone());
    let listed = match karo_os::objects::listed(dir, rev, &homes) {
        Some(lines) => entries_of(&lines, '\n'),
        // a folder that is not there, or no such commit: git says it
        None => ls_tree(dir, rev, &[rev, &homes[0], &homes[1]])?,
    };
    let mut found = Vec::new();
    for (path, _) in listed.iter().filter(|(_, is_dir)| *is_dir) {
        for (folder, at) in &folders {
            if let Some(name) = path.strip_prefix(at) {
                found.push(moved(*folder, name.to_owned()));
            }
        }
    }
    Ok(in_order(found))
}

impl At<'_> {
    // Every feature, in number order.
    pub(in crate::features) fn listed(self) -> Result<Vec<Feature>, String> {
        match self {
            At::Tree(root) => Ok(tree_features(&root.join(SPECS))),
            At::Rev(dir, rev) => rev_features(dir, rev),
        }
    }

    // Whether the path `rel`, from the root, stands.
    pub(super) fn holds(self, rel: &str) -> Result<bool, String> {
        match self {
            At::Tree(root) => Ok(root.join(rel).exists()),
            At::Rev(dir, rev) => Ok(!ls_tree(dir, rev, &[rev, rel])?.is_empty()),
        }
    }

    // The files `rels` of directory `d`, from the root: each one's text, none where it does not stand.
    pub(in crate::features) fn texts(
        self,
        d: &str,
        rels: &[String],
    ) -> HashMap<String, Option<String>> {
        let root = match self {
            At::Tree(root) => root.join(d),
            At::Rev(dir, rev) => return blobs(dir, rev, d, rels),
        };
        let text = |r: &String| {
            let bytes = std::fs::read(root.join(r)).ok()?;
            Some(karo_text::lossy::owned(bytes))
        };
        rels.iter().map(|r| (r.clone(), text(r))).collect()
    }

    // The files of directory `d`, from the root, and of its `closed/`: each one's path from `d`, in order.
    pub(in crate::features) fn files_of(self, d: &str) -> Result<Vec<String>, String> {
        let closed = format!("{}/", Folder::Closed.name());
        let mut found: Vec<String> = match self {
            At::Tree(root) => ["", &closed]
                .into_iter()
                .flat_map(|under| {
                    let files = entries(&root.join(d).join(under)).into_iter();
                    files
                        .filter(|(_, dir)| !dir)
                        .map(move |(n, _)| format!("{under}{n}"))
                })
                .collect(),
            At::Rev(..) => {
                let under = format!("{d}/");
                self.under(std::slice::from_ref(&under))?
                    .iter()
                    .map(|p| p.strip_prefix(&under).unwrap_or(p).to_owned())
                    .filter(|p| !p.strip_prefix(&closed).unwrap_or(p).contains('/'))
                    .collect()
            }
        };
        found.sort();
        Ok(found)
    }

    // The files anywhere under the directories `dirs` of a revision, each path from the root, by a kept listing of the spec root
    // ([`listed::under`]), else by one `git ls-tree`; none for a tree.
    pub(in crate::features) fn under(self, dirs: &[String]) -> Result<Vec<String>, String> {
        let At::Rev(dir, rev) = self else {
            return Ok(Vec::new());
        };
        // asked for no path, git lists the whole tree: a ranking with nothing left to load read every `.md` of the spec root, 70 MB
        if dirs.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(found) = listed::under(dir, rev, dirs) {
            return Ok(found);
        }
        let mut words = vec!["-r", rev];
        words.extend(dirs.iter().map(String::as_str));
        let found = ls_tree(dir, rev, &words)?;
        Ok(found.into_iter().map(|(path, _)| path).collect())
    }

    // The directories [`Self::files_of`] finds task files in: feature `home`'s `tasks/`, whose own `closed/` tells the open ones from
    // the closed, or with none the two folders of standalone tasks, each with which it is.
    pub(in crate::features) fn task_dirs(home: Option<&Feature>) -> Vec<(String, Option<Folder>)> {
        match home {
            Some(f) => vec![(format!("{}/{}", f.path, tasks::DIR), None)],
            None => Folder::ALL
                .map(|f| (folder_path(f, STANDALONE), Some(f)))
                .to_vec(),
        }
    }

    // What `make` gives as the reader `what`'s of this: of a revision once a reading ([`karo_os::made`]), where git answered it, and of a
    // tree, whose files may change, each time.
    pub(super) fn of_commit<T: 'static>(
        self,
        what: &'static str,
        make: impl FnOnce() -> T,
    ) -> Rc<T> {
        match self {
            At::Tree(_) => Rc::new(make()),
            At::Rev(dir, rev) => {
                let at = karo_os::ref_tips::pinned(dir, rev);
                karo_os::made::of_commit(what, &at, || listed::whole(make))
            }
        }
    }

    // Where the standalone task `id` stands: its path from the root and its folder, every place. The names are listed once for every task
    // looked for: a ranking looks for 48, each among 3,000 names (S1002).
    pub(super) fn standalone(self, id: &str) -> Result<Vec<(String, Folder)>, String> {
        let names = self.of_commit("the standalone tasks' names", || self.standalone_names());
        let names = names.as_ref().as_ref().map_err(String::clone)?;
        let own = |path: &str| same_standalone(path.rsplit('/').next().unwrap_or_default(), id);
        let found = names.iter().filter(|(path, _)| own(path));
        Ok(found
            .map(|(path, folder)| (format!("{path}.md"), *folder))
            .collect())
    }

    // Every standalone task's file, its path from the root less its `.md`, and its folder.
    fn standalone_names(self) -> Result<Vec<(String, Folder)>, String> {
        let mut found = Vec::new();
        for folder in Folder::ALL {
            let dir = folder_path(folder, STANDALONE);
            let names = self.files_of(&dir)?;
            let own = names.iter().filter_map(|n| n.strip_suffix(".md"));
            let own = own.filter(|n| is_standalone(n));
            found.extend(own.map(|n| (format!("{dir}/{n}"), folder)));
        }
        Ok(found)
    }
}

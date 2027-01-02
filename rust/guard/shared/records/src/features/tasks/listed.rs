// A REVISION'S SPEC FILES READ BY OBJECT ID. Asked for `<rev>:<path>`, git reads the revision's trees again from the top for each
// name, about 1.2 ms a name with some 440 features under `specs/`: 2,999 names took 3.7 s of processor time where one listing of the
// whole spec root took 0.05 s and the same files by their ids 1.2 s (docs/process/audits/spec-names-listed.md). One ranking asked
// thousands of names, each file in the three places a feature may stand.
//
// So a call that asks many names lists the spec root once and reads its files by id. What is kept in the process answers later calls:
// the listing under the id of the tree it lists, asked of git at every call, or once a ranking (`karo_os::ref_tips`), so that a moved
// branch is seen, and each file's text under its own id. An id names its content, so neither can go stale; both are dropped as the listings that name them are replaced. Of the
// commits asked by their ids the last few listings are kept (`recent.rs`), so that a filing's two ends, read in turn, are listed once each.

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};

use crate::features::recent::{is_id, Recent};
use crate::features::task_file::Listed;
use karo_os::ref_tips;

// The names from which a call lists the spec root rather than asks git by name: a listing and its `rev-parse` cost about what 48 names
// do (0.06 s against 1.2 ms a name, 2026-12-24). A GUESS knob: it moves cost alone, the texts read are the same.
// PROCESS: GUESS
pub const LIST_FROM: usize = 48;

// Each file of a spec root, its path from there to its object's id: in order, so that a folder's are found without the others, as a pick asks
// for them for every open feature (S3558).
type Files = BTreeMap<String, String>;

// The files of `files` whose paths open with one of `dirs`.
fn within<'a>(
    files: &'a Files,
    dirs: &'a [String],
) -> impl Iterator<Item = (&'a String, &'a String)> + 'a {
    dirs.iter().flat_map(|d| {
        let from = files.range::<str, _>((Bound::Included(d.as_str()), Bound::Unbounded));
        from.take_while(move |(p, _)| p.starts_with(d.as_str()))
    })
}

// A listing with the id of the tree it lists.
type Listing = (String, Arc<Files>);

struct Kept {
    // By the directory git runs in and the revision's name.
    listings: BTreeMap<(PathBuf, String), Listing>,
    // Of commits asked by their ids, by the directory and the id of the tree listed.
    commits: Recent<(PathBuf, String), Listing>,
    texts: BTreeMap<String, Arc<str>>,
    // The standalone tasks' files as read ([`tasks`]), each by its object's id.
    tasks: BTreeMap<String, Arc<Listed>>,
    // What a reader took out of a file ([`rows`]), each reader's own, by its object's id.
    rows: [BTreeMap<String, Arc<str>>; 2],
    // What a reader made of a spec root ([`of_root`]), by the root's id and the reader's own words.
    made: BTreeMap<(String, String), String>,
}

const fn nothing() -> Mutex<Kept> {
    Mutex::new(Kept {
        listings: BTreeMap::new(),
        commits: Recent::new(),
        texts: BTreeMap::new(),
        tasks: BTreeMap::new(),
        rows: [BTreeMap::new(), BTreeMap::new()],
        made: BTreeMap::new(),
    })
}

#[cfg(not(test))]
static KEPT: Mutex<Kept> = nothing();

// In this crate's test build what is kept is the thread's own: the commits other tests ask beside it would push a test's listings out of
// the last few between two of its reads.
#[cfg(test)]
thread_local! {
    // PROCESS: NONE (a test build's store)
    static KEPT: Mutex<Kept> = const { nothing() };
}

thread_local! {
    // How many reads of a revision git has failed on this thread. One that failed reads as a file or a feature that is not there, so
    // what was made over it is not kept ([`of_root`]); another thread's failure says nothing of this one's reading.
    // PROCESS: NONE
    static FAILED: Cell<usize> = const { Cell::new(0) };
}

// Said by a reader of a revision whose git failed.
pub(in crate::features) fn failed() {
    FAILED.set(FAILED.get() + 1);
}

// What `read` gives, and whether no git failed under it.
pub(in crate::features) fn whole<T>(read: impl FnOnce() -> T) -> (T, bool) {
    let before = FAILED.get();
    let given = read();
    (given, FAILED.get() == before)
}

fn kept<T>(f: impl FnOnce(&mut Kept) -> T) -> T {
    let with = |kept: &Mutex<Kept>| f(&mut kept.lock().unwrap_or_else(PoisonError::into_inner));
    #[cfg(not(test))]
    return with(&KEPT);
    #[cfg(test)]
    KEPT.with(with)
}

impl Kept {
    fn all(&self) -> impl Iterator<Item = &Listing> {
        let commits = self.commits.iter().map(|(_, l)| l);
        self.listings.values().chain(commits)
    }

    // Whether a listing is kept that may be `rev`'s: its own by its name, or any there where it is a commit's id.
    fn may_hold(&self, dir: &Path, rev: &str) -> bool {
        if is_id(rev) {
            let named = self.listings.keys().any(|(d, _)| d == dir);
            named || self.commits.iter().any(|((d, _), _)| d == dir)
        } else {
            let key = (dir.to_path_buf(), rev.to_owned());
            self.listings.contains_key(&key)
        }
    }

    fn keep(&mut self, dir: &Path, rev: &str, listing: Listing) {
        let dir = dir.to_path_buf();
        if is_id(rev) {
            self.commits.put((dir, listing.0.clone()), listing);
        } else {
            self.listings.insert((dir, rev.to_owned()), listing);
        }
    }

    // The texts and the readings that no listing kept names, dropped.
    fn drop_unnamed(&mut self) {
        let lists: Vec<Listing> = self.all().cloned().collect();
        let named: HashSet<&String> = lists.iter().flat_map(|l| l.1.values()).collect();
        self.texts.retain(|id, _| named.contains(id));
        self.tasks.retain(|id, _| named.contains(id));
        for rows in &mut self.rows {
            rows.retain(|id, _| named.contains(id));
        }
        let roots: HashSet<&String> = lists.iter().map(|l| &l.0).collect();
        self.made.retain(|(id, _), _| roots.contains(id));
    }
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = karo_os::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).ok()?;
    let said = out.status.success().then_some(out.stdout)?;
    Some(karo_text::lossy::owned(said))
}

// The id of `rev`'s spec root, asked once a ranking ([`ref_tips`]); none where it has none.
fn root(dir: &Path, rev: &str) -> Option<String> {
    ref_tips::id(dir, &format!("{}:specs", ref_tips::pinned(dir, rev)))
}

// What `read` makes of `rev`'s spec root alone, told from other readers' by `what`: kept while a listing of that root is, so that a text
// one ranking asks for many times is put together once. With no listing kept it is read each time. `read` is given the revision to read:
// the commit `rev` stands at where its text is kept, so that a branch that moves meanwhile gives no text of another root. A branch's root
// is listed first where the listing kept is of an older one: a commit's id asked for few names is not listed ([`files`]), so each text made
// after a move was read by git itself, and none was kept.
pub fn of_root(dir: &Path, rev: &str, what: &str, read: impl FnOnce(&str) -> String) -> String {
    let found = kept(|k| k.may_hold(dir, rev))
        .then(|| ref_tips::id(dir, rev))
        .flatten()
        .and_then(|at| Some((root(dir, &at)?, at)));
    let Some((id, at)) = found else {
        return read(rev);
    };
    let key = (id, what.to_owned());
    if let Some(text) = kept(|k| k.made.get(&key).cloned()) {
        return text;
    }
    let (text, good) = whole(|| {
        if !is_id(rev) {
            let _ = listing(dir, rev, &key.0, true);
        }
        read(&at)
    });
    if good {
        kept(|k| {
            if k.all().any(|l| l.0 == key.0) {
                k.made.insert(key, text.clone());
            }
        });
    }
    text
}

// The files of `rev`'s spec root, where a call that asks `names` names is served by a listing; none where it asks git by name.
fn files(dir: &Path, rev: &str, names: usize) -> Option<Arc<Files>> {
    let many = names >= LIST_FROM;
    if !many && !kept(|k| k.may_hold(dir, rev)) {
        return None;
    }
    listing(dir, rev, &root(dir, rev)?, many || !is_id(rev))
}

// The files of the spec root whose id is `root`, kept as `rev`'s: by a listing kept of that tree under any name, else, where git is to be
// asked (`ask`), by git's. None where neither gives one.
fn listing(dir: &Path, rev: &str, root: &str, ask: bool) -> Option<Arc<Files>> {
    let same = kept(|k| k.all().find(|l| l.0 == root).cloned());
    if let Some(listing) = same {
        let files = Arc::clone(&listing.1);
        kept(|k| k.keep(dir, rev, listing));
        return Some(files);
    }
    if !ask {
        return None;
    }
    // the branch's own of before its move; a commit asked by its id has none
    let key = (dir.to_path_buf(), rev.to_owned());
    let last = kept(|k| k.listings.get(&key).cloned());
    let listed = || {
        let listed = git(dir, &["ls-tree", "-r", "-z", "--full-tree", root])?;
        // `<mode> <type> <oid>\t<path>`
        let blob = |line: &str| {
            let (head, path) = line.split_once('\t')?;
            let (_, id) = head.split_once(" blob ")?;
            Some((path.to_owned(), id.to_owned()))
        };
        Some(listed.split('\0').filter_map(blob).collect())
    };
    let files: Files = last.and_then(|l| moved(dir, &l, root)).or_else(listed)?;
    let files = Arc::new(files);
    kept(|k| {
        k.keep(dir, rev, (root.to_owned(), Arc::clone(&files)));
        k.drop_unnamed();
    });
    Some(files)
}

// The files of the spec root `root`, made of the listing `last` of another by what differs between the two: a hand-in moves a file or two of
// some thousands, and git goes into the folders that differ alone (S3579). None where git cannot say.
// PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches
fn moved(dir: &Path, last: &Listing, root: &str) -> Option<Files> {
    let diff = [
        "diff-tree",
        "-r",
        "-z",
        "--raw",
        "--no-abbrev",
        "--no-renames",
    ];
    let said = git(dir, &[&diff[..], &[&last.0, root]].concat())?;
    let mut files = Files::clone(&last.1);
    // `:<mode> <mode> <id before> <id after> <status>`, then the path
    let mut words = said.split_terminator('\0');
    while let Some(head) = words.next() {
        let path = words.next()?;
        let told: Vec<&str> = head.split(' ').collect();
        let [_, mode, _, id, _] = told[..] else {
            return None;
        };
        // taken away, or another repository's commit, which is no file
        if matches!(mode, "000000" | "160000") {
            files.remove(path);
        } else {
            files.insert(path.to_owned(), id.to_owned());
        }
    }
    Some(files)
}

// What a path of the spec root's listing opens with where it stands in the directory `path`, from the repository's root: "" for the spec
// root itself, none where `path` is outside it.
pub(super) fn own(path: &str) -> Option<String> {
    let rest = path.trim_end_matches('/').strip_prefix("specs")?;
    if rest.is_empty() {
        return Some(String::new());
    }
    Some(format!("{}/", rest.strip_prefix('/')?))
}

// The files anywhere under the directories `dirs`, each path from the repository's root, in order, as a kept listing of `rev`'s spec root
// has them; none at all where none is kept or a directory is outside it, and git is to be asked.
pub(in crate::features) fn under(dir: &Path, rev: &str, dirs: &[String]) -> Option<Vec<String>> {
    let own: Vec<String> = dirs.iter().map(|d| own(d)).collect::<Option<_>>()?;
    let files = files(dir, rev, 0)?;
    let found = within(&files, &own).map(|(p, _)| format!("specs/{p}"));
    let mut found: Vec<String> = found.collect();
    found.sort_unstable();
    found.dedup();
    Some(found)
}

// What tells the files anywhere under the directories `dirs` of `rev`'s spec root from others: each one's path and its object's id, in
// order. The same for as long as none of them moves, whatever else does; none where git lists no `rev` or there is no such file.
pub(in crate::features) fn stamp(dir: &Path, rev: &str, dirs: &[String]) -> Option<String> {
    let own: Vec<String> = dirs.iter().map(|d| own(d)).collect::<Option<_>>()?;
    let files = listing(dir, rev, &root(dir, rev)?, true)?;
    let found = within(&files, &own).map(|(p, id)| format!("{p} {id}\n"));
    let mut found: Vec<String> = found.collect();
    found.sort_unstable();
    found.dedup();
    (!found.is_empty()).then(|| found.concat())
}

// The files `rels` of `rev`'s spec root under `dir`, each `None` where it holds none; none at all where the call is to ask git by name:
// it asks few names with no listing kept, or git gave no listing.
pub(super) fn read(
    dir: &Path,
    rev: &str,
    rels: &[impl AsRef<str>],
) -> Option<HashMap<String, Option<String>>> {
    read_named(
        dir,
        rev,
        &rels.iter().map(AsRef::as_ref).collect::<Vec<_>>(),
    )
}

// [`read`], in one body for every type its names come in.
fn read_named(dir: &Path, rev: &str, rels: &[&str]) -> Option<HashMap<String, Option<String>>> {
    let files = files(dir, rev, rels.len())?;
    let mut texts: HashMap<&str, Arc<str>> = HashMap::new();
    let mut asked: Vec<&str> = Vec::new();
    kept(|k| {
        for id in rels.iter().filter_map(|r| files.get(*r)) {
            match k.texts.get(id) {
                Some(t) => _ = texts.insert(id, Arc::clone(t)),
                None => asked.push(id),
            }
        }
    });
    asked.sort_unstable();
    asked.dedup();
    if !asked.is_empty() {
        let mut got = stored::texts(dir, &asked, &files, stored::MANY, &|ids| {
            let mut got = ids.iter().map(|id| ((*id).to_owned(), None)).collect();
            super::batch(dir, &mut got, ids, &str::to_owned);
            got
        });
        kept(|k| {
            for id in asked {
                if let Some(text) = got.remove(id).flatten() {
                    let text: Arc<str> = text.into();
                    k.texts.insert(id.to_owned(), Arc::clone(&text));
                    texts.insert(id, text);
                }
            }
        });
    }
    let text = |r: &str| texts.get(files.get(r)?.as_str()).map(|t| t.to_string());
    let read = rels.iter().copied();
    Some(read.map(|r| (r.to_owned(), text(r))).collect())
}

// The task files `paths` (each from the repository's root) of `rev`, in that order, each read once for its object's id, whichever revision
// asks: a hand-in moves `staging` by a file or two, and each reading after it parsed all 2,800 again (S3496). `parse` reads one path's text.
// A file kept so leaves its text with this alone, as it holds all of it a reader asks: its rulings' rows, which `rows_of` takes, are kept beside it
// for [`rows`], which read all 2,974 files of a ranking from git a second time for them (S1002). None where no listing of the revision is to
// be had.
pub(in crate::features) fn tasks(
    dir: &Path,
    rev: &str,
    paths: &[String],
    parse: &dyn Fn(&str, Option<String>) -> Listed,
    rows_of: &dyn Fn(&str, &str) -> String,
) -> Option<Vec<Arc<Listed>>> {
    let own = |p: &String| p.strip_prefix("specs/").map(str::to_owned);
    let rels: Vec<String> = paths.iter().map(own).collect::<Option<_>>()?;
    let files = files(dir, rev, paths.len())?;
    let of = |k: &Kept, (p, r): (&String, &String)| {
        let found = k.tasks.get(files.get(r)?)?;
        (found.path == *p).then(|| Arc::clone(found))
    };
    let had: Vec<Option<Arc<Listed>>> =
        kept(|k| paths.iter().zip(&rels).map(|at| of(k, at)).collect());
    let lacking = rels.iter().zip(&had).filter(|(_, f)| f.is_none());
    let lacking: Vec<String> = lacking.map(|(r, _)| r.clone()).collect();
    let mut texts = read(dir, rev, &lacking)?;
    let mut new = Vec::new();
    let given = paths.iter().zip(&rels).zip(had).map(|((path, rel), had)| {
        had.unwrap_or_else(|| {
            let text = texts.remove(rel).flatten();
            let rulings = text.as_deref().map(|text| rows_of(path, text));
            let task = Arc::new(parse(path, text));
            if let Some((id, rulings)) = files.get(rel).zip(rulings) {
                new.push((id.clone(), Arc::clone(&task), rulings));
            }
            task
        })
    });
    let given = given.collect();
    kept(|k| {
        for (id, task, rulings) in new {
            k.texts.remove(&id);
            k.rows[Rows::Rulings as usize].insert(id.clone(), rulings.into());
            k.tasks.insert(id, task);
        }
    });
    Some(given)
}

// The readers of [`rows`], whose takings are kept apart.
#[derive(Debug, Clone, Copy)]
pub(in crate::features) enum Rows {
    Rulings,
    Moves,
}

// What `of`, the reader `who`'s, takes, by path and text, out of each of the files `paths` (each from the repository's root) of `rev`, in that order: a file it
// lacks has "". Each file is read once for its object's id and its text not kept for this: few task files hold a ruling, and the texts of
// all 2,800, asked at every ranking, were 18 MB of the lane's runner (S3469). None where no listing of the revision is to be had.
pub(in crate::features) fn rows(
    dir: &Path,
    rev: &str,
    paths: &[String],
    (who, of): (Rows, &dyn Fn(&str, &str) -> String),
) -> Option<Vec<Arc<str>>> {
    let who = who as usize;
    let rels: Vec<String> = paths
        .iter()
        .map(|p| p.strip_prefix("specs/").map(str::to_owned))
        .collect::<Option<_>>()?;
    let files = files(dir, rev, paths.len())?;
    let id = |rel: &String| files.get(rel);
    // what is still to read, and those whose text another reader keeps
    let (lacking, had): (Vec<String>, HashSet<&String>) = kept(|k| {
        let own = rels.iter().filter_map(|r| Some((r, id(r)?)));
        let own: Vec<_> = own.filter(|(_, i)| !k.rows[who].contains_key(*i)).collect();
        let had = own.iter().filter(|(_, i)| k.texts.contains_key(*i));
        let had = had.map(|(_, i)| *i).collect();
        (own.into_iter().map(|(r, _)| r.clone()).collect(), had)
    });
    let texts = read(dir, rev, &lacking)?;
    let all = paths.iter().zip(&rels);
    Some(kept(|k| {
        all.map(|(path, rel)| {
            let Some(id) = id(rel) else {
                return Arc::default();
            };
            if let Some(rows) = k.rows[who].get(id) {
                return Arc::clone(rows);
            }
            let Some(Some(text)) = texts.get(rel) else {
                return Arc::default();
            };
            let rows: Arc<str> = of(path, text).into();
            k.rows[who].insert(id.clone(), Arc::clone(&rows));
            if !had.contains(id) {
                k.texts.remove(id);
            }
            rows
        })
        .collect()
    }))
}

mod stored;
#[cfg(test)]
mod tests;

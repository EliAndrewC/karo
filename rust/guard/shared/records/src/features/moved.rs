// PROCESS: FEATURE_TASK_CAP.old_reference_followed
//
// WHERE A MOVED TASK STANDS NOW. A moved task's own file names every id it had before in its header, the last first
// (`moved-from: F489.T07, F477.T241`), written by the move tool (`make task-move`). A reader of a task reference asks [`resolve`], which
// finds the file that names it, open or closed. A task of a closed feature ticked while a task was a line says its old name on that line, in the
// feature's list ([`said`]). An unmoved task resolves to itself, and so does an old name that no file here has: its
// task went out of this project with its file, or never stood here.
//
// Read once a process for each root ([`moves`]): a reader resolving many references reads the headers once. They are those of the tree asked
// of: a move the tree does not hold would lead to a task it lacks. The pick, which reads the tasks at the branches, asks [`newest`]. A word
// of the field that names no task moves nothing, so that a reader never fails on one. A loop, which the move refuses to write
// ([`would_loop`]), stops [`follow`] where a reference first comes round again, never spinning.

use std::collections::{BTreeMap, BTreeSet};
use std::io::BufRead as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use karo_text::names::{STAGING, STANDALONE};

use super::lookup::At;
use super::task_view::MOVED_FROM;
use super::tasks::{self, listed};

// A task as a reader names it across features: its feature's key and its id: `("477", "T241")`, and `("standalone", "S123")` of a
// standalone one, whose key is [`STANDALONE`] here as for every reader.
pub type Reference = (String, String);

// A task moved from `from`, which its file at `to` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub from: Reference,
    pub to: Reference,
}

// `477 T241` read as a reference: a feature number and a task id, one space between. A standalone task is its id alone, `S123`, its
// key [`STANDALONE`]: a feature's open task may be moved to a standalone one.
fn reference(text: &str) -> Option<Reference> {
    if super::lookup::is_standalone(text) {
        return Some((STANDALONE.to_owned(), text.to_owned()));
    }
    let (feature, task) = text.split_once(' ')?;
    let digits = !feature.is_empty() && feature.bytes().all(|b| b.is_ascii_digit());
    (digits && karo_text::py_text::is_feature_task(task))
        .then(|| (feature.to_owned(), task.to_owned()))
}

// Is `inside`, what a parenthesis on a task's line holds, a moved task's old reference: `moved from 477 T241` as the move tool writes it, or
// an earlier move's `470 T86`?
#[must_use]
pub fn is_old_reference(inside: &str) -> bool {
    reference(inside.strip_prefix("moved from ").unwrap_or(inside)).is_some()
}

// The whole id `F477.T241` or `S123` read as a reference.
fn whole(id: &str) -> Option<Reference> {
    match id.strip_prefix('F').and_then(|rest| rest.split_once('.')) {
        Some((feature, task)) => reference(&format!("{feature} {task}")),
        None => reference(id).filter(|(key, _)| key == STANDALONE),
    }
}

// The whole ids that the value `names` of a header's `moved-from` holds, in its order.
#[must_use]
pub fn named(names: &str) -> Vec<&str> {
    let words = names.split(|c: char| c == ',' || c.is_whitespace());
    words.filter(|w| whole(w).is_some()).collect()
}

// The moves that the value `names` of `moved-from` in the file of the task `own` (`F489.T07`, `S123`) says, the earliest name first.
#[must_use]
pub fn of_header(own: &str, names: &str) -> Vec<Move> {
    let Some(to) = whole(own) else {
        return Vec::new();
    };
    let mut from: Vec<Reference> = named(names).into_iter().filter_map(whole).collect();
    from.reverse();
    let of = |from| Move {
        from,
        to: to.clone(),
    };
    from.into_iter().map(of).collect()
}

// The value of `moved-from` in the header that opens `lines`, "" where it has none: no line past the header is read.
fn field(lines: impl Iterator<Item = String>) -> String {
    let inside = lines.skip(1).take_while(|l| l.trim_end() != "---");
    let mut own = inside.filter_map(|l| {
        let value = l.strip_prefix(MOVED_FROM)?.strip_prefix(':')?;
        Some(super::task_file::unquoted(value.trim()).to_owned())
    });
    own.next().unwrap_or_default()
}

// The id of the task whose file the path `path` from the root is, none for a path that is no task's file.
fn own_id(path: &str) -> Option<&str> {
    let (dir, name) = path.rsplit_once('/')?;
    let homes = ["/standalone-tasks", "/tasks", "/tasks/closed"];
    let id = name.strip_suffix(".md")?;
    (homes.iter().any(|h| dir.ends_with(h)) && whole(id).is_some()).then_some(id)
}

// The number of the feature whose list of tasks ticked as lines the path `path` from the root is, none for any other path.
fn list_of(path: &str) -> Option<&str> {
    let (_, rest) = path.split_once("/features/")?;
    let (feature, file) = rest.split_once('/')?;
    let part = file.strip_prefix(LISTS).and_then(|f| f.strip_prefix('/'));
    let list =
        matches!(file, tasks::OPEN | tasks::DONE) || part.is_some_and(|f| f.ends_with(".md"));
    feature.split('-').next().filter(|_| list)
}

// The directory of a feature's ticked lines cut into parts, feature-relative.
const LISTS: &str = "archive/tasks-done";

// What the file `path` of `lines` says of moves, a line for each task, its id, a tab and its old names: a task's own file by its header, and a
// list by each line that gives its task's old name right after its id, `- [x] T45 (moved from 477 T739) a title`.
fn said(path: &str, lines: impl Iterator<Item = String>) -> String {
    if let Some(own) = own_id(path) {
        let names = field(lines);
        return if names.is_empty() {
            names
        } else {
            format!("{own}\t{names}\n")
        };
    }
    let Some(number) = list_of(path) else {
        return String::new();
    };
    let moved = lines.filter_map(|line| {
        let id = tasks::line_id(&line)?;
        let (_, after) = line.split_once(id)?;
        let (old, _) = after.strip_prefix(" (moved from ")?.split_once(')')?;
        let (feature, task) = reference(old)?;
        let old = if feature == STANDALONE {
            task
        } else {
            format!("F{feature}.{task}")
        };
        Some(format!("F{number}.{id}\t{old}\n"))
    });
    moved.collect()
}

// Every move that the task files of `at` say, open and closed, and the lists of tasks ticked while a task was a line, read now, in the order of
// the files' paths. A revision that cannot be read moves nothing.
#[must_use]
pub fn read(at: At) -> Vec<Move> {
    let said = match at {
        At::Tree(root) => tree_said(root),
        At::Rev(dir, rev) => rev_said(at, dir, rev),
    };
    let tasks = said
        .iter()
        .flat_map(|s| s.lines())
        .filter_map(|l| l.split_once('\t'));
    tasks
        .flat_map(|(own, names)| of_header(own, names))
        .collect()
}

// What each file of the tree `root` says ([`said`]).
fn tree_said(root: &Path) -> Vec<Arc<str>> {
    let at = At::Tree(root);
    let homes = at.listed().unwrap_or_default();
    let lists = homes.iter().map(|f| format!("{}/{LISTS}", f.path));
    let dirs = homes.iter().map(Some).chain([None]).flat_map(At::task_dirs);
    let files = dirs.map(|(dir, _)| dir).chain(lists).flat_map(|dir| {
        let names = at.files_of(&dir).unwrap_or_default().into_iter();
        names.map(move |n| format!("{dir}/{n}"))
    });
    let whole = homes
        .iter()
        .flat_map(|f| [tasks::OPEN, tasks::DONE].map(|l| format!("{}/{l}", f.path)));
    let files = files
        .chain(whole)
        .filter(|p| own_id(p).or(list_of(p)).is_some());
    let read = files.filter_map(|path| {
        let file = std::fs::File::open(root.join(&path)).ok()?;
        let lines = std::io::BufReader::with_capacity(2048, file).split(b'\n');
        let lines = lines.map_while(Result::ok).map(karo_text::lossy::owned);
        Some(said(&path, lines).into())
    });
    read.collect()
}

// [`tree_said`] of the revision `rev` under `dir`, each file read once a process for its object's id.
fn rev_said(at: At, dir: &Path, rev: &str) -> Vec<Arc<str>> {
    let homes = ["open", "closed"].map(|f| format!("specs/{f}/"));
    let mut paths = at.under(&homes).unwrap_or_default();
    paths.retain(|p| own_id(p).or(list_of(p)).is_some());
    let of = |path: &str, text: &str| said(path, text.lines().map(str::to_owned));
    let who = (listed::Rows::Moves, &of as &dyn Fn(&str, &str) -> String);
    if let Some(said) = listed::rows(dir, rev, &paths, who) {
        return said;
    }
    // few files, with no listing kept of the revision
    let names: Vec<String> = paths
        .iter()
        .map(|p| p["specs/".len()..].to_owned())
        .collect();
    let mut texts = at.texts("specs", &names);
    let texts = names
        .iter()
        .map(|n| texts.remove(n).flatten().unwrap_or_default());
    paths
        .iter()
        .zip(texts)
        .map(|(p, text)| of(p, &text).into())
        .collect()
}

static MAPS: LazyLock<Mutex<BTreeMap<PathBuf, Arc<Vec<Move>>>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

// The moves the tree `root` holds, read once a process ([`read`]).
#[must_use]
pub fn moves(root: &Path) -> Arc<Vec<Move>> {
    let mut maps = MAPS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Arc::clone(
        maps.entry(root.to_path_buf())
            .or_insert_with(|| Arc::new(read(At::Tree(root)))),
    )
}

// How long the newest moves are given again: the lane's runner lives for hours, and a task moved meanwhile would stand where it was. A GUESS.
// PROCESS: GUESS
const KEPT: Duration = Duration::from_secs(60);

type Kept = (Instant, Arc<Vec<Move>>);

// The moves of the project of the tree `root` as it now stands, whatever commit the tree was left at, kept for [`KEPT`]: the tree's own, then
// `staging`'s, whose word holds where the two send one name to two tasks. For a reader that takes the tasks from `staging` too.
// PROCESS: TASK_TICK_BRANCH.waits_read_develop
#[must_use]
pub fn newest(root: &Path) -> Arc<Vec<Move>> {
    newest_by(root, Instant::now())
}

// [`newest`] asked at `now`.
fn newest_by(root: &Path, now: Instant) -> Arc<Vec<Move>> {
    static NEWEST: LazyLock<Mutex<BTreeMap<PathBuf, Kept>>> =
        LazyLock::new(|| Mutex::new(BTreeMap::new()));
    let mut maps = NEWEST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    maps.retain(|_, (made, _)| now.duration_since(*made) < KEPT);
    let read = || {
        let mut all = read(At::Tree(root));
        if root.join(".git").exists() && karo_os::work_base::tiered(root) {
            let tip = karo_os::ref_tips::pinned(root, *STAGING);
            let theirs = read(At::Rev(root, &tip));
            all.retain(|m| !theirs.contains(m));
            all.extend(theirs);
        }
        (now, Arc::new(all))
    };
    Arc::clone(&maps.entry(root.to_path_buf()).or_insert_with(read).1)
}

// The references `start` passes through by `moves`, in turn, `start` first; the walk stops before a reference comes round again.
fn walk<'a>(moves: &'a [Move], start: &'a Reference) -> Vec<&'a Reference> {
    // looked up in the list, the last move of a reference holding: a map of them all, made at each walk, cost more than the walk
    let next = |at: &Reference| moves.iter().rev().find(|m| m.from == *at).map(|m| &m.to);
    let (mut path, mut seen) = (vec![start], BTreeSet::from([start]));
    while let Some(to) = next(path[path.len() - 1]) {
        if !seen.insert(to) {
            break;
        }
        path.push(to);
    }
    path
}

// Where `from` stands after every move of `moves` that names it, in turn; `None` where none moves it.
#[must_use]
pub fn follow(moves: &[Move], from: &Reference) -> Option<Reference> {
    let path = walk(moves, from);
    (path.len() > 1).then(|| path[path.len() - 1].clone())
}

// Every reference `moves` leads to `at`, each once, in the order of `moves`, `at` itself left out: the names a task had before it was moved there.
//
// It is walked back from `at`, and only what that reaches is followed: every reader of a task's old names asks it for each open task. With
// every move followed for each, a Stop took 12 to 41 s on 2026-12-25 and a builder's start over two minutes (934 moves).
fn before(moves: &[Move], at: &Reference) -> Vec<Reference> {
    // most tasks never moved: told by one pass that compares, where the walk below looks each line up twice
    if !moves.iter().any(|m| m.to == *at) {
        return Vec::new();
    }
    let mut reached = BTreeSet::from([at]);
    loop {
        let count = reached.len();
        for m in moves {
            if reached.contains(&m.to) {
                reached.insert(&m.from);
            }
        }
        if reached.len() == count {
            break;
        }
    }
    let mut once = BTreeSet::new();
    moves
        .iter()
        .map(|m| &m.from)
        .filter(|from| *from != at && reached.contains(from) && once.insert(*from))
        .filter(|from| follow(moves, from).as_ref() == Some(at))
        .cloned()
        .collect()
}

// Every feature and id a commit may name task `task` of feature `number` by: what it has now, then each it had before `moves` brought it
// there (`493 T34`, then `477 T622`).
#[must_use]
pub fn ids(moves: &[Move], number: &str, task: &str) -> Vec<Reference> {
    let before = before(moves, &keyed(number, task));
    std::iter::once((number.to_owned(), task.to_owned()))
        .chain(before)
        .collect()
}

// Whether a move of `from` to `to` would close a loop in `moves`: `to` is `from`, or already leads back to it.
#[must_use]
pub fn would_loop(moves: &[Move], from: &Reference, to: &Reference) -> bool {
    walk(moves, to).contains(&from)
}

// Where task `task` of feature `feature` (its number, `477`) stands now, by the moves the tree `root` holds: itself where it never moved.
#[must_use]
pub fn resolve(root: &Path, feature: &str, task: &str) -> Reference {
    resolve_by(&moves(root), feature, task)
}

// [`resolve`] by `moves`.
#[must_use]
pub fn resolve_by(moves: &[Move], feature: &str, task: &str) -> Reference {
    let from = keyed(feature, task);
    follow(moves, &from).unwrap_or(from)
}

// Task `task` as a [`Reference`], where its caller gave `feature`: a standalone one's key is [`STANDALONE`] whatever was given.
fn keyed(feature: &str, task: &str) -> Reference {
    let key = karo_text::names::key_for(feature, task);
    (key.to_owned(), task.to_owned())
}

// The key a feature argument names: `477` of `477`, `477-slug` or `F477`, [`STANDALONE`] of the standalone tasks' home; none where it opens
// with neither.
fn number(feature: &str) -> Option<&str> {
    let name = feature.trim().trim_end_matches('/').rsplit('/').next()?;
    if name.split('-').next() == Some(STANDALONE) {
        return Some(STANDALONE);
    }
    let end = name.bytes().take_while(u8::is_ascii_digit).count();
    (end > 0).then(|| &name[..end])
}

// A STATE READER'S PAIR RESOLVED: where task `task` of the feature `feature` names - its number, its directory's name or path -
// stands now by the moves the tree `root` holds; `None` where it never moved, so a reader keeps its own form of the reference (a slug,
// a path) wherever nothing moved.
#[must_use]
pub fn moved_to(root: &Path, feature: &str, task: &str) -> Option<Reference> {
    moved_in(&moves(root), feature, task)
}

// [`moved_to`] by `moves` as given: those a rev holds (`tasks::TextsAt::moves`), not a tree's.
#[must_use]
pub fn moved_in(moves: &[Move], feature: &str, task: &str) -> Option<Reference> {
    follow(moves, &keyed(number(feature)?, task))
}

// The feature number a text naming feature `number` and a task stands under now: an arbiter trigger (`ask:477-T241-...`) or a plan
// trigger (`round:plan-review|plan:477-slug#T241@3`, a repair's `#T241-r640@3`) read by the first task id after the number, through the moves the tree `root` holds;
// `number` itself where the text names no task after it or the task never moved.
#[must_use]
pub fn feature_in(root: &Path, number: &str, text: &str) -> String {
    let after = text
        .find(&format!("{number}-"))
        .map_or("", |at| &text[at + number.len()..]);
    after
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|w| karo_text::py_text::is_task(w))
        .and_then(|t| moved_to(root, number, t))
        .map_or_else(|| number.to_owned(), |(f, _)| f)
}

// A hand-in ref's name `<feature>-<task>` (`karo_lane_facts::ref_names::names`) read where its task stands now: `477-T5` as `489-T7` where `moves`
// moved it, or as `standalone-S123` where it is now a standalone task: the form every
// other hand-in ref of it has and every reader compares (`karo_lane::lane_log::ref_name`). Any other name as
// written.
#[must_use]
pub fn resolve_name(moves: &[Move], name: &str) -> String {
    match name.rsplit_once('-') {
        Some((f, t)) if number(f) == Some(f) && karo_text::py_text::is_feature_task(t) => {
            let (f, t) = resolve_by(moves, f, t);
            format!("{f}-{t}")
        }
        _ => name.to_owned(),
    }
}

// MAKE'S ARGUMENTS RESOLVED: a feature argument (`F=`, `477` or its slug) and a task list (`T=`, commas or spaces between, another
// feature's task as `<feature>:T<n>`) read where each task stands now by the moves the tree `root` holds - the feature of the first task,
// every other task bare where it shares that feature and `<feature>:T<n>` where it does not (the hand-in's form,
// `karo_text::names::own`), and a task that is now a standalone one as its id alone, `S123`. `None` where nothing moved, or where
// the arguments are not a feature and task ids alone (`T=D10`, a step or a heading, a repair `r<n>`): the command then reads them
// as written.
#[must_use]
pub fn resolve_args(root: &Path, feature: &str, tasks: &str) -> Option<(String, String)> {
    let given = number(feature)?;
    let words: Vec<&str> = tasks
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .collect();
    let mut moved = false;
    let mut now = Vec::new();
    for w in &words {
        let (f, t) = karo_text::names::own(given, w);
        if number(f) != Some(f) || !karo_text::py_text::is_task(t) {
            return None;
        }
        let r = resolve(root, f, t);
        moved |= r.0 != f || r.1 != t;
        now.push(r);
    }
    let lead = now.first()?.0.clone();
    let joined: Vec<String> = now
        .into_iter()
        .map(|(f, t)| {
            if f == lead || karo_text::py_text::is_standalone(&t) {
                t
            } else {
                format!("{f}:{t}")
            }
        })
        .collect();
    moved.then(|| {
        (
            lead,
            joined.join(if tasks.contains(',') { "," } else { " " }),
        )
    })
}

#[cfg(test)]
mod tests;

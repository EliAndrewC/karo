// WHAT A BUILDER FILED, FILED ONTO `staging` AT ITS TREE'S RELEASE. `make task-add` in a held tree only writes the task's file, which the
// hand-in carries. A builder that ends with nothing handed in leaves it there, its report naming a task that no other tree has, and the
// next handout pinned it away unread with the rest of the parked work (`pin.rs`): S2590, S2627 and S2845 were lost so (S2973). One whose
// hand-in was turned back, or waits, had it kept with its work at a ref, where S1725 and five more stayed (`back.rs`).
//
// A note written under an existing task (`make task-add FOLD_INTO=`) is a find too: its lines alone are laid onto `staging`'s copy of the
// task's file, which may have moved on, and taken out of the tree's, any other edit of it left there (S3463).
//
// So a release, and each step that cleans a held tree before its release, files each new task file and note of the tree: committed alone on `staging`'s tip through a scratch index, whatever else the tree
// holds, and filed by the door that needs no clean tree (`land --file-beside`). A file so filed is taken out of the tree, or the next
// handout would find it as parked work. One that could not be filed is left there, and said on the lane's log, which wakes the session.
// Left alone: the held tasks' own files, a task `staging` has under any path, a close-out's tree, and a repository with no `staging`.

use std::path::{Path, PathBuf};

use karo_records::features::lookup;
use karo_records::features::task_file::split;
use karo_records::features::task_view::{notes_of, with_notes, LATE};
use karo_text::builder_pool::{self, Tree};
use karo_text::py_text::is_standalone;
use serde_json::json;

use super::base::door;
use super::start::STAGING;
use super::{
    close_out, every_path, feature_key, git, holds, pin, stopped_merge, text, tree_git_dir, Env,
    Pool,
};

// The `why` of its line on the lane's log.
const WHY: &str = "finds";

// The finds in the trees that `tasks` of `feature` hold, filed: what was said on stdout and on stderr.
// PROCESS: BUILDER_REPORT_FIXED_FORMAT.unbuilt_named
pub(super) fn filed(p: &Pool, tasks: &[String], feature: &str, env: &Env) -> (String, String) {
    let trees = builder_pool::read(&p.common);
    let ours = trees.iter().filter(|t| holds(t, tasks, feature));
    ours.map(|t| of(p, t, env)).unzip()
}

// A note of the tree's under a task that stands on `staging`: the file as `staging` is to have it, and as the tree is left.
struct Noted {
    path: String,
    there: String,
    staged: Option<String>,
    left: Option<String>,
    // what the tree's file is read against and put back from: HEAD, or "" for the index while a merge stands stopped
    rev: &'static str,
}

// The finds in the held tree `t` filed: what was said on stdout and on stderr, both "" where it holds none.
pub(super) fn of(p: &Pool, t: &Tree, env: &Env) -> (String, String) {
    if !env.staged || close_out::holding(&p.common, &t.tree).is_some() {
        return (String::new(), String::new());
    }
    let rows = rows(&t.tree);
    // the tip read once: a commit of the older tree on a newer tip would undo what landed between
    let tip = text(&git(&t.tree, &["rev-parse", *STAGING]).1);
    let held = git(
        &t.tree,
        &["ls-tree", "-r", "--name-only", &tip, "--", "specs"],
    )
    .1;
    let held = text(&held);
    let new = new_tasks(t, &rows, &held);
    let (notes, closed) = noted(&t.tree, &rows, &tip, &held);
    let mut said = (String::new(), String::new());
    let mut unfiled = |paths: &[String], why: &str| {
        let line = format!("builder-tree: {} in {}, filed by the builder of {}, is NOT on staging ({why}) - file it again: make task-add in the coordinator's tree", paths.join(", "), t.tree.display(), t.holder());
        let fields = json!({"why": WHY, "line": line, "info": false});
        let _ = karo_lane::lane_log::write::append(&p.common, &env.now, "owed", &fields);
        said.1 = format!("{}{line}\n", said.1);
    };
    if !closed.is_empty() {
        unfiled(&closed, "a note under a task that is not open there");
    }
    let mut paths = new.clone();
    paths.extend(notes.iter().map(|n| n.path.clone()));
    if !paths.is_empty() {
        match file(p, t, &tip, (&new, &notes), env) {
            Ok(()) => {
                said.0 = format!(
                    "builder-tree: filed onto staging, no hand-in having carried it: {}\n",
                    paths.join(", ")
                )
            }
            Err(why) => unfiled(&paths, why.trim()),
        }
    }
    said
}

// `git status`'s rows of `tree`, each untrimmed; a modified file's only where it is a builder's own edit.
fn rows(tree: &Path) -> Vec<String> {
    let ask = |new: &str| git(tree, &["status", "--porcelain", "--no-renames", new]);
    let (_, status) = every_path(ask, |(_, out)| out);
    // a merge that stands stopped there stages the files of the branch it takes in, which are nobody's find
    let merging = stopped_merge::of(tree).is_some();
    let lines = String::from_utf8_lossy(&status).into_owned();
    let unstaged = |l: &str| l.starts_with("?? ") || l.get(1..2) == Some("M");
    let ours = lines.lines().filter(|l| !merging || unstaged(l));
    ours.map(str::to_owned).collect()
}

// The task files new in `t`'s tree, by path: of open tasks that are none of its own and that `staging` has nowhere.
fn new_tasks(t: &Tree, rows: &[String], held: &str) -> Vec<String> {
    let name = |path: &str| path.rsplit('/').next().map(str::to_owned);
    rows.iter()
        .filter(|l| l.starts_with("?? ") || l.starts_with('A'))
        .filter_map(|l| l.get(3..))
        .filter(|path| id(path).is_some() && !own(t, path))
        .filter(|path| !held.lines().any(|h| name(h) == name(path)))
        .map(str::to_owned)
        .collect()
}

// Is `path` the file of a task that `t` holds? A feature's task is told by its feature too: each numbers its own.
fn own(t: &Tree, path: &str) -> bool {
    let file = path.rsplit('/').next().unwrap_or(path);
    let elsewhere = lookup::task_file(file).is_some_and(|(f, _)| f != feature_key(&t.feature));
    !elsewhere && id(path).is_some_and(|id| t.tasks.iter().any(|own| own == id))
}

// The notes a task's file `whole` opens with, each line whole.
fn notes(whole: &str) -> Vec<String> {
    let text = split(whole).map_or_else(|_| String::new(), |(_, text)| text.to_owned());
    let notes = notes_of(text.trim_start_matches('\n')).0;
    notes.lines().map(|l| format!("{l}\n")).collect()
}

// A note's line as it is known by: its late mark cut, which a hand-in refused at its first pass has already taken off in the tree.
fn known(note: &str) -> &str {
    let note = note.trim_end();
    note.rfind(LATE)
        .filter(|_| note.ends_with(']'))
        .map_or(note, |cut| &note[..cut])
}

// `of` holds the note `note`, marked late or not.
fn has(of: &[String], note: &str) -> bool {
    of.iter().any(|n| known(n) == known(note))
}

// The notes new in the open tasks' files of `tree`, each laid onto the file of `staging`'s tip `tip`, and the paths of those whose task
// is not open there.
fn noted(tree: &Path, rows: &[String], tip: &str, held: &str) -> (Vec<Noted>, Vec<String>) {
    let (mut out, mut closed) = (Vec::new(), Vec::new());
    let rev = if stopped_merge::of(tree).is_some() {
        ""
    } else {
        "HEAD"
    };
    let modified = rows
        .iter()
        .filter(|l| l.starts_with(" M") || l.starts_with('M'));
    for path in modified
        .filter_map(|l| l.get(3..))
        .filter(|path| id(path).is_some())
    {
        let now = std::fs::read_to_string(tree.join(path)).unwrap_or_default();
        let head = show_at(tree, rev, path);
        let before = notes(&head);
        let added: Vec<String> = notes(&now)
            .into_iter()
            .filter(|n| !has(&before, n))
            .collect();
        if added.is_empty() {
            continue;
        }
        let name = path.rsplit('/').next().unwrap_or(path);
        let there = held
            .lines()
            .find(|h| h.starts_with("specs/open/") && h.rsplit('/').next() == Some(name));
        let Some(there) = there else {
            closed.push(path.to_owned());
            continue;
        };
        let staged = show_at(tree, tip, there);
        let mut all = notes(&staged);
        let fresh: Vec<String> = added.into_iter().filter(|n| !has(&all, n)).collect();
        let staged = (!fresh.is_empty()).then(|| {
            all.extend(fresh);
            with_notes(&staged, &all.concat()).ok()
        });
        // the tree's file without its new notes: none where that is the file as it was handed out
        let old = before.concat();
        let left = with_notes(&now, &old).ok();
        match staged {
            Some(None) => closed.push(path.to_owned()),
            staged => out.push(Noted {
                path: path.to_owned(),
                there: there.to_owned(),
                staged: staged.flatten(),
                left: left.filter(|l| with_notes(&head, &old).ok().as_ref() != Some(l)),
                rev,
            }),
        }
    }
    (out, closed)
}

fn show_at(tree: &Path, rev: &str, path: &str) -> String {
    let shown = git(tree, &["show", &format!("{rev}:{path}")]).1;
    String::from_utf8_lossy(&shown).into_owned()
}

// The id in its feature, or among the standalone tasks, of the open task whose own file `path` is.
fn id(path: &str) -> Option<&str> {
    let file = path.strip_prefix("specs/open/")?.rsplit('/').next()?;
    let word = file.strip_suffix(".md")?;
    lookup::task_file(word)
        .map(|(_, id)| id)
        .or_else(|| is_standalone(word).then_some(word))
}

// The finds of `t`'s tree filed and taken out of it, or why they were not.
fn file(
    p: &Pool,
    t: &Tree,
    tip: &str,
    (new, notes): (&[String], &[Noted]),
    env: &Env,
) -> Result<(), String> {
    // notes that `staging` already has leave nothing to file
    if !new.is_empty() || notes.iter().any(|n| n.staged.is_some()) {
        let commit = committed(&t.tree, tip, (new, notes), &t.holder())?;
        let land = [&env.limit[..], &env.land].concat();
        let (code, out, err) = door(&land, &p.clone, &["--file-beside", &commit]);
        if code != 0 {
            return Err(format!("{out}{err}"));
        }
    }
    for note in notes {
        match &note.left {
            Some(left) => drop(std::fs::write(t.tree.join(&note.path), left)),
            None => {
                let from = Some(note.rev).filter(|rev| !rev.is_empty());
                let mut back = vec!["checkout", "-q"];
                back.extend(from);
                back.extend(["--", note.path.as_str()]);
                git(&t.tree, &back);
            }
        }
    }
    if new.is_empty() {
        return Ok(());
    }
    let mut rm = vec!["rm", "-q", "-f", "--cached", "--ignore-unmatch", "--"];
    rm.extend(new.iter().map(String::as_str));
    git(&t.tree, &rm);
    for path in new {
        let file = t.tree.join(path);
        let _ = std::fs::remove_file(&file);
        // Each folder left empty goes with it: git's cache of the untracked files would go on listing one that the find alone stood in,
        // and the tree would be read as holding work. A folder that holds anything is not removed.
        let folders = file.ancestors().skip(1).take_while(|d| *d != t.tree);
        for folder in folders {
            if std::fs::remove_dir(folder).is_err() {
                break;
            }
        }
    }
    Ok(())
}

// A commit on `staging`'s tip `tip` that adds the new files as they stand in `tree` and the noted files as `staging` is to have them,
// the tree's own index untouched.
fn committed(
    tree: &Path,
    tip: &str,
    (new, notes): (&[String], &[Noted]),
    holder: &str,
) -> Result<String, String> {
    let dir: PathBuf = tree_git_dir(tree)?;
    let (index, draft) = (dir.join("karo-finds.index"), dir.join("karo-finds.note"));
    let run = |args: &[&str]| pin::scratch(tree, &index, args);
    let paths = new.iter().chain(notes.iter().map(|n| &n.path));
    let ids: Vec<&str> = paths.filter_map(|path| id(path)).collect();
    let message = format!("{} filed by the builder of {holder}, whose tree was released with nothing handed in (S2973)", ids.join(", "));
    let add = || -> Result<(), String> {
        run(&["read-tree", tip])?;
        if !new.is_empty() {
            let mut add = vec!["add", "--"];
            add.extend(new.iter().map(String::as_str));
            run(&add)?;
        }
        for (note, staged) in notes
            .iter()
            .filter_map(|n| n.staged.as_ref().map(|s| (n, s)))
        {
            std::fs::write(&draft, staged).map_err(|e| e.to_string())?;
            let blob = run(&["hash-object", "-w", &draft.to_string_lossy()])?;
            run(&[
                "update-index",
                "--cacheinfo",
                &format!("100644,{blob},{}", note.there),
            ])?;
        }
        Ok(())
    };
    let made = add()
        .and_then(|()| run(&["write-tree"]))
        .and_then(|t| run(&["commit-tree", &t, "-p", tip, "-m", &message]));
    let _ = std::fs::remove_file(&index);
    let _ = std::fs::remove_file(&draft);
    made
}

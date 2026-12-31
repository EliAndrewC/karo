// WHAT A BUILDER FILED, FILED ONTO `staging` AT ITS TREE'S RELEASE. `make task-add` in a held tree only writes the task's file, which the
// hand-in carries. A builder that ends with nothing handed in leaves it there, its report naming a task that no other tree has, and the
// next handout pinned it away unread with the rest of the parked work (`pin.rs`): S2590, S2627 and S2845 were lost so (S2973). One whose
// hand-in was turned back, or waits, had it kept with its work at a ref, where S1725 and five more stayed (`back.rs`).
//
// So a release, and each step that cleans a held tree before its release, files each new task file of the tree: committed alone on `staging`'s tip through a scratch index, whatever else the tree
// holds, and filed by the door that needs no clean tree (`land --file-beside`). A file so filed is taken out of the tree, or the next
// handout would find it as parked work. One that could not be filed is left there, and said on the lane's log, which wakes the session.
// Left alone: the held tasks' own files, a task `staging` has under any path, a close-out's tree, and a repository with no `staging`.

use std::path::Path;

use karo_records::features::lookup;
use karo_text::builder_pool::{self, Tree};
use karo_text::py_text::is_standalone;
use serde_json::json;

use super::base::door;
use super::start::STAGING;
use super::{close_out, every_path, git, holds, pin, stopped_merge, text, tree_git_dir, Env, Pool};

// The `why` of its line on the lane's log.
const WHY: &str = "finds";

// The finds in the trees that `tasks` of `feature` hold, filed: what was said on stdout and on stderr.
// PROCESS: BUILDER_REPORT_FIXED_FORMAT.unbuilt_named
pub(super) fn filed(p: &Pool, tasks: &[String], feature: &str, env: &Env) -> (String, String) {
    let trees = builder_pool::read(&p.common);
    let ours = trees.iter().filter(|t| holds(t, tasks, feature));
    ours.map(|t| of(p, t, env)).unzip()
}

// The finds in the held tree `t` filed: what was said on stdout and on stderr, both "" where it holds none.
pub(super) fn of(p: &Pool, t: &Tree, env: &Env) -> (String, String) {
    if !env.staged || close_out::holding(&p.common, &t.tree).is_some() {
        return (String::new(), String::new());
    }
    let paths = new_tasks(t);
    if paths.is_empty() {
        return (String::new(), String::new());
    }
    let named = paths.join(", ");
    match file(p, t, &paths, env) {
        Ok(()) => (
            format!("builder-tree: filed onto staging, no hand-in having carried it: {named}\n"),
            String::new(),
        ),
        Err(why) => {
            let line = format!("builder-tree: {named} in {}, filed by the builder of {}, is NOT on staging ({}) - file it again: make task-add in the coordinator's tree", t.tree.display(), t.holder(), why.trim());
            let fields = json!({"why": WHY, "line": line, "info": false});
            let _ = karo_lane::lane_log::write::append(&p.common, &env.now, "owed", &fields);
            (String::new(), format!("{line}\n"))
        }
    }
}

// The task files new in `t`'s tree, by path: of open tasks that are none of its own and that `staging` has nowhere.
fn new_tasks(t: &Tree) -> Vec<String> {
    let ask = |new: &str| git(&t.tree, &["status", "--porcelain", "--no-renames", new]);
    let (_, status) = every_path(ask, |(_, out)| out);
    // a merge that stands stopped there adds the files of the branch it takes in, which are nobody's find
    let merging = stopped_merge::of(&t.tree).is_some();
    let new: Vec<String> = text(&status)
        .lines()
        .filter(|l| l.starts_with("?? ") || (l.starts_with('A') && !merging))
        .filter_map(|l| l.get(3..))
        .filter(|path| id(path).is_some_and(|id| !t.tasks.iter().any(|own| own == id)))
        .map(str::to_owned)
        .collect();
    if new.is_empty() {
        return new;
    }
    let held = text(
        &git(
            &t.tree,
            &["ls-tree", "-r", "--name-only", *STAGING, "--", "specs"],
        )
        .1,
    );
    let name = |path: &str| path.rsplit('/').next().map(str::to_owned);
    new.into_iter()
        .filter(|path| !held.lines().any(|h| name(h) == name(path)))
        .collect()
}

// The id in its feature, or among the standalone tasks, of the open task whose own file `path` is.
fn id(path: &str) -> Option<&str> {
    let file = path.strip_prefix("specs/open/")?.rsplit('/').next()?;
    let word = file.strip_suffix(".md")?;
    lookup::task_file(word)
        .map(|(_, id)| id)
        .or_else(|| is_standalone(word).then_some(word))
}

// `paths` of `t`'s tree filed and taken out of it, or why they were not.
fn file(p: &Pool, t: &Tree, paths: &[String], env: &Env) -> Result<(), String> {
    let commit = committed(&t.tree, paths, &t.holder())?;
    let land = [&env.limit[..], &env.land].concat();
    let (code, out, err) = door(&land, &p.clone, &["--file-beside", &commit]);
    if code != 0 {
        return Err(format!("{out}{err}"));
    }
    let with = |args: &[&'static str]| -> Vec<&str> {
        let paths = paths.iter().map(String::as_str);
        args.iter().copied().chain(paths).collect()
    };
    git(
        &t.tree,
        &with(&["rm", "-q", "-f", "--cached", "--ignore-unmatch", "--"]),
    );
    for path in paths {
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

// A commit on `staging`'s tip that adds `paths` as they stand in `tree`, the tree's own index untouched.
fn committed(tree: &Path, paths: &[String], holder: &str) -> Result<String, String> {
    let index = tree_git_dir(tree)?.join("karo-finds.index");
    let run = |args: &[&str]| pin::scratch(tree, &index, args);
    let mut add = vec!["add", "--"];
    add.extend(paths.iter().map(String::as_str));
    let ids: Vec<&str> = paths.iter().filter_map(|path| id(path)).collect();
    let message = format!("{} filed by the builder of {holder}, whose tree was released with nothing handed in (S2973)", ids.join(", "));
    // the tip read once: a commit of the older tree on a newer tip would undo what landed between
    let tip = run(&["rev-parse", *STAGING])?;
    let made = run(&["read-tree", &tip])
        .and_then(|_| run(&add))
        .and_then(|_| run(&["write-tree"]))
        .and_then(|t| run(&["commit-tree", &t, "-p", &tip, "-m", &message]));
    let _ = std::fs::remove_file(&index);
    made
}

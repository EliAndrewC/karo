// THE AGENT FILES AND INSTRUCTIONS THE TOOLS GAINED OR LOST SINCE A PROJECT WAS ADDED, linked there too (S3421) or unlinked (S3635). `make
// project-add` links those there were, and one that came later was linked nowhere: an agent of that name ended at once in the project,
// `--agent not found`. One that went left a link to nothing, and a check that reads the project's files was red on it: ruff in karo-sample.
//
// Each move of the running build asks this in every listed project (`scripts/hooks/lib/tool-running.sh`), and `make project-add` does for one
// that is ready. The project's trees may be at work, so none is needed: the links are laid by an index of their own on `develop` and on
// `staging`, and the two branches move in one step or not at all. A builder's tree starts at `develop` and so has them.
//
// The coordinator's tree, where the lane's runner starts its reviewers, takes `develop` then ([`taken`]), since in a quiet project nothing else
// moves it: both other projects' stood behind on 2027-01-01. One with work in it is left and said, and asked again at the next move.
//
// A name that either branch holds is left: it is the project's own, or on its way to `develop`. Dropped is only a link that leads to the
// place in the running build that we would link; a step back of that build is a move too, and lays it again.

use std::collections::BTreeSet;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use karo_os::tempdir::TempDir;
use karo_text::layout::{Layout, Shape};

use super::{commit_of, git, text, LINKED};

// How often a branch that another writer moved meanwhile is read again.
// PROCESS: GUESS
const TRIES: usize = 4;

// The links that the project in `folder` lacks of the running build of the tools' directory `tools` laid, and those whose file it no longer
// has dropped, committed on its `develop` and its `staging`; how many. None for a project that is not ready yet, which `make project-add` links whole.
//
// # Errors
// A `staging` that does not hold `develop`, branches moved by others at every try, a coordinator's tree with work in it that lacks a link, or
// a step that failed: the next call goes on from it.
// PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches
pub fn linked_since(folder: &Path, tools: &Path) -> Result<usize, String> {
    if Layout::from_common(&folder.join(".git")).shape() != Shape::Layout {
        return Ok(0);
    }
    let source = karo_os::kept_build::link(tools).join("source");
    let mut why = String::new();
    for _ in 0..TRIES {
        match laid(folder, &source) {
            Ok(made) => return taken(folder, &source).map(|()| made),
            Err(said) => why = said,
        }
    }
    Err(why)
}

fn laid(folder: &Path, source: &Path) -> Result<usize, String> {
    let [develop, staging] = ["{branches.develop}", "{branches.staging}"]
        .map(|b| format!("refs/heads/{}", karo_project::text(b)));
    let (Some(d), Some(s)) = (commit_of(folder, &develop), commit_of(folder, &staging)) else {
        return Ok(0);
    };
    let Owed { lacked, lost } = owed(folder, source, [&d, &s])?;
    let gone: BTreeSet<&String> = lost.iter().flatten().collect();
    let count = lacked.len() + gone.len();
    if count == 0 {
        return Ok(0);
    }
    // a merge of the two would say that `staging` holds what it lacks
    git(folder, &["merge-base", "--is-ancestor", &d, &s])
        .map_err(|_| format!("`{staging}` does not hold `{develop}`, so no link is laid"))?;
    // `--index-info` would put a link in the place of a file of theirs that stands where its folder would
    let mut add = vec!["update-index".to_owned(), "--add".to_owned()];
    for path in &lacked {
        let to = source.join(path);
        let args = ["hash-object", "-w", "--stdin"];
        let id = fed(folder, None, &args, to.as_os_str().as_bytes())?;
        add.extend(["--cacheinfo".to_owned(), format!("120000,{id},{path}")]);
    }
    add.push("--force-remove".to_owned());
    let what = "The links to the tools' agents and builder's instructions follow the tools: those gained are linked, those gone dropped (S3421, S3635)";
    let on = |tip: &str, lost: &[String], parents: &[&str]| {
        let change: Vec<&str> = add.iter().chain(lost).map(String::as_str).collect();
        let scratch = TempDir::new("links");
        let index = scratch.path().join("index");
        fed(folder, Some(&index), &["read-tree", tip], b"")?;
        fed(folder, Some(&index), &change, b"")?;
        let tree = fed(folder, Some(&index), &["write-tree"], b"")?;
        git(
            folder,
            &[&["commit-tree", &tree, "-m", what], parents].concat(),
        )
    };
    let first = on(&d, &lost[0], &["-p", &d])?;
    let second = if s == d {
        first.clone()
    } else {
        on(&s, &lost[1], &["-p", &s, "-p", &first])?
    };
    let moves = format!(
        "start\nupdate {develop} {first} {d}\nupdate {staging} {second} {s}\nprepare\ncommit\n"
    );
    fed(folder, None, &["update-ref", "--stdin"], moves.as_bytes())?;
    Ok(count)
}

// The coordinator's tree of the project put at `develop` where it lacks a file of `source` or has a link to one
// that is gone, and holds no change and no commit of its own.
fn taken(folder: &Path, source: &Path) -> Result<(), String> {
    let tree = Layout::from_common(&folder.join(".git")).coordinator();
    let stands = |path: &String| tree.join(path).symlink_metadata().is_ok();
    let named = named(source)?;
    let dead = |path: &String| {
        !named.contains(path)
            && std::fs::read_link(tree.join(path)).is_ok_and(|to| to == source.join(path))
    };
    if named.iter().all(stands) && !files(&tree).iter().any(dead) {
        return Ok(());
    }
    let develop = format!("refs/heads/{}", karo_project::text("{branches.develop}"));
    let own = git(&tree, &["merge-base", "--is-ancestor", "HEAD", &develop]).is_err();
    if own || !git(&tree, &["status", "--porcelain"])?.is_empty() {
        let at = tree.display();
        return Err(format!("{at} holds work of its own, so its links to the tools' agents are behind those of `{develop}` until it takes that, and no reviewer whose link it lacks starts there"));
    }
    git(&tree, &["checkout", "-q", "--detach", &develop]).map(|_| ())
}

// What the links of two commits owe to the tools' files.
struct Owed {
    // The files that are linked and that neither commit has anything at the place of.
    lacked: Vec<String>,
    // Of each commit, its links to a file of the tools that is gone. By commit, since the other may hold a file of the project's own there.
    lost: [Vec<String>; 2],
}

fn owed(folder: &Path, source: &Path, tips: [&str; 2]) -> Result<Owed, String> {
    let named = named(source)?;
    let mut held = BTreeSet::new();
    let mut lost = [Vec::new(), Vec::new()];
    for (tip, lost) in tips.iter().zip(&mut lost) {
        let dirs = LINKED.map(|d| format!("{d}/"));
        let args = ["ls-tree", "-z", tip, "--"];
        let said = git(
            folder,
            &[&args[..], &dirs.each_ref().map(String::as_str)].concat(),
        )?;
        // `<mode> <type> <id>\t<path>`
        for (row, path) in said.split('\0').filter_map(|r| r.split_once('\t')) {
            let path = path.to_owned();
            let link = row.strip_prefix("120000 blob ");
            if let Some(id) = link.filter(|_| !named.contains(&path)) {
                let to = git(folder, &["cat-file", "-p", id])?;
                if Path::new(&to) == source.join(&path) {
                    lost.push(path.clone());
                }
            }
            held.insert(path);
        }
    }
    let lacked = named.into_iter().filter(|p| !held.contains(p)).collect();
    Ok(Owed { lacked, lost })
}

// Each file of `source` that is linked, by its path there.
fn named(source: &Path) -> Result<Vec<String>, String> {
    for dir in LINKED {
        let from = source.join(dir);
        std::fs::read_dir(&from).map_err(|e| format!("{}: {e}", from.display()))?;
    }
    Ok(files(source))
}

// What stands in the linked folders of `root`, by its path there; nothing for a folder that is not there.
fn files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for dir in LINKED {
        let names = std::fs::read_dir(root.join(dir)).into_iter().flatten();
        out.extend(
            names
                .flatten()
                .map(|f| format!("{dir}/{}", f.file_name().to_string_lossy())),
        );
    }
    out.sort();
    out
}

// What `git <args>` printed in `folder`, `input` on its stdin, by the scratch index `index` where one is given.
fn fed(folder: &Path, index: Option<&Path>, args: &[&str], input: &[u8]) -> Result<String, String> {
    let mut asked = karo_gate_task_base::git_command();
    asked.arg("-C").arg(folder).args(args);
    if let Some(index) = index {
        asked.env("GIT_INDEX_FILE", index);
    }
    let said = |why: String| format!("git {}: {why}", args.join(" "));
    let out = karo_gate_core::spawn::fed_bytes(&mut asked, input.to_vec())
        .map_err(|e| said(e.to_string()))?;
    if out.status.success() {
        return Ok(text(&out.stdout));
    }
    Err(said(text(&out.stderr)))
}

#[cfg(test)]
mod tests;

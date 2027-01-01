// THE AGENT FILES AND INSTRUCTIONS THE TOOLS GAINED SINCE A PROJECT WAS ADDED, linked there too (S3421). `make project-add` links those there
// were, and one that came later was linked nowhere: an agent of that name ended at once in the project, `--agent not found`.
//
// Each move of the running build asks this in every listed project (`scripts/hooks/lib/tool-running.sh`), and `make project-add` does for one
// that is ready. The project's trees may be at work, so none is needed: the links are laid by an index of their own on `develop` and on
// `staging`, and the two branches move in one step or not at all. A builder's tree starts at `develop` and so has them.
//
// The coordinator's tree, where the lane's runner starts its reviewers, takes `develop` then ([`taken`]), since in a quiet project nothing else
// moves it: both other projects' stood behind on 2027-01-01. One with work in it is left and said, and asked again at the next move.
//
// A name that either branch holds is left: it is the project's own, or on its way to `develop`. A link whose file the tools no longer have is
// left too, since a step back of the running build would want it again.

use std::collections::BTreeSet;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use karo_os::tempdir::TempDir;
use karo_text::layout::{Layout, Shape};

use super::{commit_of, git, text, LINKED};

// How often a branch that another writer moved meanwhile is read again.
// PROCESS: GUESS
const TRIES: usize = 4;

// The links that the project in `folder` lacks of the running build of the tools' directory `tools`, committed on its `develop` and its
// `staging`; how many. None for a project that is not ready yet, which `make project-add` links whole.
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
    let lacked = lacked(folder, source, [&d, &s])?;
    if lacked.is_empty() {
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
    let add: Vec<&str> = add.iter().map(String::as_str).collect();
    let what = "The agents and the builder's instructions the tools gained are linked: an agent is started by its file (S3421)";
    let on = |tip: &str, parents: &[&str]| {
        let scratch = TempDir::new("links");
        let index = scratch.path().join("index");
        fed(folder, Some(&index), &["read-tree", tip], b"")?;
        fed(folder, Some(&index), &add, b"")?;
        let tree = fed(folder, Some(&index), &["write-tree"], b"")?;
        git(
            folder,
            &[&["commit-tree", &tree, "-m", what], parents].concat(),
        )
    };
    let first = on(&d, &["-p", &d])?;
    let second = if s == d {
        first.clone()
    } else {
        on(&s, &["-p", &s, "-p", &first])?
    };
    let moves = format!(
        "start\nupdate {develop} {first} {d}\nupdate {staging} {second} {s}\nprepare\ncommit\n"
    );
    fed(folder, None, &["update-ref", "--stdin"], moves.as_bytes())?;
    Ok(lacked.len())
}

// The coordinator's tree of the project put at `develop` where it lacks a file of `source`, and holds no change and no commit of its own.
fn taken(folder: &Path, source: &Path) -> Result<(), String> {
    let tree = Layout::from_common(&folder.join(".git")).coordinator();
    let stands = |path: &String| tree.join(path).symlink_metadata().is_ok();
    if named(source)?.iter().all(stands) {
        return Ok(());
    }
    let develop = format!("refs/heads/{}", karo_project::text("{branches.develop}"));
    let own = git(&tree, &["merge-base", "--is-ancestor", "HEAD", &develop]).is_err();
    if own || !git(&tree, &["status", "--porcelain"])?.is_empty() {
        let at = tree.display();
        return Err(format!("{at} holds work of its own, so it lacks agents that `{develop}` has until it takes that, and no reviewer of their names starts there"));
    }
    git(&tree, &["checkout", "-q", "--detach", &develop]).map(|_| ())
}

// The files of `source` that are linked and that neither of the commits `tips` has anything at the place of.
fn lacked(folder: &Path, source: &Path, tips: [&str; 2]) -> Result<Vec<String>, String> {
    let mut held = BTreeSet::new();
    for tip in tips {
        let dirs = LINKED.map(|d| format!("{d}/"));
        let args = ["ls-tree", "-z", "--name-only", tip, "--"];
        let said = git(
            folder,
            &[&args[..], &dirs.each_ref().map(String::as_str)].concat(),
        )?;
        held.extend(said.split('\0').map(str::to_owned));
    }
    let mut out = named(source)?;
    out.retain(|p| !held.contains(p));
    Ok(out)
}

// Each file of `source` that is linked, by its path there.
fn named(source: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for dir in LINKED {
        let from = source.join(dir);
        let names = std::fs::read_dir(&from).map_err(|e| format!("{}: {e}", from.display()))?;
        out.extend(
            names
                .flatten()
                .map(|f| format!("{dir}/{}", f.file_name().to_string_lossy())),
        );
    }
    out.sort();
    Ok(out)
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

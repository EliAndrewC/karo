// Code that a test run would pass over, since it is none of Rust's packages: a file of a kind the project's `build.toml` does not know, and
// code that stands in no package. A run of what changed (`--own`) asks it of the files that changed, and a run that finds no crate in the
// tree asks it of every file, before either says that there is nothing to test. Another language's own run takes this one's place with
// F532.T55, which starts the command its project lists.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.untested_code_refused

use std::path::Path;

use super::{changed, kept::git_z, World};
use crate::Reply;

// Whether cargo tests `path`, from the top of the tree at `root`: Rust in a package of its own. Another language's code beside it is not.
fn packaged(root: &Path, path: &str) -> bool {
    path.ends_with(".rs")
        && Path::new(path).ancestors().skip(1).any(|dir| {
            std::fs::read_to_string(root.join(dir).join("Cargo.toml"))
                .is_ok_and(|m| m.lines().any(|l| l.trim() == "[package]"))
        })
}

// The refusal of the run `cmd`, none where all it is asked about is tested or is no code. `none` says that the tree has no crate.
pub(super) fn refused(world: &World, cmd: &str, none: bool) -> Option<Reply> {
    if cmd != "test" {
        return None;
    }
    let root: &Path = &world.root;
    let files: Vec<String> = if let Some(rev) = &world.own {
        // a revision with no merge base is refused by the pick, which says why
        let base = crate::plan::git_line(root, &["merge-base", rev, "HEAD"]);
        let files = (!base.is_empty()).then(|| changed::files_since(root, &base));
        files.into_iter().flatten().collect()
    } else if none {
        git_z(root, &["ls-files", "-z"])
    } else {
        return None;
    };
    let files = files.iter().map(String::as_str);
    let why = karo_project::build::refused(root, files, |p| !none && packaged(root, p))?;
    Some(Reply {
        stdout: String::new(),
        stderr: format!("rust-checks: refused - {why}\n"),
        code: 1,
    })
}

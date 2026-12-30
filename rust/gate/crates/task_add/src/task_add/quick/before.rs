// THE TREE AS IT STOOD BEFORE A FILING WROTE, so that quick's checks judge what the filing wrote and not the work it was filed beside.
//
// A builder files from a tree that holds its own uncommitted code, and commits `staging` lacks. That work is judged by its own checks and
// its hand-in; judged with the filing it would only make each check that reads a delta read the whole tree.
//
// So all the tree holds, its new files too, is written as a git tree twice, before the filing writes and after. The first is given a commit
// that no branch holds, HEAD its parent, and is the checks' base (`delta_base::VAR`); the second is the tree they read
// (`untracked::READ`). Both are needed: against the work tree itself, a file that git does not track would read as deleted since the base.
//
// The trees are written through a copy of the index, the tree's own untouched.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_base::untracked;
use karo_gate_core::delta_base;
use karo_os::tempdir::TempDir;

// What a check is handed in its environment: each variable and its value.
pub(in crate::task_add) type Sides = Vec<(&'static str, String)>;

pub(in crate::task_add) struct Before {
    root: PathBuf,
    scratch: TempDir,
    // the commit of the tree as it stood; none where git could not write one
    base: Option<String>,
}

impl Before {
    // All that the tree at `root` holds now.
    pub(in crate::task_add) fn of(root: &Path) -> Before {
        let mut before = Before {
            root: root.to_owned(),
            scratch: TempDir::new("task-add-index"),
            base: None,
        };
        before.base = before.copied().and_then(|()| before.tree()).and_then(|t| {
            let message = "the tree as it stood before a filing";
            before.git(&["commit-tree", &t, "-p", "HEAD", "-m", message])
        });
        before
    }

    // PROCESS: WORK_COMPARED_WITH_DEVELOP.handed_in_from_staging
    // What the checks of the tree as it stands now are handed. Where git could not write the trees, the base alone, `staging`'s: more is
    // judged than the filing wrote, never less.
    pub(in crate::task_add) fn sides(&self) -> Sides {
        let now = self.base.clone().zip(self.tree());
        now.map_or_else(
            || {
                let base = delta_base::unchecked(&self.root);
                base.map(|b| (delta_base::VAR, b)).into_iter().collect()
            },
            |(base, tree)| {
                let read = format!("{tree} {}", self.root.display());
                vec![(delta_base::VAR, base), (untracked::READ, read)]
            },
        )
    }

    fn index(&self) -> PathBuf {
        self.scratch.path().join("index")
    }

    // The tree's own index copied, its time kept: git reads a file again only where the index is no newer than it, so a newer copy would
    // hide an edit of the same size made in the clock tick the index was written in.
    fn copied(&self) -> Option<()> {
        let path = ["rev-parse", "--path-format=absolute", "--git-path", "index"];
        let own = self.git(&path)?;
        std::fs::copy(&own, self.index()).ok()?;
        let at = std::fs::metadata(&own).and_then(|m| m.modified()).ok()?;
        let copy = File::options().write(true).open(self.index()).ok()?;
        copy.set_modified(at).ok()
    }

    // The git tree of all the work tree holds.
    fn tree(&self) -> Option<String> {
        self.git(&["add", "-A"])?;
        self.git(&["write-tree"])
    }

    // `git <args>` on the copy of the index: its output, none where it failed.
    fn git(&self, args: &[&str]) -> Option<String> {
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(&self.root).args(args);
        cmd.env("GIT_INDEX_FILE", self.index());
        let out = karo_os::spawn::output(&mut cmd).ok()?;
        let said = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        out.status.success().then_some(said)
    }
}

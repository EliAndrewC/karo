// THE COMMIT A BUILDER'S DELTA IS READ FROM: the tree's own start where the pool's registry records one ([`own_start`]),
// else develop's merge base with HEAD. A tree can be taken on staging's tip past develop, and read from develop's merge base other
// tasks' staged work would count as its own. `karo-gate rust base` prints the commit for `make builder-checks`, which hands it as
// `KARO_DELTA_BASE` to its checks that read a delta, and `test --reaching` reads it here ([`base_of`]).

use std::path::Path;

use karo_gate_comments::comment_form::only::work_base;

// The step's name: `karo-gate rust base`.
pub(super) const STEP: &str = "base";
const USAGE: &str = "usage: karo-gate rust base [--asks <commit of the karo-gate that answers> <commit of the karo-rust>] - prints the commit the tree's delta is read from: its own start in the builder pool, else develop's merge base with HEAD (490 T43); with --asks also which checks make builder-checks owes the change, and which of them the builds of those commits lack a change of (S3748)\n";

mod asks;

// The commit a held pool tree's work is read from, none for a tree the pool's registry records no start for (the coordinator's, or one
// outside the pool), which is read from develop's merge base. A tree is often taken on `staging`'s tip, ahead of `develop`; read against develop's
// merge base, it would count the staged work of other tasks as its own. While a hand-in of the tree stands stopped, the commit is its
// HEAD, where that hand-in put it (`only::work_base`, shared with the hand-in).
pub(super) fn own_start(root: &Path) -> Option<String> {
    let common = karo_gate_core::codeid::common_git_dir(root)?;
    work_base(&common, root)
}

// The commit the tree's delta is read from: its own start, else develop's merge base with HEAD; none where neither is.
pub(super) fn of(root: &Path) -> Option<String> {
    let develop = || {
        Some(crate::plan::git_line(
            root,
            &[
                "merge-base",
                karo_project::text("{branches.develop}"),
                "HEAD",
            ],
        ))
    };
    own_start(root)
        .or_else(develop)
        .filter(|b| !b.trim().is_empty())
}

// The commit a builder's change is taken from: [`of`]'s, or HEAD itself where there is none.
pub(super) fn base_of(root: &Path) -> String {
    of(root).unwrap_or_else(|| "HEAD".to_owned())
}

// `rust base`: that commit on stdout, an empty line where there is none; and with `--asks` [`asks`]'s words behind it on the line; any other word is a
// usage error (exit 2), on which the recipe asks every check.
pub(super) fn run(root: &Path, args: &[String]) -> crate::Reply {
    let base = of(root).unwrap_or_default();
    let owed = match args {
        [] => String::new(),
        [flag, gate, runner] if flag == "--asks" => {
            let from = if base.is_empty() { "HEAD" } else { &base };
            format!(" {}", asks::words(root, from, [gate, runner]))
        }
        _ => {
            return crate::Reply {
                stdout: String::new(),
                stderr: USAGE.to_owned(),
                code: 2,
            }
        }
    };
    crate::Reply {
        stdout: format!("{base}{owed}\n"),
        stderr: String::new(),
        code: 0,
    }
}

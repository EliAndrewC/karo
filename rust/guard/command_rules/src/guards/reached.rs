// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// The file a call reaches without naming its place, for `make_only_hooks`, which holds the guard files: one that lies in a directory the
// call removes, moves or replaces (`by_dir`), one a git command names or takes with a directory (`by_git`), and one that comes or goes with a
// whole directory of files (`by_tree`). Which files are sought is the caller's `Sought`.

mod by_dir;
mod by_git;
mod by_tree;

use std::borrow::Cow;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_tree_walk::tree::{GitRun, Target};

pub(crate) use by_dir::Sought;

// A `mktemp` substitution, with the directory its `-p` names.
static MKTEMP: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"\$\(\s*mktemp\b(?:[^()]*?\s-p\s+([^\s()]+))?[^()]*\)")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The command with each directory that `mktemp` makes named, which the walk cannot run (`cd $(mktemp -d)`): it is scratch, outside the tree.
fn mktemp_named(cmd: &str) -> Cow<'_, str> {
    MKTEMP.replace_all(cmd, |c: &fancy_regex::Captures| {
        let dir = c.get(1).map_or("/tmp", |m| m.as_str());
        format!("{dir}/mktemp.scratch")
    })
}

// The file `sought` holds that `cmd`, run in `standing`, takes or puts in place through a directory it names, or None. `targets` are its
// walk's writes; a git command of its own is `through_git`'s.
pub(crate) fn through_dir(
    cmd: &str,
    standing: &str,
    targets: &[Target],
    sought: &Sought,
) -> Option<String> {
    by_dir::reached(targets, sought).or_else(|| by_tree::hit(&mktemp_named(cmd), standing, sought))
}

// The file `sought` holds that a git command among `gits` removes, renames or puts in place, by its name or through a directory, or None.
pub(crate) fn through_git(gits: &[GitRun], sought: &Sought) -> Option<String> {
    gits.iter().find_map(|run| by_git::hit(run, sought))
}

#[cfg(test)]
mod tests;

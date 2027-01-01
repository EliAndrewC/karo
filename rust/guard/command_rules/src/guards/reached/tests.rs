// What the three readers find for one caller: a page named `kept.md`, sought in the trees under a root.

use karo_tree_walk::tree::{walk_scripts, Walk};

use super::super::make_only_hooks::interp::{bodies, Body};
use super::{through_dir, through_git, Sought};

// The `kept.md` that `cmd`, run in `at`, reaches in the trees under `root`, `main` being the main checkout.
pub(super) fn hit_in(cmd: &str, at: &str, root: &str, main: &str) -> Option<String> {
    let Walk { targets, gits, .. } = walk_scripts(cmd, Some(at), main, "/home/u");
    let under = |p: &str| p == root || p.starts_with(&format!("{root}/"));
    let sought = Sought {
        place: &under,
        file: &|f| under(f) && f.ends_with("/kept.md"),
        main,
    };
    through_dir(cmd, at, &targets, &sought)
        .or_else(|| through_git(&gits, &sought))
        .or_else(|| {
            bodies(cmd).iter().find_map(|body| match body {
                Body::Shell(text) => hit_in(text, at, root, main),
                Body::Program { .. } => None,
            })
        })
}

// A git command that names the file it changes is found by that name, in each form git takes one; what only reads it, puts its committed
// text back or leaves it out is not.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_file_git_names_is_found_where_it_changes() {
    let ask = |cmd: &str| hit_in(cmd, "/repo", "/repo", "/repo");
    for cmd in [
        "git rm docs/kept.md",
        "git rm -q --cached -- a.md docs/kept.md",
        "git mv a.md docs/kept.md",
        "git mv docs/kept.md b.md",
        "git checkout HEAD~1 -- docs/kept.md",
        "git restore --source=HEAD~1 docs/kept.md",
        "git clean -f docs/kept.md",
        "D=docs; git rm $D/kept.md",
        "bash -c 'git rm docs/kept.md'",
        "git rm ':(top)docs/kept.md'",
        "git rm :/docs/kept.md",
        "git merge-file -L x docs/kept.md base.md other.md",
        "git restore -SW -s HEAD~1 docs/kept.md",
        "git checkout --theirs -- docs/kept.md",
        "git mv /repo/docs/kept.md b.md",
    ] {
        assert_eq!(ask(cmd).as_deref(), Some("/repo/docs/kept.md"), "{cmd}");
    }
    for cmd in [
        "git restore --staged -s HEAD~1 docs/kept.md",
        "git restore -S -s HEAD~1 docs/kept.md",
        "git checkout -- docs/kept.md",
        "git restore docs/kept.md",
        "git clean -nfd docs/kept.md",
        "git merge-file -p docs/kept.md base.md other.md",
        "git merge-file mine.md docs/kept.md other.md",
        "git clean -fd -e docs/kept.md",
        "git rm -r docs ':!docs/kept.md' ':^docs/kept' ':(exclude)docs/kept.md'",
        "read D; git rm $D/kept.md",
        "read D; git mv a.md $D/kept.md",
        "git rm -n docs/kept.md",
        "git log -- docs/kept.md",
        "git commit -m 'git rm docs/kept.md'",
    ] {
        assert_eq!(ask(cmd), None, "{cmd}");
    }
}

// Would catch a directory `mktemp` makes read as a place in the tree.
// Asserts GUARD_EDIT_STATES_REASON.scratch_free.
#[test]
fn a_directory_mktemp_makes_is_named() {
    for (cmd, named) in [
        ("cd $(mktemp -d)", "cd /tmp/mktemp.scratch"),
        ("cd $(mktemp -d -p /ext x.X)", "cd /ext/mktemp.scratch"),
        ("cd docs", "cd docs"),
    ] {
        assert_eq!(super::mktemp_named(cmd), named);
    }
}

// Would catch a program's body read as the shell's.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_program_s_body_reaches_no_file_by_the_shell_s_reading() {
    assert_eq!(hit_in("perl -e 'print 1'", "/tmp", "/r", "/m"), None);
}

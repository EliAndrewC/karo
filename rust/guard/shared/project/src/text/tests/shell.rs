// The shell's reader of the names of the branches, `scripts/hooks/lib/branches.sh`, held to this crate's, and the small scripts that act on
// a branch run in a project that names its own. The scripts are the code tested, live, over scratch trees.

use std::path::{Path, PathBuf};
use std::process::Command;

use karo_os::tempdir::TempDir;

use crate::{Names, FILE};

const KEYS: [&str; 4] = ["staging", "develop", "main", "task"];

fn script(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../scripts")
        .join(rel)
}

// What `line`, bash, prints in `at`, the variables a caller may have set left out.
fn sh(at: &Path, line: &str) -> String {
    let mut bash = Command::new("bash");
    for told in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "KARO_DELTA_BASE",
    ] {
        bash.env_remove(told);
    }
    let out = bash.args(["-c", line]).current_dir(at).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{line}: {said}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn put(at: &Path, rel: &str, text: &str) {
    let file = at.join(rel);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

// The four names as the shell reads them for `at`, and as this crate does.
fn both(at: &Path) -> [String; 2] {
    let lib = script("hooks/lib/branches.sh");
    let line = format!(
        "set -eu; . '{}'; branch_names '{}'; echo $BRANCH_STAGING $BRANCH_DEVELOP $BRANCH_MAIN $BRANCH_TASK",
        lib.display(),
        at.display()
    );
    let names = Names::at(at);
    let rust = KEYS.map(|k| names.name(&format!("branches.{k}")).unwrap().to_owned());
    [sh(Path::new("/"), &line), rust.join(" ")]
}

// Catches a project given the tools' branches in the shell and its own in Rust, by a way of writing the file, a table beside this one, a
// name left out, or a merge's conflict marks; and the tools' own names in the shell left behind when theirs change.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn the_shell_reads_the_names_that_rust_reads() {
    let dir = TempDir::new("project-branches-shell");
    let top = dir.path();
    std::fs::create_dir(top.join(".git")).unwrap();
    let own = "staging develop main task";
    assert_eq!(both(top), [own, own]);
    for (text, names) in [
        ("[folders]\ndevelop = \"no\"\n", own),
        (
            "[folders]\nmain = \"no\"\n[branches]\n# develop = \"no\"\nstaging = \"next\"\ndevelop='trunk' # ours\n  main = \"live/one\"\ntask = \"job\"\n[words]\nmain = \"no\"\n",
            "next trunk live/one job",
        ),
        ("[branches]\nmain = \"live\"\n", "staging develop live task"),
        ("[branches]\n<<<<<<< ours\nmain = \"live\"\n", own),
    ] {
        put(top, FILE, text);
        std::fs::create_dir_all(top.join("deep/er")).unwrap();
        assert_eq!(both(top), [names, names], "{text}");
        assert_eq!(both(&top.join("deep/er")), [names, names], "{text}");
    }
}

// Catches a tree whose base is older than the file given the tools' names, where its checkout, or that checkout's coordinator, has the project's.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_tree_older_than_the_file_is_read_as_its_checkout_has_it() {
    let dir = TempDir::new("project-branches-linked");
    let top = dir.path();
    std::fs::create_dir_all(top.join(".git/worktrees/b1")).unwrap();
    let tree = top.join(".worktrees/b1");
    let link = format!("gitdir: {}/.git/worktrees/b1\n", top.display());
    put(&tree, ".git", &link);
    let coordinator = top.join(".worktrees/coordinator");
    for (at, name) in [
        (coordinator.as_path(), "far"),
        (top, "near"),
        (&tree, "own"),
    ] {
        put(at, FILE, &format!("[branches]\ndevelop = \"{name}\"\n"));
        let names = format!("staging {name} main task");
        assert_eq!(both(&tree), [names.as_str(), &names]);
    }
}

// Catches the command the make files ask giving another tree's name, or a word it does not know answered.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn the_command_prints_one_name() {
    let dir = TempDir::new("project-branches-command");
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    let text = "[branches]\nstaging = \"a\"\ndevelop = \"b\"\nmain = \"c\"\ntask = \"d\"\n";
    put(dir.path(), FILE, text);
    let lib = script("hooks/lib/branches.sh");
    let line = format!(
        "for k in {}; do '{1}' $k; done; '{1}' other 2>/dev/null || echo $?",
        KEYS.join(" "),
        lib.display()
    );
    assert_eq!(sh(dir.path(), &line), "a\nb\nc\nd\n2");
}

// A repository on `live`, with `trunk` a commit behind it, `next` another behind that, and names for the three.
fn shop(tag: &str) -> TempDir {
    let dir = TempDir::new(tag);
    let text =
        "[branches]\nstaging = \"next\"\ndevelop = \"trunk\"\nmain = \"live\"\ntask = \"job\"\n";
    put(dir.path(), FILE, text);
    let set = "git init -q -b live . && git config user.name t && git config user.email t@example.invalid && git add -A \
        && git commit -qm base && git branch next && git commit -q --allow-empty -m more && git branch trunk && git commit -q --allow-empty -m last";
    sh(dir.path(), set);
    dir
}

// Catches a script that goes on asking git for the tools' own branches in a project that has none of them.
// Asserts WORK_COMPARED_WITH_DEVELOP.base_from_helper.
#[test]
fn the_scripts_act_on_the_branches_the_project_names() {
    let dir = shop("project-branches-scripts");
    let at = dir.path();
    let range = script("gates/work-range.sh").display().to_string();
    assert_eq!(sh(at, &format!("'{range}'")), "refs/heads/trunk...HEAD");
    let landing = sh(at, &format!("KARO_DELTA_BASE= '{range}'"));
    assert_eq!(landing, "origin/live...HEAD");
    let source = script("hooks/lib/tool-source.sh").display().to_string();
    let line = format!(
        "set -u; . '{source}'; tools_develop \"$PWD\"; echo \"$TOOLS_WANT\"; tools_builder_tree \"$PWD\" || echo none; \
        git checkout -q -b job/one; tools_builder_tree \"$PWD\" && echo a builder\\'s"
    );
    let trunk = sh(at, "git rev-parse trunk");
    assert_eq!(sh(at, &line), format!("{trunk}\nnone\na builder's"));
    // the last check's reading of the tree: its base is the named branch's, so a move of that one is seen
    let keeper = script("gates/last-run.sh").display().to_string();
    let read = format!(". '{keeper}'; look() {{ echo; }}; both");
    let before = sh(at, &read);
    assert!(!before.is_empty());
    sh(at, "git branch -f trunk next");
    assert_ne!(sh(at, &read), before);
}

// Catches a commit left by a checkout of the coordinator's tree that is kept nowhere, since the hook found no `staging`.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.left_commit_kept.
#[test]
fn a_commit_left_is_kept_where_the_project_names_its_staging() {
    let dir = shop("project-branches-left");
    let hook = script("git-hooks/post-checkout").display().to_string();
    let line = format!(
        "git worktree add -q --detach .worktrees/coordinator next && cd .worktrees/coordinator && echo x > x && git add x && git commit -qm left \
        && left=$(git rev-parse HEAD) && git checkout -q --detach next && '{hook}' $left $(git rev-parse HEAD) 1 2>/dev/null; \
        git for-each-ref --format='%(refname)' refs/karo/left | grep -c $left"
    );
    assert_eq!(sh(dir.path(), &line), "1");
}

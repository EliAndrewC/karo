// A project made ready for its first task, with git itself: a repository of its own, and a kept build of the tools beside it.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use karo_text::builder_pool;

use super::{git, ready};

pub(super) const NOW: &str = "2026-12-31T20:00:00Z";
const BUILDER: &str = ".claude/agents/builder.md";
const GUIDE: &str = "docs/instructions/any-code.md";

pub(super) fn put(root: &Path, file: &str, text: &str) {
    let at = root.join(file);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

pub(super) fn commit(root: &Path, file: &str, text: &str) {
    put(root, file, text);
    git(root, &["add", "-A"]).unwrap();
    git(root, &["commit", "-q", "-m", file]).unwrap();
}

// The project's folder, its `main` holding an agent of its own, and the tools' directory.
pub(super) fn project(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(tag);
    let top = dir.path().canonicalize().unwrap();
    let (folder, tools) = (top.join("shop"), top.join("tools"));
    std::fs::create_dir(&folder).unwrap();
    git(&folder, &["init", "-q", "-b", "main"]).unwrap();
    commit(&folder, ".claude/agents/baker.md", "theirs\n");
    for file in [BUILDER, ".claude/agents/baker.md", GUIDE] {
        put(&tools, &format!("good/source/{file}"), "the tools'\n");
    }
    (dir, folder, tools)
}

pub(super) fn show(folder: &Path, name: &str) -> String {
    git(folder, &["show", name]).unwrap_or_default()
}

// Catches a builder's tree that starts without the agent files, a project's own agent replaced, work on `staging` lost or left without them,
// a registry that lacks the coordinator's or the lane's tree, and a second run that does any of it again.
// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
#[test]
fn a_project_with_a_repository_is_made_ready_once() {
    let (_dir, folder, tools) = project("ready-once");
    git(&folder, &["checkout", "-q", "-b", "staging"]).unwrap();
    commit(&folder, "bread.py", "x = 1\n");
    let said = ready(&folder, &tools, NOW).unwrap();
    let held_2 = said.starts_with("ready for its first task: 2 of ");
    assert!(held_2, "{said}");
    assert!(said.contains("it has no .settings/project/build.toml"));
    let link = tools.join("good/source").join(BUILDER);
    for branch in ["develop", "staging"] {
        let held = show(&folder, &format!("{branch}:{BUILDER}"));
        assert_eq!(held, link.display().to_string());
        assert!(!show(&folder, &format!("{branch}:{GUIDE}")).is_empty());
        let own = show(&folder, &format!("{branch}:.claude/agents/baker.md"));
        assert_eq!(own, "theirs");
    }
    assert_eq!(show(&folder, "staging:bread.py"), "x = 1");
    assert_eq!(show(&folder, "develop:bread.py"), "");
    assert_eq!(show(&folder, &format!("main:{BUILDER}")), "");
    let common = folder.join(".git");
    let held = || -> Vec<(PathBuf, String)> {
        let trees = builder_pool::read_all(&common);
        trees.iter().map(|t| (t.tree.clone(), t.holder())).collect()
    };
    let at = |role: &str| folder.join(".worktrees").join(role);
    let want = vec![
        (at("coordinator"), "coordinator".to_owned()),
        (at("land"), "lane".to_owned()),
    ];
    assert_eq!(held(), want);
    let text = std::fs::read_to_string(at("coordinator").join(BUILDER)).unwrap();
    assert_eq!(text, "the tools'\n");
    assert!(at("land").join(".claude/agents/baker.md").is_file());
    // the trees are no work of the checkout's, and no branch is held by it
    assert_eq!(git(&folder, &["status", "--porcelain"]).unwrap(), "");
    assert!(git(&folder, &["symbolic-ref", "-q", "HEAD"]).is_err());
    let tip = git(&folder, &["rev-parse", "develop"]).unwrap();
    let again = ready(&folder, &tools, NOW).unwrap();
    assert!(again.contains("left as they are"));
    assert_eq!(git(&folder, &["rev-parse", "develop"]).unwrap(), tip);
    assert_eq!(held(), want);
}

// Catches a run cut short read as whole, a branch moved by one that failed, and the next that cannot go on from it: with no kept build, then
// with a `staging` that holds another file at a link's place.
#[test]
fn a_run_cut_short_moves_nothing_and_the_next_goes_on() {
    let (_dir, folder, tools) = project("ready-cut");
    let tip = |b: &str| git(&folder, &["rev-parse", b]).unwrap();
    let first = tip("main");
    let pool = folder.join(".git").join(builder_pool::FILE);
    let why = ready(&folder, &tools.join("nowhere"), NOW).unwrap_err();
    assert!(why.contains("nowhere/good/source"), "{why}");
    git(&folder, &["checkout", "-q", "staging"]).unwrap();
    commit(&folder, BUILDER, "another\n");
    let theirs = tip("staging");
    let why = ready(&folder, &tools, NOW).unwrap_err();
    let held = why.starts_with("`staging` does not take the links: ");
    assert!(held, "{why}");
    assert_eq!((tip("develop"), tip("staging")), (first.clone(), theirs));
    assert!(!pool.exists());
    git(&folder, &["update-ref", "refs/heads/staging", &first]).unwrap();
    // its own commits of both, then nothing left to link
    ready(&folder, &tools, NOW).unwrap();
    assert!(pool.is_file() && tip("develop") == tip("staging"));
    std::fs::remove_file(&pool).unwrap();
    let said = ready(&folder, &tools, NOW).unwrap();
    assert!(said.starts_with("ready for its first task: 0 of "));
}

// Catches a folder with no repository, or none with a commit, told as ready or as a failure of the command, and a branch that stands at the
// origin alone made from `main`.
#[test]
fn what_only_the_project_can_give_is_said() {
    let (dir, folder, tools) = project("ready-lacks");
    let top = dir.path().canonicalize().unwrap();
    for name in ["none", "empty"] {
        let at = top.join(name);
        std::fs::create_dir(&at).unwrap();
        if name == "empty" {
            git(&at, &["init", "-q", "-b", "main"]).unwrap();
        }
        let said = ready(&at, &tools, NOW).unwrap();
        assert!(said.starts_with("not ready for a task yet"), "{said}");
    }
    commit(&folder, ".gitignore", ".worktrees/\n");
    git(&folder, &["checkout", "-q", "-b", "develop"]).unwrap();
    put(&folder, ".settings/project/build.toml", "");
    commit(&folder, ".claude/settings.json", "{}\n");
    commit(&folder, "cake.py", "x = 2\n");
    git(&folder, &["checkout", "-q", "main"]).unwrap();
    let clone = top.join("clone");
    let from = folder.display().to_string();
    git(&top, &["clone", "-q", &from, "clone"]).unwrap();
    let said = ready(&clone, &tools, NOW).unwrap();
    assert!(!said.contains("it has no "), "{said}");
    assert_eq!(show(&clone, "develop:cake.py"), "x = 2");
    let exclude = std::fs::read_to_string(clone.join(".git/info/exclude"));
    assert!(!exclude.unwrap_or_default().contains(".worktrees"));
}

// Catches a git that did not start, and an ignore list that cannot be written, passed over.
// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
// SLOW: a project on disk is made ready
#[test]
fn a_step_that_fails_is_named() {
    let why = super::unstarted(std::io::Error::other("no git"));
    assert_eq!(why, "git: no git");
    let (_dir, folder, tools) = project("ready-unwritable");
    let exclude = folder.join(".git/info/exclude");
    std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    std::fs::write(&exclude, "").unwrap();
    // read and not to be written
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(&exclude, std::fs::Permissions::from_mode(0o444)).unwrap();
    let why = ready(&folder, &tools, "2026-12-28T00:00:00Z").unwrap_err();
    assert!(why.contains(".git/info: "), "{why}");
}

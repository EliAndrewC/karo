// The one resolver of the repository's layout. A guard or a gate crate that needs to know where something is - the main checkout,
// the git common directory, the coordinator's tree, the switch record's home, the tree a carry runs in, where a tree of some role
// is made - should ask this module and not cut a path up by a rule of its own.
//
// The main checkout holds the git common directory (`<checkout>/.git`), and every tree is `<checkout>/.worktrees/<role>`, the
// coordinator's among them. Which tree is the coordinator's is the registry's word, never a name's: the entry of
// `<common>/builder-pool.json` under the reserved holder [`COORDINATOR`](crate::builder_pool::COORDINATOR). A tree that is only named
// `coordinator` there, held by nobody, does not count. A repository whose registry names none is a plain one with no pool, a test's
// scratch world among them: its own checkout stands in for the coordinator's tree ([`Layout::has_coordinator`] tells the two apart).
//
// Until feature 463 a session's tree was a clone, `<checkout>/.clones/<name>`. None stands there now, and [`old_path`] refuses a path there.
//
// Everything here is read from files alone - `.git` a directory, or a worktree's `.git` file naming its git directory, whose
// `commondir` names the common one - so a hook or a gate's path starts no git.

use std::path::{Path, PathBuf};

use crate::builder_pool;

// The directory under the main checkout that holds every tree.
pub const WORKTREES: &str = ".worktrees";

// The directory the session clones stood in until feature 463: read in old records, and refused as a place to work ([`old_path`]).
pub const CLONES: &str = ".clones";

// The one sheet that every session and tree of the project shares, seen from `at` (any path in any tree): [`Layout::shared_sheet`], or, with
// no repository above, that of the project this process works in. None for a project that names no such sheet.
#[must_use]
pub fn shared_sheet(at: &Path) -> Option<PathBuf> {
    let project = karo_project::here();
    let layout = Layout::of(at).or_else(|| Layout::of(project.top.as_deref()?))?;
    Some(layout.shared_sheet(project.file("shared-sheet")?))
}

// A repository's layout, read once from its git common directory and its registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    common: PathBuf,
    coordinator: Option<PathBuf>,
}

impl Layout {
    // The layout of the tree holding `path` (any directory of any tree, or the path of a file in one); None where no `.git` stands
    // above it, or a `.git` file names no `gitdir:`.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        common_dir(path).map(|c| Self::from_common(&c))
    }

    // The project that `path` stands in: the nearest repository above it, its own among them, whose registry names a coordinator. A scratch
    // repository inside a tree names none, so the walk goes on past it to the project around it. None where no
    // repository above names one.
    #[must_use]
    pub fn project_of(path: &Path) -> Option<Self> {
        let start = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        start
            .ancestors()
            .filter(|a| a.join(".git").exists())
            .filter_map(Self::of)
            .find(Self::has_coordinator)
    }

    // The layout of the repository whose git common directory is `common` - the form for a caller that already holds it.
    #[must_use]
    pub fn from_common(common: &Path) -> Self {
        let coordinator = builder_pool::read_all(common)
            .into_iter()
            .find(builder_pool::Tree::coordinator)
            .map(|t| t.tree);
        Self {
            common: common.to_path_buf(),
            coordinator,
        }
    }

    // The layout of a repository whose trees are being made: its git common directory `common`, its coordinator's tree `coordinator`, the
    // registry not read, because the entry naming that tree is written last.
    #[must_use]
    pub fn moving_in(common: &Path, coordinator: &Path) -> Self {
        Self {
            common: common.to_path_buf(),
            coordinator: Some(coordinator.to_path_buf()),
        }
    }

    // Whether the registry names a coordinator's tree: a project with its pool, and not a plain repository.
    #[must_use]
    pub fn has_coordinator(&self) -> bool {
        self.coordinator.is_some()
    }

    // The git common directory: `<checkout>/.git`.
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.common
    }

    // The main checkout: the common directory's parent.
    #[must_use]
    pub fn main_checkout(&self) -> PathBuf {
        self.common.parent().unwrap_or(&self.common).to_path_buf()
    }

    // The coordinator's tree: the registry's entry under [`COORDINATOR`](builder_pool::COORDINATOR), else the main
    // checkout itself.
    #[must_use]
    pub fn coordinator(&self) -> PathBuf {
        self.coordinator
            .clone()
            .unwrap_or_else(|| self.main_checkout())
    }

    // Where the switch record (`.settings/switches.toml`) lives: the coordinator's tree.
    #[must_use]
    pub fn switch_home(&self) -> PathBuf {
        self.coordinator()
    }

    // The one tree a carry may run in: the coordinator's.
    #[must_use]
    pub fn carry_tree(&self) -> PathBuf {
        self.coordinator()
    }

    // Where the tree of `role` is made: `<checkout>/.worktrees/<role>`. A role is the tree's own word: `land`, `check`, `b1` (a
    // builder's, `b<N>`), `pages`, `coordinator`.
    #[must_use]
    pub fn role_tree(&self, role: &str) -> PathBuf {
        self.trees_dir().join(role)
    }

    // The directory the trees stand in under the main checkout, with the entries that every tree shares beside them.
    #[must_use]
    pub fn trees_dir(&self) -> PathBuf {
        self.main_checkout().join(WORKTREES)
    }

    // The shared sheet named `name` (its lock is `<sheet>.lock` beside it), in [`Self::trees_dir`]: every session writes this sheet at
    // once, so it is in no tree's own git directory.
    #[must_use]
    fn shared_sheet(&self, name: &str) -> PathBuf {
        self.trees_dir().join(name)
    }
}

// Where the move out of `.clones/` is written down.
const MIGRATION: &str = "specs/closed/features/463-develop-branch-layout/migration.md";

// The refusal of `path` where it lies under the `.clones/` of a checkout whose registry names a coordinator: no tree stands there, and
// work put there is read by nothing. None for any other path, another repository's own `.clones/` among them: that one names no
// coordinator. The path need not exist.
#[must_use]
pub fn old_path(path: &Path) -> Option<String> {
    let text = path.to_string_lossy();
    let (checkout, _) = text.split_once(&format!("/{CLONES}/"))?;
    let layout = Layout::of(Path::new(checkout)).filter(Layout::has_coordinator)?;
    Some(format!(
        "{text} is in the old layout: no tree stands under {CLONES}/ since the migration ({MIGRATION}). Every tree is under {}; \
the coordinator's is {}",
        layout.trees_dir().display(),
        layout.coordinator().display()
    ))
}

// The file of a kept tools build that holds the path of the main checkout it serves (`karo_base::kept_tree`).
pub const MARK: &str = "main-checkout";

// The main checkout that the running program's kept tools build serves; None for a program that stands in no kept build.
#[must_use]
pub fn served_checkout() -> Option<PathBuf> {
    served_from(&std::env::current_exe().ok()?)
}

fn served_from(exe: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(exe.parent()?.join(MARK)).ok()?;
    Some(PathBuf::from(text.trim_end()))
}

// The main checkout of the project a program works in, where no hook or recipe named it outright: that of the repository holding
// `told` (the caller's `KARO_GUARD_TREE`), else holding the working directory. With no repository there: `told`, else the checkout
// the running build serves, else the working directory. No path is written here, so another project's run never looks in the tools'.
// PROCESS: MAP_DECISIONS_MARKED_APART.one_project_counted
#[must_use]
pub fn checkout(told: Option<&str>) -> PathBuf {
    let told = told.map(PathBuf::from);
    let here = std::env::current_dir().ok();
    told.as_deref()
        .or(here.as_deref())
        .and_then(|p| Layout::project_of(p).or_else(|| Layout::of(p)))
        .filter(|l| l.common().is_dir())
        .map(|l| l.main_checkout())
        .or(told)
        .or_else(served_checkout)
        .or(here)
        .unwrap_or_default()
}

// The git common directory of the tree holding `path`, from the files alone: the nearest `.git` above the path's real form. A
// directory is the answer. A file names its git directory (`gitdir:`, relative to the file or absolute), whose `commondir`
// (relative to it, `../..`) names the common one, or, with no `commondir`, is the answer. None where no `.git` stands above, or a
// `.git` file names no `gitdir:`. The answer is canonical where it exists; a `commondir` that names nothing is joined onto the
// git directory's real form, so the answer holds no `..` of the tree's.
#[must_use]
pub fn common_dir(path: &Path) -> Option<PathBuf> {
    let start = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let found = start
        .ancestors()
        .map(|a| a.join(".git"))
        .find(|g| g.exists())?;
    if found.is_dir() {
        return Some(found);
    }
    let named = named_by(&found)?;
    Some(match named.canonicalize() {
        Ok(dir) => common_of(dir),
        Err(_) => named,
    })
}

// The common git directory that `dir`, a git directory by its real path, names in its `commondir`; `dir` itself where it has none.
fn common_of(dir: PathBuf) -> PathBuf {
    let Ok(named) = std::fs::read_to_string(dir.join("commondir")) else {
        return dir;
    };
    // as git writes it for a linked worktree: two above a real path is a real path, and asks the disk nothing
    if let Some(up) = dir.ancestors().nth(2).filter(|_| named.trim() == "../..") {
        return up.to_path_buf();
    }
    let common = dir.join(named.trim());
    common.canonicalize().unwrap_or(common)
}

// The git directory of exactly the tree whose top is `tree`, its own, where a per-tree state file is kept: `tree/.git` where that
// is a directory or stands nowhere, else the directory its `.git` file names (`gitdir:`, relative to the tree or absolute), which
// is `<common>/worktrees/<id>` for a linked worktree. Never an ancestor's and never the common directory of a linked tree: a
// scratch tree with no git of its own is answered with a path inside itself.
#[must_use]
pub fn own_git_dir(tree: &Path) -> PathBuf {
    let dot = tree.join(".git");
    named_by(&dot).unwrap_or(dot)
}

// [`own_git_dir`] where the files alone settle it: `tree` has a `.git` of its own, and what it is or names holds a `HEAD`, as every git
// directory does. Canonical, as `git rev-parse --absolute-git-dir` prints it. None for anything else, which is left to git and its words.
#[must_use]
pub fn settled_git_dir(tree: &Path) -> Option<PathBuf> {
    let dir = own_git_dir(tree).canonicalize().ok()?;
    dir.join("HEAD").exists().then_some(dir)
}

// The common directory of the tree whose top is `tree`, as `git rev-parse --path-format=absolute --git-common-dir` prints it, where the
// files alone settle it ([`settled_git_dir`]). None is left to git and its words.
#[must_use]
pub fn settled_common_dir(tree: &Path) -> Option<PathBuf> {
    settled_git_dir(tree).and_then(|_| common_dir(tree))
}

// The common directory and the top of `tree`, as `git rev-parse` prints them, where the files alone settle that it is a linked worktree's
// top. A checkout whose `.git` is a directory is left to git, which refuses one whose settings it cannot read or that has no work tree.
#[must_use]
pub fn settled_places(tree: &Path) -> Option<(PathBuf, PathBuf)> {
    named_by(&tree.join(".git"))?;
    settled_common_dir(tree).zip(tree.canonicalize().ok())
}

// The git directory a worktree's `.git` FILE names (`gitdir:`), joined onto the file's directory; None where `dot` is no such file.
fn named_by(dot: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(dot).ok()?;
    let named = Path::new(text.trim().strip_prefix("gitdir:")?.trim());
    Some(dot.parent()?.join(named))
}

// The git directory that every tree of the repository shares, asked of a tree's root. A `.git` file that names a git directory is
// read by [`common_dir`]; anything else gives `<root>/.git`, and a root with no `.git` is never answered with an ancestor's, as
// [`common_dir`]'s walk upward would.
#[must_use]
pub fn common_git_dir(root: &Path) -> PathBuf {
    let g = root.join(".git");
    let Some(named) = named_by(&g).filter(|n| n.as_path() != root.join("")) else {
        return g;
    };
    match named.canonicalize() {
        Ok(dir) => common_of(dir),
        Err(_) => common_dir(root).unwrap_or(g),
    }
}

// A feature's event log: under `KARO_EVENTS_DIR`, else under the git common directory; `_unassigned` for no feature.
#[must_use]
pub fn log_path(root: &Path, feature: &str) -> PathBuf {
    log_path_in(root, feature, &crate::env::opt)
}

// [`log_path`] with its environment given: a gate crate passes the reader its root carries ([`crate::env::Rooted`]).
#[must_use]
pub fn log_path_in(root: &Path, feature: &str, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    log_in(&events_dir(&|| common_git_dir(root), env), feature)
}

// The directory of the event logs: `KARO_EVENTS_DIR`, else under the git common directory, which `common` is asked for only then.
#[must_use]
pub fn events_dir(common: &dyn Fn() -> PathBuf, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    env("KARO_EVENTS_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(|| common().join("karo-events"), PathBuf::from)
}

// The log of `feature` in the directory of the event logs.
#[must_use]
pub fn log_in(events: &Path, feature: &str) -> PathBuf {
    events.join(format!(
        "{}.jsonl",
        if feature.is_empty() {
            "_unassigned"
        } else {
            feature
        }
    ))
}

#[cfg(test)]
mod tests;

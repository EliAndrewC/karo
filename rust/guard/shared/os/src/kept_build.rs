// Which kept build of the tools runs: the one `make running-build` named, else develop's newest good one. The shell's `tools_run`
// (`scripts/hooks/lib/tool-source.sh`) answers the same.

use std::path::{Path, PathBuf};
use std::process::Command;

// The link of the running build in the tools' directory `tools`: `running` where one is named, else `good`.
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
#[must_use]
pub fn link(tools: &Path) -> PathBuf {
    let running = tools.join("running");
    if running.join("commit").exists() {
        running
    } else {
        tools.join("good")
    }
}

// The launcher of our programs, from a tree's top.
pub const LAUNCHER: &str = "scripts/gates/karo-gate.sh";

// The shared tools' directory: `KARO_TOOLS_DIR`, else the account's own; none where the account has no home.
#[must_use]
pub fn tools() -> Option<PathBuf> {
    let named = karo_text::env::opt("KARO_TOOLS_DIR").filter(|v| !v.is_empty());
    let own = || Some(crate::tool::account_home()?.join(".cache/l7r-tools"));
    named.map(PathBuf::from).or_else(own)
}

// The launcher that starts one of our programs for `tree`, as [`script`] finds it. A kept one answers for the project its
// `KARO_PROJECT_TREE` names.
#[must_use]
pub fn launcher(tree: &Path) -> PathBuf {
    script(tree, LAUNCHER)
}

// `asked`, which starts [`launcher`]'s for `tree`, answered for that tree. A kept build's launcher answers for the project it is told, by a
// hook its main checkout and by a recipe the tree `make` runs in, so one asked about a work tree would answer for another.
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
pub fn serve<'a>(asked: &'a mut Command, tree: &Path) -> &'a mut Command {
    match told(tree) {
        Some((name, tree)) => asked.env(name, tree),
        None => asked,
    }
}

// What [`serve`] sets for `tree`, as the variable and its value: for a command that is written out, or that another function starts. None
// where the tree has a launcher of its own.
#[must_use]
pub fn told(tree: &Path) -> Option<(&'static str, PathBuf)> {
    if tree.join(LAUNCHER).is_file() {
        return None;
    }
    let tree = std::path::absolute(tree).unwrap_or_else(|_| tree.to_path_buf());
    Some(("KARO_PROJECT_TREE", tree))
}

// The commit of the running build where that one serves `tree`, as in a project that holds none of our scripts; none where the tree has a
// launcher of its own.
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
#[must_use]
pub fn serving(tree: &Path) -> Option<String> {
    told(tree)?;
    commit(&tools()?)
}

// The commit the running build of the tools' directory `tools` was built from.
fn commit(tools: &Path) -> Option<String> {
    let said = std::fs::read_to_string(link(tools).join("commit")).ok()?;
    Some(said.trim().to_owned()).filter(|c| !c.is_empty())
}

// The command that starts [`launcher`]'s for `tree`, no words given yet.
#[must_use]
pub fn start(tree: &Path) -> Command {
    let mut asked = Command::new(launcher(tree));
    serve(&mut asked, tree);
    asked
}

// Our script `rel` for `tree`: the tree's own, else, in a project that holds none of ours, that of the kept build this program was started
// from (`KARO_GATE_STARTED`), else that of the running build.
#[must_use]
pub fn script(tree: &Path, rel: &str) -> PathBuf {
    let started = karo_text::env::opt("KARO_GATE_STARTED").map(PathBuf::from);
    script_of(tree, rel, started, tools())
}

// The variable by which `make` is told of a makefile to read before it looks for the folder's own.
pub const MAKEFILES: &str = "MAKEFILES";

// `asked`, which starts `make` in the tree `tree`, or a shell that does, told where our targets are should that tree hold no Makefile: the
// running build's `any-tree.mk`, which reads them for a listed project and does nothing elsewhere. One told of a makefile already keeps it. Said
// after what takes the caller's variables off `asked`, which takes this one too.
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
pub fn under_make<'a>(asked: &'a mut Command, tree: &Path) -> &'a mut Command {
    let set = asked.get_envs().find(|(k, _)| *k == MAKEFILES);
    let given = match set {
        Some((_, v)) => v.map(std::ffi::OsStr::to_os_string),
        None => karo_text::env::opt(MAKEFILES).map(Into::into),
    };
    if given.is_some_and(|g| !g.is_empty()) {
        return asked;
    }
    match any_tree(tree, tools()) {
        Some(file) => asked.env(MAKEFILES, file),
        None => asked,
    }
}

// `make` in `tree`, no words given yet, as [`under_make`] tells it.
#[must_use]
pub fn make(tree: &Path) -> Command {
    let mut asked = Command::new("make");
    asked.current_dir(tree);
    under_make(&mut asked, tree);
    asked
}

// The makefile that serves the work tree `tree`, by the tools' directory `tools`: none where it has its own, is no work tree's top, or the
// running build is from before there was one.
fn any_tree(tree: &Path, tools: Option<PathBuf>) -> Option<PathBuf> {
    let own = ["GNUmakefile", "makefile", "Makefile"].map(|f| tree.join(f).exists());
    if own.contains(&true) || !tree.join(".git").exists() {
        return None;
    }
    let file = link(&tools?).join("scripts/gates/any-tree.mk");
    file.is_file().then_some(file)
}

fn script_of(tree: &Path, rel: &str, started: Option<PathBuf>, tools: Option<PathBuf>) -> PathBuf {
    let own = tree.join(rel);
    let started = started.and_then(|s| Some(s.parent()?.to_path_buf()));
    let running = tools.map(|t| link(&t));
    let kept = started.into_iter().chain(running).map(|b| b.join(rel));
    let mut all = std::iter::once(own.clone()).chain(kept);
    all.find(|s| s.is_file()).unwrap_or(own)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a tool that goes on following develop's newest build once a running one is named, or a link whose build is gone.
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    #[test]
    fn the_named_build_goes_before_the_newest_one() {
        let d = crate::tempdir::TempDir::new("kept-build");
        let t = d.path();
        assert_eq!(link(t), t.join("good"));
        std::os::unix::fs::symlink("good.0123", t.join("running")).unwrap();
        assert_eq!(link(t), t.join("good"), "its build is gone");
        std::fs::create_dir(t.join("good.0123")).unwrap();
        std::fs::write(t.join("good.0123/commit"), "0123\n").unwrap();
        assert_eq!(link(t), t.join("running"));
        assert_eq!(commit(t).as_deref(), Some("0123"));
        std::fs::remove_dir_all(t.join("good.0123")).unwrap();
        assert_eq!(commit(t), None);
    }

    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // Catches a build's commit named for a tree that serves itself, and a tree that cannot be made absolute dropped.
    #[test]
    fn a_tree_with_no_launcher_is_told_and_served_by_the_running_commit() {
        let d = crate::tempdir::TempDir::new("kept-serving");
        std::fs::create_dir(d.path().join("good")).unwrap();
        std::fs::write(d.path().join("good/commit"), "0123\n").unwrap();
        karo_text::env::set("KARO_TOOLS_DIR", d.path());
        assert_eq!(serving(d.path()).as_deref(), Some("0123"));
        assert_eq!(
            told(Path::new("")),
            Some(("KARO_PROJECT_TREE", PathBuf::new()))
        );
        std::fs::create_dir_all(d.path().join("scripts/gates")).unwrap();
        std::fs::write(d.path().join(LAUNCHER), "").unwrap();
        assert_eq!(serving(d.path()), None);
    }

    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // Catches a record search, page fetch or crop that dies in a project with no launcher of its own, and one that leaves a tree's own.
    #[test]
    fn a_project_with_no_scripts_is_served_by_the_build_that_started_the_program() {
        let d = crate::tempdir::TempDir::new("kept-launcher");
        let (build, tree) = (d.path().join("good.0123"), d.path().join("project"));
        let at = |p: &Path| p.join("scripts/gates/karo-gate.sh");
        let started = Some(build.join("karo-gate"));
        let served = |t: &Path, by: Option<PathBuf>| script_of(t, LAUNCHER, by, None);
        assert_eq!(served(&tree, started.clone()), at(&tree), "none kept");
        for p in [&build, &tree] {
            assert_eq!(served(&tree, None), at(&tree));
            std::fs::create_dir_all(p.join("scripts/gates")).unwrap();
            std::fs::write(at(p), "").unwrap();
            assert_eq!(launcher(p), at(p), "its own");
            assert_eq!(serving(p), None, "no kept build serves it");
            let serves = if p == &build { &build } else { &tree };
            assert_eq!(served(&tree, started.clone()), at(serves));
        }
        // a hook's guard is started by no gate: the running build's
        std::os::unix::fs::symlink("good.0123", d.path().join("good")).unwrap();
        let other = d.path().join("other");
        let by_hook = script_of(&other, LAUNCHER, None, Some(d.path().to_path_buf()));
        assert_eq!(by_hook, at(&d.path().join("good")));
    }

    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // Catches a `make` of ours that finds no target in a project with no Makefile, one that reads the running build's in a tree with its own,
    // and one whose makefile, given by its caller, is taken from it.
    #[test]
    fn a_make_is_told_of_our_targets_only_where_the_tree_has_no_makefile() {
        let d = crate::tempdir::TempDir::new("kept-make");
        let (tools, tree) = (d.path().join("tools"), d.path().join("shop"));
        let file = tools.join("good/scripts/gates/any-tree.mk");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::create_dir(&tree).unwrap();
        let said = |c: &Command| {
            let mut all = c.get_envs();
            all.find(|(k, _)| *k == MAKEFILES)
                .and_then(|(_, v)| v.map(PathBuf::from))
        };
        let at = tools.to_string_lossy().into_owned();
        karo_text::env::VARS.with(|v| v.borrow_mut().insert("KARO_TOOLS_DIR".into(), at));
        std::fs::write(tree.join(".git"), "").unwrap();
        assert_eq!(said(&make(&tree)), None, "a build from before it");
        std::fs::write(&file, "").unwrap();
        assert_eq!(said(&make(&tree)), Some(file.clone()));
        assert_eq!(make(&tree).get_current_dir(), Some(tree.as_path()));
        let mut own = Command::new("make");
        own.env(MAKEFILES, "/a/rules.mk");
        under_make(&mut own, &tree);
        assert_eq!(said(&own), Some("/a/rules.mk".into()), "its caller's");
        own.env_remove(MAKEFILES);
        under_make(&mut own, &tree);
        assert_eq!(said(&own), Some(file), "the caller's taken off");
        std::fs::remove_file(tree.join(".git")).unwrap();
        assert_eq!(said(&make(&tree)), None, "no work tree");
        std::fs::write(tree.join(".git"), "").unwrap();
        std::fs::write(tree.join("Makefile"), "").unwrap();
        assert_eq!(said(&make(&tree)), None, "its own");
        karo_text::env::VARS.with(|v| v.borrow_mut().clear());
    }

    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // Catches a kept launcher asked about a work tree that answers for the main checkout, and a tree's own told of another project.
    #[test]
    fn the_kept_launcher_is_told_the_tree_it_is_asked_about() {
        let d = crate::tempdir::TempDir::new("kept-told");
        let told = |tree: &Path| {
            let asked = start(tree);
            let mut all = asked.get_envs();
            all.find(|(k, _)| *k == "KARO_PROJECT_TREE")
                .and_then(|(_, v)| v.map(PathBuf::from))
        };
        assert_eq!(told(d.path()).as_deref(), Some(d.path()));
        std::fs::create_dir_all(d.path().join("scripts/gates")).unwrap();
        std::fs::write(d.path().join(LAUNCHER), "").unwrap();
        assert_eq!(told(d.path()), None);
    }
}

// `FACTORY=1`: a fault of the tools found in another project, filed in the project that holds them.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;

use super::super::factory::{away, command};
use super::env_of;
use super::own_file::{changed, file, read, world, KIND, STANDALONE};

const COMMIT: &str = "f52a64fcd956333828e45bdbe4b29c813858e0dc";

// The tools' project `karo` with a launcher that says what it was run with, the project `maps` beside it, and a kept build that serves the
// first, from which this program was started.
fn container(tag: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
    let dir = karo_os::tempdir::TempDir::new(tag);
    let at = dir.canonicalize().unwrap();
    let d = at.display();
    let row = |n: &str| format!("[projects.{n}]\npath = \"{d}/at/{n}\"\nfolder = \"{n}\"\n");
    let list = format!(
        "shared = \"{d}/shared\"\nfactory = \"karo\"\nother = \"\"\n{}{}",
        row("karo"),
        row("maps")
    );
    put(&at, "shared/karo/.settings/project/projects.toml", &list);
    put(&at, "shared/karo/.git/HEAD", "ref: refs/heads/main\n");
    put(&at, "shared/maps/.worktrees/b1/a", "");
    let launcher = at.join("shared/karo/scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
    karo_gate_core::write_executable(
        &launcher,
        "#!/bin/sh\necho \"$PWD|$*|$TASK_FOUND_IN|\"\necho asked >&2\nexit 2\n",
    );
    put(&at, "good/main-checkout", &format!("{d}/shared/karo\n"));
    put(&at, "good/commit", &format!("{COMMIT}\n"));
    karo_text::env::set("KARO_GATE_STARTED", at.join("good/karo-gate"));
    (dir, at)
}

fn asked(cwd: &Path, factory: &str) -> Option<crate::Reply> {
    let words = ["standalone", "--bugfix"].map(str::to_owned);
    away(&words, cwd, &env_of(&[("TASK_FACTORY", factory)]))
}

// Would catch a fault filed in the queue of the project it was found in, one that names neither, and the tools' answer lost.
// Asserts DEFECTS_FIXED_WHERE_FOUND.factory_fault_to_factory.
#[test]
fn a_fault_found_in_another_project_is_filed_in_the_tools_own() {
    let (_dir, at) = container("factory-away");
    let tree = at.join("shared/maps/.worktrees/b1");
    let said = asked(&tree, "1").unwrap();
    let want = format!(
        "{}|task-add standalone --bugfix|Found while working on the project `maps`, on the build `f52a64fcd9` of the tools.|\n",
        at.join("shared/karo").display()
    );
    assert_eq!(said.stdout, want);
    assert_eq!((said.stderr.as_str(), said.code), ("asked\n", 2));
    // started from no kept build, it is the running one that is named
    karo_text::env::set("KARO_GATE_STARTED", at.join("own/karo-gate"));
    karo_text::env::set("KARO_TOOLS_DIR", &at);
    assert_eq!(asked(&tree, "1").unwrap().stdout, want);
    // a filing that did not ask, and one made in the tools' own project, are the project's own
    assert!(asked(&tree, "").is_none() && asked(&tree, "0").is_none());
    assert!(asked(&at.join("shared/karo"), "1").is_none());
}

// Would catch a fault that is dropped, or filed in the wrong queue, with nothing said.
// Asserts DEFECTS_FIXED_WHERE_FOUND.factory_fault_to_factory.
#[test]
fn a_fault_that_cannot_be_placed_is_refused_with_the_reason() {
    let (_dir, at) = container("factory-refused");
    let maps = at.join("shared/maps");
    let why = |cwd: &Path, factory: &str| {
        let said = asked(cwd, factory).unwrap();
        assert_eq!((said.stdout.as_str(), said.code), ("", 2));
        said.stderr
    };
    assert!(why(&maps, "yes").contains("FACTORY=yes: give 1 for yes, 0 for no"));
    assert!(why(&at, "1").contains("make project-add"));
    let launcher = at.join("shared/karo/scripts/gates/karo-gate.sh");
    karo_gate_core::write_executable(&launcher, "#!/no/such/shell\n");
    assert!(why(&maps, "1").contains("could not run"));
    std::fs::remove_file(at.join("good/commit")).unwrap();
    assert!(why(&maps, "1").contains("good/commit"));
    put(&at, "good/main-checkout", "/nonexistent/karo\n");
    assert!(why(&maps, "1").contains("/nonexistent/karo is no repository"));
}

// Would catch a task that lost where its fault was found, and a line to run again that files it in the project's own queue or says it twice.
// Asserts DEFECTS_FIXED_WHERE_FOUND.factory_fault_to_factory.
#[test]
fn the_task_ends_its_details_with_where_the_fault_was_found() {
    let (_dir, root) = world("factory-details");
    let found =
        "Found while working on the project `maps`, on the build `f52a64fcd9` of the tools.";
    let env = [
        KIND,
        ("TASK_FACTORY", "1"),
        ("TASK_FOUND_IN", found),
        ("TASK_DETAILS", "one"),
    ];
    let before = changed(&root);
    let untold = [&env[1..], &[("TASK_KIND", "")]].concat();
    let (said, _) = file(&root, &[], "the lane stops", &untold);
    assert_eq!((said.code, changed(&root)), (2, before));
    let line = said.stderr.lines().last().unwrap();
    assert!(
        line.contains(" DETAILS='one' ORIGIN='new' FACTORY='1' "),
        "{line}"
    );
    let (said, _) = file(&root, &[], "the lane stops", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let text = read(&root, &format!("{STANDALONE}/S1.md")).text;
    let details = format!("**Details.**\n\none\n\n{found}\n\n");
    assert!(text.starts_with(&details), "{text}");
}

// Would catch the filing going by the tree it was asked in: another project's tools and feature, or a build made for that tree alone, which had
// the tools' own tree compile its programs.
// Asserts DEFECTS_FIXED_WHERE_FOUND.factory_fault_to_factory.
#[test]
fn the_filing_there_is_told_nothing_of_the_tree_it_was_asked_in() {
    let (_dir, at) = container("factory-told");
    let ran = command(&[], &at.join("shared/karo"), "found");
    let unset = |name: &str| ran.get_envs().any(|(k, v)| k == name && v.is_none());
    for name in [
        "KARO_PROJECT_TREE",
        "KARO_GATE_OWN_BUILD",
        "SPECIFY_FEATURE",
    ] {
        assert!(unset(name), "{name}");
    }
}

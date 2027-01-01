// What a hand-in confirms of the builder's checks before it does anything, each green as the script make builder-checks runs writes it.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::write_executable;
use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::tests::printing;
use super::super::tests::staged::{second, two};
use super::super::tests::{files, found_saying, handed, landed, nothing_done};
use super::super::{hand_of, kept_work, none as clear, Named};
use super::{git_dir, named, shown, GREENS, KEEPER, WRITER};

mod e2e;
mod whole;

// The line `builder-green.sh` keeps of a green over what `tree` holds, naming `crates`: `make builder-checks`' own, `make crate-checks`'
// where the first is `--tests`. `e2e` tests that the live script writes the same tree and the same words.
pub fn green(tree: &Path, crates: &[&str]) {
    let held = kept_work::snapshot(tree).unwrap();
    let at = git_dir(tree).unwrap().join(GREENS);
    let before = std::fs::read_to_string(&at).unwrap_or_default();
    std::fs::write(at, format!("{before}{held} {}\n", crates.join(" "))).unwrap();
}

// Why the work in `tree` may not be handed in, "" where a green stands for all of it.
fn why(tree: &Path) -> String {
    super::refused(tree, None).unwrap().unwrap_or_default()
}

// Two trees at `staging`'s tip, which holds the script and two crates.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let (dir, root, t01, t02) = two(tag);
    // the script the trees hold knows no green but the lines read here
    printing(WRITER, "");
    for krate in ["one", "two"] {
        let manifest = format!("[package]\nname = \"{krate}\"\n");
        put(&root, &format!("rust/{krate}/Cargo.toml"), &manifest);
        put(
            &root,
            &format!("rust/{krate}/src/lib.rs"),
            "fn first() {}\n",
        );
    }
    put(
        &root,
        karo_project::build::FILE,
        karo_project::testkit::BUILD,
    );
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    write_executable(&root.join(WRITER), "#!/bin/sh\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the crates"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    for tree in [&t01, &t02] {
        git(tree, &["checkout", "-q", "--detach", "refs/heads/staging"]);
    }
    (dir, root, t01, t02)
}

// Work of documents alone in a tree that never ran the checks, and one whose last green git has dropped.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_tree_with_no_green_says_so() {
    let (_dir, _root, t01, _t02) = world("confirmed-none");
    put(&t01, "docs/a.md", "a\n");
    let none = "(none stands in this tree)";
    has(&why(&t01), none);
    let gone = "0123456789012345678901234567890123456789 one\n";
    let at = git(&t01, &["rev-parse", "--absolute-git-dir"]);
    std::fs::write(Path::new(&at).join("builder-green"), gone).unwrap();
    has(&why(&t01), none);
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    let crates = "CRATE=\"rust/one\"";
    has(&why(&t01), crates);
}

// Catches work with no green handed in from a project that holds none of the tools' scripts, as one older than them would be let in.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_project_with_no_scripts_is_asked_for_its_green_by_the_running_build() {
    let (_dir, root, t01, _t02) = world("confirmed-project");
    std::fs::remove_dir_all(t01.join("scripts")).unwrap();
    assert_eq!(why(&t01), "", "no build said to serve it");
    let build = TempDir::new("confirmed-build");
    std::fs::create_dir_all(build.path().join("scripts/gates")).unwrap();
    write_executable(&build.path().join(WRITER), "#!/bin/sh\n");
    karo_text::env::set("KARO_GATE_STARTED", build.path().join("karo-gate"));
    assert_eq!(why(&t01), "", "a tree of the tools' own");
    karo_text::env::set("KARO_PROJECT_TREE", &root);
    has(&why(&t01), "(none stands in this tree)");
    green(&t01, &[]);
    assert_eq!(why(&t01), "");
}

// Catches a project's code in a language that no setting knows handed in with the green of the checks that compile nothing, a repair's too,
// and code of a known kind in no package.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn code_that_nothing_would_test_is_refused_whatever_green_stands() {
    let (_dir, _root, t01, _t02) = world("confirmed-kinds");
    let repair = || {
        super::repair_refused(&t01, None)
            .unwrap()
            .unwrap_or_default()
    };
    put(&t01, "shop/till.py", "x = 1\n");
    green(&t01, &[]);
    has(&why(&t01), "nothing done: shop/till.py is of a kind");
    has(&repair(), "nothing done: shop/till.py is of a kind");
    std::fs::rename(t01.join("shop/till.py"), t01.join("shop/till.rs")).unwrap();
    green(&t01, &[]);
    has(&why(&t01), "shop/till.rs is code by [kinds]");
    // another language's code in a package of cargo's, whose tests say nothing of it
    std::fs::remove_file(t01.join("shop/till.rs")).unwrap();
    let snakes = karo_project::testkit::BUILD.replace("[\".rs\"]", "[\".rs\", \".py\"]");
    put(&t01, karo_project::build::FILE, &snakes);
    put(&t01, "rust/one/src/till.py", "x = 1\n");
    green(&t01, &["one"]);
    has(&why(&t01), "rust/one/src/till.py is code by [kinds]");
    std::fs::remove_file(t01.join("rust/one/src/till.py")).unwrap();
    // a document, and a file of a known kind that is no code
    put(&t01, "shop/till.toml", "x = 1\n");
    put(&t01, "docs/plot.py", "x = 1\n");
    green(&t01, &[]);
    assert_eq!((why(&t01), repair()), (String::new(), String::new()));
}

// Catches a Python project's code handed in with no green of its package, or refused though the project's own tests passed.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in, CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_project_in_another_language_is_asked_for_its_packages_greens() {
    let (_dir, _root, t01, _t02) = world("confirmed-snakes");
    let snakes = "[package]\nmarker = \"pyproject.toml\"\n[kinds]\ncode = [\".py\"]\nother = [\".toml\"]\n[commands]\ntest = \"tools/test\"\n";
    put(&t01, karo_project::build::FILE, snakes);
    put(&t01, "shop/pyproject.toml", "");
    put(&t01, "shop/src/till.py", "x = 1\n");
    green(&t01, &[]);
    has(&why(&t01), "CRATE=\"shop\"");
    green(&t01, &["shop/"]);
    assert_eq!(why(&t01), "");
    put(&t01, "loose.py", "x = 1\n");
    has(&why(&t01), "loose.py is code by [kinds]");
    // the package at the top, as `CRATE=.` names it
    put(&t01, "pyproject.toml", "");
    green(&t01, &["shop"]);
    has(&why(&t01), "CRATE=\".\"");
    green(&t01, &["shop", "."]);
    assert_eq!(why(&t01), "");
}

#[test]
fn a_crate_and_the_paths_shown_are_named_one_way() {
    let none = Path::new("/none");
    assert_eq!(named(none, "rust/a/"), "rust/a");
    assert_eq!(named(none, "guard"), "rust/guard");
    // a bare name one crate bears is that crate, as the checks resolve it; one that two bear is left, and a root package stands first
    let tree = TempDir::new("confirmed-named");
    let root = tree.path();
    for dir in [
        "rust/gate/crates/lane_tier",
        "rust/a/two",
        "rust/b/two",
        "rust/c/shop",
        "shop",
    ] {
        put(root, &format!("{dir}/Cargo.toml"), "[package]\n");
    }
    assert_eq!(named(root, "lane_tier"), "rust/gate/crates/lane_tier");
    assert_eq!(named(root, "rust/a/two/Cargo.toml"), "rust/a/two");
    assert_eq!(named(root, "two"), "rust/two");
    assert_eq!(named(root, "shop"), "shop");
    let paths: Vec<String> = (0..7).map(|n| format!("p{n}")).collect();
    assert_eq!(shown(&paths), "p0, p1, p2, p3, p4 (+2 more)");
}

// Would catch a light tree, which can test no crate, asked for a crate's green.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_light_tree_owes_no_crate_s_green() {
    let name = format!("/nowhere/karo-{}1", karo_text::builder_pool::LIGHT_NAME);
    let changed = ["rust/a/src/lib.rs".to_owned()];
    assert!(super::owed(Path::new(&name), &changed, "abc", &[]).is_empty());
}

// Catches a file that no test reads heard of only at the hand-in, and one asked of a tree with no script of greens.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_file_of_no_known_kind_is_told_ahead() {
    let (_dir, _root, t01, _) = world("confirmed-unknown");
    assert_eq!(super::unknown_held(&t01, None).unwrap(), None);
    put(&t01, "tool.zzz", "x\n");
    let why = super::unknown_held(&t01, None).unwrap().unwrap();
    has(&why, "tool.zzz");
    let read = kept_work::snapshot(&t01).unwrap();
    assert_eq!(super::unknown_held(&t01, Some(&read)).unwrap(), Some(why));
    std::fs::remove_file(t01.join(WRITER)).unwrap();
    assert_eq!(super::unknown_held(&t01, None).unwrap(), None);
}

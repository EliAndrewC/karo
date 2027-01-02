// The hand-in's one format: the program `make format FILE=` runs, asked once of the Rust files the commit will hold, its mends in the commit
// and its refusal the hand-in's. The launcher is a stand-in, which takes one of two blanks out of each file it is given.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::none as clear;
use super::world::stepping;
use super::{at_head, commit, handed, handed_out, landed, nothing_done, pool};

const TIDY: &str = "fn k() {}\n";
const WORK: &str = "rust/a/src/new.rs";

// [`pool`]'s world with a crate, and a launcher that logs its words, exits 2 on a text holding `NONE`, and refuses one holding `BAD`.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    let log = dir.join("asked");
    let script = r#"#!/bin/sh
echo "$KARO_GATE_AS_BUILT $KARO_GATE_NO_BUILD $*" >> LOG
[ "$1 $2" = "rust format" ] || exit 0
for f; do case $f in *.rs)
  ! grep -q NONE "$f" || exit 2
  ! grep -q BAD "$f" || { echo "rust-checks: format on x.rs: formatted"; echo "rust-checks: an assert's message stands"; echo "  $f:3: assert_eq! message"; exit 1; }
  sed -i 's/  / /' "$f"
  echo "rust-checks: $f: 1 assert message(s) moved"; echo "rust-checks: format on $f: formatted" ;; esac; done
"#;
    let script = script.replace("LOG", &log.display().to_string());
    commit(
        &root,
        "a crate",
        &[("rust/a/Cargo.toml", "[package]\nname = \"a\"\n")],
    );
    handed_out(&root, &tree);
    // the tree holds no launcher of ours, so the running build's is asked
    let gates = tree.join("scripts/gates");
    std::fs::create_dir_all(&gates).unwrap();
    karo_gate_core::write_executable(&gates.join("karo-gate.sh"), &script);
    karo_os::testkit::tools_elsewhere(&tree, &dir.join("kept"));
    at_head(&tree);
    (dir, root, tree, log)
}

// The words of each format the launcher was asked for.
fn asked(log: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let formats = text.lines().filter(|l| l.contains(" rust format "));
    formats.map(str::to_owned).collect()
}

// Whether each `git commit` of the hand-in, but its scratch one, skips the hook.
fn commits() -> Rc<RefCell<Vec<bool>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let to = Rc::clone(&seen);
    stepping(move |words| {
        if words.iter().any(|w| w == "commit") {
            to.borrow_mut()
                .push(words.iter().any(|w| w == "--no-verify"));
        }
        None
    });
    seen
}

fn at_staging(root: &Path, file: &str) -> String {
    git(root, &["show", &format!("refs/heads/staging:{file}")])
}

// Would catch the hand-in compiling the program where there is none, leaving the messages for the landing's coverage, formatting a file twice, once here and once in the hook, or
// naming a file no crate owns, at which the program refuses them all.
// Asserts RUST_FORMATTED_ON_COMMIT.once_at_commit.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn the_files_of_the_commit_are_formatted_once_and_the_hook_is_skipped() {
    let (_dir, root, tree, log) = world("hand-in-format");
    put(&tree, WORK, "fn  k() {}\n");
    put(&tree, "docs/loose.rs", "fn  loose() {}\n");
    let seen = commits();
    let said = handed(&tree, &clear);
    landed(&said);
    assert_eq!(asked(&log), [format!("1 1 rust format --file {WORK}")]);
    assert_eq!(seen.borrow().last(), Some(&true));
    assert_eq!(at_staging(&root, WORK).trim(), TIDY.trim());
    has(&at_staging(&root, "docs/loose.rs"), "fn  loose");
    has(&said.stdout, "1 assert message(s) moved\n");
    assert!(!said.stdout.contains("format on"), "{}", said.stdout);
}

// Would catch the code of a project in another language handed in with no format, or a document given to it.
// Asserts RUST_FORMATTED_ON_COMMIT.once_at_commit.
#[test]
fn another_language_s_code_is_formatted_by_the_same_program() {
    let (_dir, root, tree, log) = world("hand-in-format-snakes");
    let snakes = "[package]\nmarker = \"pyproject.toml\"\n[kinds]\ncode = [\".py\"]\nother = [\".toml\"]\n[commands]\ntest = \"tools/test\"\n";
    commit(
        &root,
        "a shop",
        &[
            (karo_project::build::FILE, snakes),
            ("shop/pyproject.toml", ""),
        ],
    );
    at_head(&tree);
    put(&tree, "shop/till.py", "x  = 1\n");
    put(&tree, "docs/a.md", "a\n");
    landed(&handed(&tree, &clear));
    assert_eq!(asked(&log), ["1 1 rust format --file shop/till.py"]);
}

// Would catch a message no mend reaches let through to the landing, or a refusal that does not say what to mend.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn a_message_no_mend_reaches_refuses_the_hand_in_and_is_named() {
    let (_dir, root, tree, _log) = world("hand-in-format-red");
    put(&tree, WORK, "// BAD\n");
    let said = handed(&tree, &clear);
    nothing_done(&root, &said, 2, "hand-in: refused by the format");
    has(&said.stderr, &format!("{WORK}:3: assert_eq! message"));
    assert!(!said.stderr.contains("format on"), "{}", said.stderr);
    // mended, the run again hands it in
    put(&tree, WORK, TIDY);
    landed(&handed(&tree, &clear));
    assert_eq!(at_staging(&root, WORK).trim(), TIDY.trim());
}

// Would catch a program that cannot answer stopping the hand-in, or leaving its code to no formatter: the hook has it then.
// Asserts RUST_FORMATTED_ON_COMMIT.once_at_commit.
#[test]
fn where_the_program_cannot_answer_the_hook_formats() {
    let (_dir, _root, tree, log) = world("hand-in-format-none");
    put(&tree, WORK, "// NONE\n");
    let seen = commits();
    landed(&handed(&tree, &clear));
    assert_eq!(asked(&log).len(), 1);
    assert_eq!(seen.borrow().last(), Some(&false));
}

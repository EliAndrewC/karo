// What a change owes of the checks that compile nothing, and whose red does not count, by the paths that moved.

use super::{lacking, owed, Moved, TABLE};

fn paths(named: &[&str]) -> Vec<Moved> {
    let moved = named.iter().map(|p| match p.strip_prefix('+') {
        Some(new) => (new.to_owned(), true),
        None => ((*p).to_owned(), false),
    });
    moved.collect()
}

// The names owed by a change of `path`, a new file's after a `+`.
fn asked(path: &str) -> String {
    let line = owed(Some(&paths(&[path])), Some(&[]));
    line.strip_prefix("asks").unwrap().trim().to_owned()
}

// The names whose own code `path` is.
fn own(path: &str) -> String {
    let line = lacking(Some(&paths(&[path])), Some(&paths(&[path])));
    line.strip_prefix("lacks").unwrap().trim().to_owned()
}

// Would catch a verb or a make file met first at promotion, a new file with no merge rule or a suite on no roster met there, and a check
// started for work that changes nothing it reads.
// Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
// Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
#[test]
fn a_change_owes_the_checks_that_read_what_it_moved_and_no_other() {
    for (path, want) in [
        ("zz.md", ""),
        ("+zz.md", ""),
        ("+a.rs", ""),
        ("+a.jsonl", ""),
        ("+a.sh", "tooling"),
        (
            "+scripts/make/zz-new.mk",
            "lists scans signals tooling suites",
        ),
        (
            "+scripts/gates/zz-any.mk",
            "merges scans signals tooling suites",
        ),
        ("scripts/gates/zz-any.mk", "scans signals tooling suites"),
        ("+zz.bin", "merges"),
        ("zz.bin", ""),
        ("Makefile", "lists signals tooling suites"),
        ("sub/Makefile", ""),
        ("zz.py", "tooling"),
        (".claude/settings.json", "signals"),
        (".claude/agents/builder.json", ""),
        (".settings/ttt/words.toml", "signals"),
        ("tests/hooks/test-a.sh", "scans tooling suites"),
        ("tests/notes.md", "scans"),
        ("testsuite/notes.md", ""),
        ("rust/gate/Cargo.toml", "features signals tooling"),
        ("other/Cargo.toml", ""),
        ("rust/guard/lib.rs", "signals tooling suites"),
        (
            "rust/gate/programs/rest/src/lib.rs",
            "lists signals tooling",
        ),
        ("rust/gate/programs/rest/src/other.rs", "signals tooling"),
        ("rust/gate/src/tests/operations.rs", "lists signals tooling"),
        (
            "rust/gate/crates/core/src/via_make.rs",
            "lists signals tooling",
        ),
    ] {
        assert_eq!(asked(path), want, "{path}");
    }
    // once for the whole change, each name once between spaces
    let both = owed(
        Some(&paths(&["zz.py", ".claude/settings.json", "a.py"])),
        Some(&[]),
    );
    assert_eq!(both, "asks signals tooling ");
    assert_eq!(owed(Some(&[]), Some(&[])), "asks ");
}

// Would catch a tree that mends a check refused by a build without the mend, and a red let by for an edit beside the check.
#[test]
fn a_check_s_own_code_moved_and_only_that_says_its_red_may_be_false() {
    for (path, want) in [
        ("rust/gate/lib.rs", ""),
        ("+rust/gate/crates/process_checks/new.rs", "idents"),
        ("rust/gate/crates/process_checks/src/checks/x.rs", "idents"),
        ("rust/gate/crates/process_checks/tests.rs", ""),
        ("rust/gate/crates/process_checks/tests/t.rs", ""),
        ("rust/gate/crates/process_checks/src/a/tests/t.rs", ""),
        (
            "rust/gate/crates/checks/src/checks/guard_deps/near.rs",
            "idents",
        ),
        (
            "rust/gate/crates/checks/src/checks/guard_deps/feature_sets.rs",
            "idents features",
        ),
        (
            "rust/gate/crates/checks/src/checks/pipe_race.rs",
            "idents scans",
        ),
        (
            "rust/gate/crates/checks/src/checks/tool_signals.rs",
            "idents signals",
        ),
        (
            "rust/gate/crates/core/src/measure/tool_inventory.rs",
            "signals",
        ),
        (
            "rust/gate/crates/checks/src/checks/rust_tooling.rs",
            "idents tooling",
        ),
        ("rust/gate/crates/core/src/make_files.rs", "lists"),
        ("rust/gate/crates/core/src/merge_rules.rs", "merges"),
        ("rust/gate/crates/rustc/new.rs", "runner"),
        ("rust/gate/crates/rustc_base/new.rs", ""),
        ("rust/gate/crates/comments/src/lib.rs", "runner"),
        ("rust/gate/crates/rustc/src/tests/a.rs", ""),
    ] {
        assert_eq!(own(path), want, "{path}");
    }
}

// Would catch the runner judged by what the other program's build lacks.
#[test]
fn each_program_is_judged_by_its_own_build_and_what_git_cannot_say_is_asked_and_counts() {
    let (check, run) = (
        paths(&["rust/gate/crates/core/src/merge_rules.rs"]),
        paths(&["rust/gate/crates/rustc/new.rs"]),
    );
    assert_eq!(lacking(Some(&check), Some(&run)), "lacks merges runner ");
    assert_eq!(lacking(Some(&run), Some(&check)), "lacks ");
    assert_eq!(lacking(None, None), "lacks ");
    assert_eq!(owed(None, Some(&[])), ALL);
    assert_eq!(owed(Some(&[]), None), ALL);
}

const ALL: &str = "asks every ";

// Would catch a path or a check that the tree or its base added to the table left out, unsaid, by a kept build whose table is older.
#[test]
fn a_build_whose_table_is_older_asks_every_check() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    for file in TABLE {
        assert!(root.join(file).is_file(), "{file}");
        assert_eq!(owed(Some(&[]), Some(&paths(&[file]))), ALL);
    }
    let beside = paths(&["rust/gate/crates/rustc/src/rustc/start.rs"]);
    assert_eq!(owed(Some(&[]), Some(&beside)), "asks ");
}

// The tree's own files, of every kind: each has a rule that merges it or a reason that none need, and each file merged by key
// comes back from its rule as its writer left it.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::git;
use karo_gate_core::merge_rules::{by_kind, drivers, unruled};

use super::super::super::{ident_json, refs_ident, words, PAGE};
use super::super::{is_keyed, merged, BLOCKS, INDEX};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

// The paths git's index holds.
fn tracked() -> String {
    git(&root(), &["-c", "core.quotePath=false", "ls-files"])
}

fn unruled_of<'p>(paths: &[&'p str]) -> Vec<&'p str> {
    unruled(&root(), paths).unwrap().unwrap()
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
// Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
#[test]
fn every_file_has_a_rule_or_a_reason() {
    let paths = tracked();
    let mut left = unruled_of(&paths.lines().collect::<Vec<_>>());
    // a file the tree has deleted and git's index still holds, as a hand-in's work stands on `staging`, needs no rule; nor does a
    // link, which holds a path alone and whose files have their rules where they stand
    left.retain(|p| {
        root()
            .join(p)
            .symlink_metadata()
            .is_ok_and(|m| !m.is_symlink())
    });
    assert_eq!(left, Vec::<&str>::new(), "`make builder-checks` says how");
    // the check itself: a file of a kind none names is found, wherever a tool puts it
    let new = [
        "docs/generated/new.json",
        "docs/process/new.json",
        ".tooling/logs/new.tsv",
        "research/new.js",
        "scripts/new.bin",
        "rust/gate/crates/rustc/src/rustc/new_standing.txt",
        "rust/gate/crates/checks/new.json",
        "rust/phases/new.txt",
    ];
    assert_eq!(unruled_of(&new), new);
}

// Catches a kind that `core` passes as merged and no rule of the carry takes: a builder would add such a file unasked.
// Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
#[test]
fn each_kind_passed_as_merged_has_a_rule_of_the_carry() {
    let paths = tracked();
    let of_the_carry = |path: &str| {
        // a shell program is a person's, merged as text or stopped
        path.ends_with(".sh")
            || path.ends_with(".jsonl")
            || refs_ident(path).is_some()
            || ident_json(path).is_some()
            || words::kind(path).is_some()
    };
    let other: Vec<&str> = paths
        .lines()
        .filter(|p| by_kind(p) != of_the_carry(p))
        .collect();
    assert_eq!(other, Vec::<&str>::new());
    assert_eq!(unruled_of(&[PAGE]), Vec::<&str>::new());
}

// Catches a rule with no driver: a merge that is no carry would then take the file as text; and a driver with no rule, which would stop
// every merge of the file.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn gitattributes_names_the_driver_of_each_keyed_file() {
    let all = tracked();
    // git is asked of those alone that a line for the driver could match, whose last word is a file's whole name
    let lines = std::fs::read_to_string(root().join(".gitattributes")).unwrap();
    let lines = lines.lines().filter_map(|l| l.strip_suffix(" merge=keyed"));
    let names: Vec<&str> = lines.filter_map(|l| l.rsplit('/').next()).collect();
    assert!(names.iter().all(|n| !n.contains(['*', '?', '['])));
    let could = |p: &&str| is_keyed(p) || names.iter().any(|n| p.rsplit('/').next() == Some(n));
    let paths: Vec<&str> = all.lines().filter(could).collect();
    let named = drivers(&root(), &paths).unwrap();
    let keyed = paths.iter().filter(|p| is_keyed(p)).count();
    assert!(keyed > 9, "{keyed}");
    let other: Vec<&&str> = paths
        .iter()
        .zip(&named)
        .filter(|(p, d)| is_keyed(p) != (d.as_deref() == Some("keyed")))
        .map(|(p, _)| p)
        .collect();
    assert_eq!(other, Vec::<&&str>::new());
}

// One in forty of the records of a claims file, in the words that stand there: the two hold 2.6 MB, and a writer's form is the same in each
// record. A record begins at a line whose quote stands at most one blank in.
fn thinned(text: &str) -> String {
    let mut records: Vec<String> = Vec::new();
    let inner = text
        .strip_prefix("{\n")
        .and_then(|t| t.strip_suffix("\n}\n"));
    for line in inner.unwrap().lines() {
        if line.starts_with('"') || line.starts_with(" \"") {
            records.push(line.to_owned());
        } else {
            *records.last_mut().unwrap() += &format!("\n{line}");
        }
    }
    let kept: Vec<&str> = records
        .iter()
        .step_by(40)
        .map(|r| r.trim_end_matches(','))
        .collect();
    assert!(kept.len() > 25, "{}", records.len());
    format!("{{\n{}\n}}\n", kept.join(",\n"))
}

// Catches a rule that writes a file otherwise than its writer does, which every merge would then leave stale.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn each_file_comes_back_as_its_writer_left_it() {
    for path in git(&root(), &["ls-files"]).lines().filter(|p| is_keyed(p)) {
        let whole = std::fs::read_to_string(root().join(path)).unwrap();
        let text = if [INDEX, BLOCKS].contains(&path) {
            thinned(&whole)
        } else {
            whole
        };
        let back = merged(path, [&text, &text, &text]).unwrap();
        assert!(
            back.as_ref() == Ok(&text),
            "{path}: {:?}",
            back.map(|t| t.len())
        );
    }
}

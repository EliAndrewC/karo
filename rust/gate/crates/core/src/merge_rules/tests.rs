// Which files of a tree a test writes have a rule or a reason. The repository's own files are held to it by `land_carry`'s tests.

use super::*;
use karo_os::tempdir::TempDir;

fn put(root: &Path, path: &str, text: &str) {
    let at = root.join(path);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// Catches a kind that the carry merges asked for a reason, and a file near one passed for it.
// Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
#[test]
fn a_kind_is_known_by_its_name() {
    for path in [
        "docs/a.md",
        "rust/x/src/a.rs",
        "scripts/a.sh",
        ".tooling/logs/a.jsonl",
        "Makefile",
        "scripts/make/a.mk",
        "docs/process/A_RULE/refs.json",
        "docs/process/A_RULE/ident.json",
    ] {
        assert!(by_kind(path), "{path}");
    }
    for path in [
        "scripts/gates/any-tree.mk",
        "docs/process/refs.json",
        "docs/process/A_RULE/deeper/refs.json",
        "docs/process/A_RULE/other.json",
        "docs/amd",
    ] {
        assert!(!by_kind(path), "{path}");
    }
}

// Catches a file with neither passed, the two of the night of 2026-12-31 among its likes, and one refused that has a reason, by its name or
// its folder, a driver or a folder of its own.
// Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
#[test]
fn a_file_with_neither_a_rule_nor_a_reason_is_named() {
    let root = TempDir::new("merge-rules");
    crate::ci::fixtures::git(&root, &["init", "-q"]);
    let asked = |paths: &[&'static str]| unruled(&root, paths);
    assert_eq!(asked(&["a.bin"]), Ok(None));
    let reasons = "{\"a person's\": [\"LICENSE\", \"tests/\"]}";
    put(&root, REASONS, reasons);
    put(&root, ".gitattributes", "rows.json merge=keyed\n");
    let sound = [
        "docs/a.md",
        "LICENSE",
        "tests/deep/a.bin",
        "rows.json",
        "specs/open/f/run.csv",
        "docs/process/A/measurements/x.txt",
        "docs/process/A/assessments/x.txt",
        "rust/a/Cargo.toml",
        "rust/a/fixtures/x.txt",
    ];
    assert_eq!(asked(&sound), Ok(Some(Vec::new())));
    let amiss = [
        "scripts/gates/any-tree.mk",
        "docs/process/claims-written-off.txt",
        "LICENSE-2",
        "specs/new.tsv",
        "rust/Cargo.toml.bak",
        "rust/a/src/new.txt",
    ];
    let all: Vec<&str> = sound.iter().chain(&amiss).copied().collect();
    assert_eq!(asked(&all), Ok(Some(amiss.to_vec())));
}

// Catches the names of a whole tree put on one command line, which git cannot be started with once they pass 2 MB, and a batch's answers
// lost or set beside another's paths.
// Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
#[test]
fn more_paths_than_one_command_line_holds_are_each_answered() {
    let root = TempDir::new("merge-rules-many");
    crate::ci::fixtures::git(&root, &["init", "-q"]);
    put(&root, ".gitattributes", "*9.json merge=keyed\n");
    let folder = "a-long-folder-name/".repeat(12);
    let paths: Vec<String> = (0..10_005).map(|n| format!("{folder}{n}.json")).collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    assert!(paths.iter().map(|p| p.len()).sum::<usize>() > 2_097_152);
    let found = drivers(&root, &paths).unwrap();
    assert_eq!(found.len(), paths.len());
    let other = paths
        .iter()
        .zip(&found)
        .find(|(p, d)| p.ends_with("9.json") != d.is_some());
    assert_eq!(other, None);
}

// Catches a list that cannot be read, or a question git did not answer, passed as nothing amiss.
// Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
#[test]
fn a_list_that_cannot_be_read_is_said() {
    let root = TempDir::new("merge-rules-unread");
    put(&root, REASONS, "[]");
    let why = unruled(&root, &["a.bin"]).unwrap_err();
    assert!(why.contains(": not a list of paths under each reason: "));
    put(&root, REASONS, "{}");
    let why = unruled(&root, &["a.bin"]).unwrap_err();
    assert!(why.starts_with("git could not say"), "{why}");
    std::fs::remove_file(root.join(REASONS)).unwrap();
    std::fs::create_dir(root.join(REASONS)).unwrap();
    let why = unruled(&root, &["a.bin"]).unwrap_err();
    assert!(why.starts_with(&format!("{REASONS}: ")), "{why}");
}

// The record's readers and writers that the run's own tests do not reach.

use std::collections::BTreeMap;
use std::fs::File;
use std::time::{Duration, SystemTime};

use karo_os::tempdir::TempDir;

use super::{batched, gave, renew, time, Files, Record, Seen};

// A file at a time long ago, in `rust/a/src` of a scratch tree whose git is held in memory.
fn tree(tag: &str) -> (TempDir, String) {
    let root = TempDir::new(tag);
    karo_gate_core::ci::fixtures::held(root.path(), &[]);
    std::fs::create_dir_all(root.path().join("rust/a/src")).unwrap();
    let path = "rust/a/src/lib.rs".to_owned();
    let at = root.path().join(&path);
    std::fs::write(&at, "fn f() {}\n").unwrap();
    let old = SystemTime::now() - Duration::from_secs(1000);
    File::options()
        .write(true)
        .open(&at)
        .unwrap()
        .set_modified(old)
        .unwrap();
    (root, path)
}

fn record(kept: bool, files: BTreeMap<String, Seen>) -> Record {
    Record {
        kept,
        closed: None,
        files,
    }
}

// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn a_batch_s_blobs_are_read_in_turn_and_a_missing_one_is_none() {
    let out = b"1 blob 2\nhi\n2 missing\n";
    assert_eq!(batched(out, 2), [Some("hi".to_owned()), None]);
}

// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn what_a_file_gave_the_compiler_is_known_only_where_its_text_is_held() {
    let (a, b) = ("a".to_owned(), "b".to_owned());
    let mut known = BTreeMap::new();
    gave(
        &mut known,
        vec![&a, &b],
        vec![Some("fn f() {}".to_owned()), None],
    );
    assert!(known.contains_key("a") && !known.contains_key("b"));
}

// Asserts BUILDER_TREES_FROM_POOL.put_back_file_compiled.
// SLOW: writes a tree and reads it through the held git
#[test]
fn a_file_with_no_code_and_one_beside_the_tree_s_listing_are_read_from_the_tree() {
    let (root, path) = tree("same-code-codes");
    let at = time(&root.path().join(&path)).unwrap();
    let seen = Seen {
        at,
        id: "0".repeat(40),
        code: None,
    };
    let known = record(true, BTreeMap::from([(path.clone(), seen)]));
    assert!(known
        .codes(root.path(), std::slice::from_ref(&path))
        .is_empty());
    renew(root.path(), &known, &Files::new());
    assert_eq!(time(&root.path().join(&path)), Some(at));
}

// A file set back to a time before its writing has no id or text known in the record, so that the next run compiles it.
// Asserts BUILDER_TREES_FROM_POOL.put_back_file_compiled.
// SLOW: writes a tree and reads it through the held git
#[test]
fn a_file_set_back_is_recorded_with_nothing_known_of_it() {
    let (root, path) = tree("same-code-set-back");
    let target = root.path().join("target");
    let file = root.path().join("record");
    record(true, BTreeMap::new())
        .close(root.path(), &target, &file)
        .unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains(&format!("0 0  - {path}")), "{text}");
}

// Catches a file read again for its code where git holds its text, and one behind a link left out of the listing.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
// SLOW: writes a tree and reads it through the held git
#[test]
fn a_file_whose_text_git_holds_is_recorded_by_its_id_alone_and_a_link_s_by_its_target() {
    use std::os::unix::process::ExitStatusExt as _;
    let (root, path) = tree("same-code-held");
    std::os::unix::fs::symlink("lib.rs", root.path().join("rust/a/src/link.rs")).unwrap();
    karo_os::spawn::answering(Some(std::rc::Rc::new(|cmd, input| {
        let asked = cmd.get_args().any(|a| a == "--batch-check");
        asked.then(|| std::process::Output {
            status: std::process::ExitStatus::from_raw(0),
            stdout: input.replace('\n', " blob 10\n").into_bytes(),
            stderr: Vec::new(),
        })
    })));
    let file = root.path().join("record");
    record(false, BTreeMap::new())
        .close(root.path(), &root.path().join("target"), &file)
        .unwrap();
    karo_os::spawn::answering(None);
    let text = std::fs::read_to_string(&file).unwrap();
    for at in [path, "rust/a/src/link.rs".to_owned()] {
        let held_2 = text.contains(&format!(" {} {at}\n", super::UNSAID));
        assert!(held_2, "{text}");
    }
}

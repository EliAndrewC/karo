// A change's files, lines and crates counted by class, and the size read back from the line it is kept on.

use std::path::Path;

use super::{crate_of, files_of, of_files, Lines, Size};

// Catches a file counted once a commit, a prose file counted as code, and a crate counted once a file.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_file_and_a_crate_are_counted_once_and_prose_is_no_code_file() {
    let rows = "3\t1\trust/gate/crates/a/src/x.rs\n2\t0\trust/gate/crates/a/src/x/tests.rs\n\
                1\t1\trust/gate/crates/a/src/x.rs\n4\t0\trust/guard/b/tests/one.rs\n\
                -\t-\tmap/pic.png\nnot a row\n5\t6\tdocs/a.md\n7\t0\trust/gate/crates/{a => c}/src/y.rs\n";
    let size = of_files(&files_of(rows.lines()), Path::new("/nonexistent"));
    let want = Size {
        test: Lines { add: 6, del: 0 },
        code: Lines { add: 11, del: 2 },
        prose: Lines { add: 5, del: 6 },
        test_files: 2,
        code_files: 3,
        crates: 3,
        ..Size::default()
    };
    assert_eq!(size, want);
}

// Catches a crate taken from a folder inside a test's fixtures, or a file of no crate given one.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_file_s_crate_is_the_folder_over_its_src_or_tests() {
    let nested = "rust/gate/crates/a/tests/fixtures/src/x.rs";
    assert_eq!(crate_of(nested), Some("gate/crates/a"));
    assert_eq!(crate_of("rust/Cargo.toml"), None);
    assert_eq!(crate_of("scripts/src/x.sh"), None);
}

// Catches a kept size that loses a count on its way through the log, and one that lacks a count read as 0.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_kept_size_is_read_back_whole_or_not_at_all() {
    let size = Size {
        test_files: 2,
        code_files: 3,
        crates: 1,
        inline: 1,
        commits: 2,
        code: Lines { add: 9, del: 4 },
        ..Size::default()
    };
    let mut kept = serde_json::to_value(&size).unwrap();
    assert_eq!(serde_json::from_value::<Size>(kept.clone()).unwrap(), size);
    kept.as_object_mut().unwrap().remove("crates");
    assert!(serde_json::from_value::<Size>(kept).is_err());
}

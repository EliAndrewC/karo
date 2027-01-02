// The pool's log read back from its end.

use karo_os::tempdir::TempDir;

use super::{read_back, PIECE};

// Catches a log that cannot be read told as one with lines, a line past a whole piece ending the read, and a line that is no JSON or
// another tree's taken for this tree's.
// SLOW: a log longer than a piece is written and read
#[test]
fn only_this_trees_lines_are_read_back_from_any_log() {
    let d = TempDir::new("pool-log");
    let tree = std::path::Path::new("/t/b1");
    assert!(read_back(&d, tree).is_empty());
    let long = "x".repeat(usize::try_from(PIECE).unwrap() + 10);
    let log = format!(
        "{{\"event\": \"take\", \"tree\": \"/t/b1\"}}\n{{\"tree\": \"/t/b10\"}}\nnot json /t/b1\n{long}"
    );
    let at = d.join("log");
    std::fs::write(&at, log).unwrap();
    let got = read_back(&at, tree);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0]["event"], "take");
}

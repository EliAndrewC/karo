use std::cell::Cell;
use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::Grown;
use crate::lane_log::tail::{enable, rows, Rows};

thread_local! {
    // How many rows were put to a reader on this thread.
    static PUT: Cell<usize> = const { Cell::new(0) };
}

// The `n` of each row with its number.
fn numbers(made: &mut Vec<(usize, i64)>, at: usize, l: &Value) {
    PUT.set(PUT.get() + 1);
    made.push((at, l["n"].as_i64().unwrap()));
}

fn append(file: &Path, text: &str) {
    let open = std::fs::OpenOptions::new().append(true).open(file);
    open.unwrap().write_all(text.as_bytes()).unwrap();
}

// Would catch: a pick of the runner going through the whole log again for the line or two added, a line put twice or left out, and what was
// made of a log written anew, of an unended line or of an older reading given for the log as it is.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn only_the_rows_added_are_put_to_what_was_made() {
    enable();
    let dir = karo_os::tempdir::TempDir::new("tail-grown");
    let file = dir.path().join("lane.jsonl");
    std::fs::write(&file, "{\"n\": 1}\n{\"n\": 2}\n").unwrap();
    let made: Grown<Vec<(usize, i64)>> = Grown::default();
    let of = |rows: &Rows| {
        let before = PUT.get();
        let made = made.of(rows, numbers);
        ((*made).clone(), PUT.get() - before)
    };
    let first = rows(&file);
    assert_eq!(of(&first), (vec![(0, 1), (1, 2)], 2));
    assert_eq!(of(&first).1, 0);
    append(&file, "{\"n\": 3}\n");
    assert_eq!(of(&rows(&file)), (vec![(0, 1), (1, 2), (2, 3)], 1));
    // the reading before the append, and the newer kept beside it
    assert_eq!(of(&first), (vec![(0, 1), (1, 2)], 2));
    assert_eq!(of(&rows(&file)).1, 0);
    // a line still being written is read, and put again once it ends
    append(&file, "{\"n\": 4}");
    let all = vec![(0, 1), (1, 2), (2, 3), (3, 4)];
    assert_eq!(of(&rows(&file)), (all.clone(), 1));
    append(&file, "\n");
    assert_eq!(of(&rows(&file)), (all, 1));
    // the log written anew
    std::fs::write(&file, "{\"n\": 9}\n").unwrap();
    assert_eq!(of(&rows(&file)), (vec![(0, 9)], 1));
}

// Would catch: rows a command read for itself taken for the kept log's.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn rows_read_whole_are_gone_through_and_not_kept() {
    let made: Grown<Vec<(usize, i64)>> = Grown::new();
    let rows: Rows = vec![serde_json::json!({"n": 5})].into();
    let (a, b) = (made.of(&rows, numbers), made.of(&rows, numbers));
    assert_eq!(*a, [(0, 5)]);
    assert!(a == b && !Arc::ptr_eq(&a, &b));
}

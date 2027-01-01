// A hold reads each file once, a hold inside it joins it, and a hold ends with its call, a panic's unwinding included.

use super::{files, forget, held, held_last, made, makes, read, reads, text};

#[test]
fn a_hold_reads_once_joins_an_inner_hold_and_ends_with_its_call() {
    let root = crate::tempdir::TempDir::new("shared-held");
    let path = root.join("x.md");
    std::fs::write(&path, "one").unwrap();
    let _ = reads();
    assert_eq!(read(&path).as_deref(), Some("one"));
    assert_eq!(text(&path), "one");
    assert_eq!(reads()[&path], 2);
    let inside = held(|| {
        let first = text(&path);
        std::fs::write(&path, "two").unwrap();
        let inner = held(|| files(&root)("x.md"));
        (first, inner, read(&path), read(&root.join("none.md")))
    });
    assert_eq!(
        inside,
        (
            "one".to_owned(),
            Some("one".to_owned()),
            Some("one".to_owned()),
            None
        )
    );
    assert_eq!(reads()[&path], 1);
    assert_eq!(read(&path).as_deref(), Some("two"));
    let unwound = std::panic::catch_unwind(|| held(|| panic!("inside")));
    assert!(unwound.is_err());
    assert_eq!(read(&path).as_deref(), Some("two"));
    assert_eq!(reads()[&path], 2);
}

// Catches a last hold that reads again, one whose texts are served after it, and one inside another that takes the outer hold's texts away.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn a_last_hold_reads_once_and_ends_with_its_call() {
    let root = crate::tempdir::TempDir::new("shared-held-last");
    let path = root.join("x.md");
    std::fs::write(&path, "one").unwrap();
    let _ = reads();
    let both = || (text(&path), text(&path));
    assert_eq!(held_last(both), ("one".to_owned(), "one".to_owned()));
    assert_eq!(reads()[&path], 1);
    let outer = held(|| (both(), held_last(both), both()));
    assert_eq!(outer.2 .1, "one");
    assert_eq!(reads()[&path], 1);
    std::fs::write(&path, "two").unwrap();
    assert_eq!(text(&path), "two");
}

// Catches a thing made again within a hold, one directory's given for another's, and one kept past the hold's end, a panic's included.
#[test]
fn a_thing_is_made_once_a_directory_in_a_hold_and_each_time_outside_it() {
    let (a, b) = (std::path::Path::new("a"), std::path::Path::new("b"));
    let _ = makes();
    let len = |dir: &std::path::Path, n: usize| *made("length", dir, || n);
    assert_eq!((len(a, 1), len(a, 2)), (1, 2));
    assert_eq!(makes()["length"], 2);
    let inside = held(|| (len(a, 3), held(|| len(a, 4)), len(a, 5), len(b, 6)));
    assert_eq!(inside, (3, 3, 3, 6));
    assert_eq!(makes()["length"], 2);
    assert_eq!(len(a, 7), 7);
    let unwound = std::panic::catch_unwind(|| {
        held(|| {
            let _ = made("length", std::path::Path::new("a"), || 8_usize);
            panic!("inside")
        });
    });
    assert!(unwound.is_err());
    assert_eq!(len(a, 9), 9);
}

// Catches a text or what was made of it still served after the call that holds it wrote the file, and another directory's or another
// thing's dropped with it.
#[test]
fn what_a_held_call_writes_is_read_and_made_again() {
    let root = crate::tempdir::TempDir::new("held-forget");
    let (path, dir) = (root.join("a.txt"), std::path::Path::new("a"));
    let other = std::path::Path::new("b");
    std::fs::write(&path, "one").unwrap();
    let of = |what: &'static str, dir: &std::path::Path, n: usize| *made(what, dir, || n);
    held(|| {
        assert_eq!(read(&path).as_deref(), Some("one"));
        let _ = (of("size", dir, 1), of("size", other, 1), of("name", dir, 1));
        std::fs::write(&path, "two").unwrap();
        forget(&path, dir, &["size"]);
        assert_eq!(read(&path).as_deref(), Some("two"));
        let again = (of("size", dir, 2), of("size", other, 2), of("name", dir, 2));
        assert_eq!(again, (2, 1, 1));
    });
}

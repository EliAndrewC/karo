use super::{kept, place, Place, DIR};
use crate::builder_queue::lasting::RUNNER;
use karo_os::tempdir::TempDir;

// Would catch: an answer made again though nothing it was read from moved, one given after its stamp moved or to another build, one kept in the
// runner or with no stamp, and a torn file taken for an answer.
#[test]
fn an_answer_is_kept_by_its_stamp_and_its_build() {
    let dir = TempDir::new("between");
    let made = std::cell::Cell::new(0);
    let ask = |stamp: Option<&str>| {
        kept(place(dir.path(), "q", stamp), || {
            made.set(made.get() + 1);
            made.get()
        })
    };
    assert_eq!((ask(Some("a")), ask(Some("a"))), (1, 1));
    assert_eq!((ask(Some("b")), ask(Some("b"))), (2, 2));
    assert_eq!(ask(None), 3);
    RUNNER.set(true);
    assert_eq!(ask(Some("b")), 4);
    RUNNER.set(false);
    let here = place(dir.path(), "q", Some("b")).unwrap();
    let text = std::fs::read_to_string(&here.file).unwrap();
    std::fs::write(&here.file, format!("another build's {text}")).unwrap();
    assert_eq!(ask(Some("b")), 5);
    std::fs::write(&here.file, format!("{}\n", here.of)).unwrap();
    assert_eq!((ask(Some("b")), ask(Some("b"))), (6, 6));
    assert_eq!(std::fs::read_dir(dir.path().join(DIR)).unwrap().count(), 1);
}

// Would catch: an answer kept though git failed to give what it was read from, which would stand for as long as the stamp does.
#[test]
fn what_was_read_over_a_git_that_failed_is_not_kept() {
    let dir = TempDir::new("between-failed");
    let none = dir.path().join("none");
    let failed = || karo_records::features::tasks::all_text_at(&none, "HEAD", "1").to_string();
    let ask = |text: &str| {
        let at: Option<Place> = place(dir.path(), "q", Some("a"));
        kept(at, || format!("{text}{}", failed()))
    };
    assert_eq!((ask("x"), ask("y")), ("x".to_owned(), "y".to_owned()));
}

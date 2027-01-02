// The marks of the tasks the GM named a priority: made, made again, taken off, and a file that cannot be read or written.

use karo_os::tempdir::TempDir;

use super::{
    clear, filed, landed, ranked_first, read, set, turned, Named, BY_PROGRAM, FILE, FILED_FIRST,
    PUT_OFF,
};

fn mark(name: &str, words: &str, utc: &str) -> Named {
    Named {
        name: name.to_owned(),
        words: words.to_owned(),
        utc: utc.to_owned(),
    }
}

#[test]
fn a_mark_is_kept_with_its_words_made_again_in_place_and_taken_off_alone() {
    let t = TempDir::new("pool-named");
    assert_eq!(read(t.path()), []);
    set(t.path(), "502 T44", "that was a high priority", "u1").unwrap();
    set(t.path(), "502 T26", "a high priority to fix", "u2").unwrap();
    set(t.path(), "502 T44", "first", "u3").unwrap();
    let both = [
        mark("502 T26", "a high priority to fix", "u2"),
        mark("502 T44", "first", "u3"),
    ];
    assert_eq!(read(t.path()), both);
    assert_eq!(clear(t.path(), "502 T1"), Ok(false));
    assert_eq!(clear(t.path(), "502 T26"), Ok(true));
    assert_eq!(read(t.path()), both[1..]);
}

#[test]
fn a_file_that_does_not_parse_marks_nothing_and_one_that_cannot_be_written_is_said() {
    let t = TempDir::new("pool-named-bad");
    std::fs::write(t.path().join(FILE), "[{\"name\": \"502 T44\"}]").unwrap();
    assert_eq!(read(t.path()), []);
    std::fs::write(t.path().join(FILE), "no json").unwrap();
    assert_eq!(read(t.path()), []);
    let no = set(&t.path().join("none"), "502 T44", "w", "u").unwrap_err();
    assert!(no.contains(FILE), "{no}");
}

#[test]
fn a_mark_follows_its_task_and_one_marked_under_both_names_keeps_the_first() {
    let t = TempDir::new("pool-named-turned");
    for (name, words) in [("502 T1", "one"), ("502 T2", "two"), ("502 T3", "three")] {
        set(t.path(), name, words, "u").unwrap();
    }
    assert_eq!(turned(t.path(), &|n| Some(n.to_owned())), Ok(false));
    let turn = |n: &str| (n != "502 T3").then(|| "standalone S1".to_owned());
    assert_eq!(turned(t.path(), &turn), Ok(true));
    assert_eq!(read(t.path()), [mark("standalone S1", "one", "u")]);
}

// Would catch: what a filing said read as a mark of the GM's, which the watchdog wakes for, lost as another mark is written, or kept for ever; and
// a mark with his words gone with the hand-in.
#[test]
fn what_a_filing_said_is_no_mark_and_goes_as_the_task_lands() {
    let t = TempDir::new("pool-named-off");
    set(t.path(), "502 T44", PUT_OFF, "u1").unwrap();
    set(t.path(), "502 T45", FILED_FIRST, "u1").unwrap();
    set(t.path(), "502 T26", "first", "u2").unwrap();
    set(t.path(), "502 T46", BY_PROGRAM, "u1").unwrap();
    assert_eq!(ranked_first(t.path()), ["502 T45", "502 T46"]);
    let his = [mark("502 T26", "first", "u2")];
    assert_eq!(read(t.path()), his);
    assert_eq!(filed(t.path(), PUT_OFF), ["502 T44"]);
    assert_eq!(filed(t.path(), FILED_FIRST), ["502 T45"]);
    let gone = ["502 T44", "502 T45", "502 T26", "502 T46"].map(str::to_owned);
    landed(t.path(), &gone).unwrap();
    landed(t.path(), &gone).unwrap();
    assert!(filed(t.path(), PUT_OFF).is_empty() && filed(t.path(), FILED_FIRST).is_empty());
    assert_eq!(read(t.path()), his);
}

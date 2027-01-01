use super::super::{designated, pause, pause_as, paused, resume, run, start, Pause};
use super::{clear, read, said, set, Mode, FILE};
use crate::tiers;

const NOW: &str = "2026-12-31T16:11:00Z";

// A pause of the soft cap, which stands for an account with the cap `caps.json` gives none.
fn soft() -> Pause {
    Pause {
        reason: "the cap".to_owned(),
        utc: NOW.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "s3441-none".to_owned(),
            usage: 100.0,
            cap: 100.0,
            resets: None,
        }),
        start: Vec::new(),
        one_by_one: false,
    }
}

// Catches a mode that says something else than the lists and the pause it is read from, one the soft cap does not move, and a mode beneath the
// cap that is lost to it.
// Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
#[test]
fn the_mode_is_what_the_lists_and_the_pause_make_it() {
    let dir = karo_os::tempdir::TempDir::new("pool-hold-mode");
    let common = &dir.path().join(".git");
    std::fs::create_dir_all(common).unwrap();
    assert_eq!(read(common), Mode::Backlog);
    assert!(said(common).starts_with("MODE OF WORK: BACKLOG - the whole queue"));
    assert!(!said(common).contains("On hold"), "{}", said(common));
    run::set(
        common,
        &[("477 T1".to_owned(), None)],
        ("the run", NOW),
        (false, 2, 10),
    )
    .unwrap();
    assert!(said(common).starts_with("MODE OF WORK: DESIGNATED - only the run list's"));
    run::clear(common).unwrap();
    designated::change(common, |d| *d = Some(designated::Designated::default())).unwrap();
    assert!(said(common).starts_with("MODE OF WORK: DESIGNATED - only the designated work"));
    pause_as(common, &soft()).unwrap();
    assert_eq!(read(common), Mode::OneByOne);
    assert!(said(common).contains("DESIGNATED comes back by itself"));
    // a stop of the GM's is no mode: the one beneath stands, and nothing starts
    pause(common, "the GM's stop", NOW).unwrap();
    assert_eq!(read(common), Mode::Designated);
    assert!(said(common).contains("The pool is paused (the GM's stop)"));
    let by = tiers::By {
        why: "a test of it",
        who: "test",
        utc: NOW,
    };
    tiers::set(dir.path(), tiers::VALIDATION, "off", by).unwrap();
    tiers::set(dir.path(), tiers::MAP_WORK, "off", by).unwrap();
    assert!(said(common).contains("On hold in every mode, till the GM says: validation, map."));
}

// Catches a mode the GM set that ends with the cap's pause or their own stop, one that writes over either, and a task they started lost as one
// gives way to the other.
// Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
#[test]
fn one_by_one_stands_beneath_every_pause_and_ends_none() {
    let dir = karo_os::tempdir::TempDir::new("pool-hold-mode-gm");
    let common = dir.path();
    let names = |z: Option<Pause>| z.map(|z| z.start).unwrap_or_default();
    pause_as(common, &soft()).unwrap();
    start::change(common, &|to| to.push("standalone S1".to_owned())).unwrap();
    set(common, "the GM's word", NOW).unwrap();
    assert!(said(common).contains("(the GM set it)"));
    // the cap's record stands above it, and its names are kept beneath
    assert!(paused(common).unwrap().soft_cap.is_some());
    start::change(common, &|to| to.push("standalone S2".to_owned())).unwrap();
    resume(common).unwrap();
    assert!(paused(common).unwrap().one_by_one);
    assert_eq!(names(paused(common)), ["standalone S1", "standalone S2"]);
    start::change(common, &kept).unwrap();
    start::change(common, &|to| to.truncate(1)).unwrap();
    pause_as(common, &soft()).unwrap();
    assert_eq!(names(paused(common)), ["standalone S1"]);
    // their own stop starts nothing, and leaves the mode as it was
    pause(common, "the GM's stop", NOW).unwrap();
    assert!(start::change(common, &kept).is_err());
    assert_eq!(read(common), Mode::OneByOne);
    assert!(said(common).contains("The pool is paused (the GM's stop)"));
    resume(common).unwrap();
    assert_eq!(read(common), Mode::OneByOne);
    // and a mode ended beneath a stop leaves the stop
    pause(common, "the GM's stop", NOW).unwrap();
    clear(common).unwrap();
    clear(common).unwrap();
    assert!(!paused(common).unwrap().names_start());
    assert_eq!(read(common), Mode::Backlog);
    // what cannot be removed is said
    std::fs::create_dir(common.join(FILE)).unwrap();
    assert!(clear(common).unwrap_err().contains(FILE));
}

// Catches a name refused for how it is typed.
// Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
#[test]
fn a_mode_is_named_in_any_spelling() {
    for word in ["ONE BY ONE", "one-by-one", "one_by_one "] {
        assert_eq!(Mode::named(word), Some(Mode::OneByOne));
    }
    assert_eq!(Mode::named("backlog"), Some(Mode::Backlog));
    assert_eq!(Mode::named("critical"), None);
}

fn kept(_: &mut Vec<String>) {}

// Would catch a mode whose file cannot be written told as set.
// Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
#[test]
fn a_mode_that_cannot_be_written_is_said() {
    let dir = karo_os::tempdir::TempDir::new("mode-unwritten");
    std::fs::create_dir(dir.path().join(super::FILE)).unwrap();
    let z = soft();
    assert!(super::put(dir.path(), &z)
        .unwrap_err()
        .contains(super::FILE));
}

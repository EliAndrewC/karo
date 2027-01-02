use serde_json::{json, Value};

use super::super::tests::one::{common, moved, world};
use super::super::tests::{put, read};
use super::{carried, read_back, Settled, LOST};
use karo_lane::pool_hold;

// Would catch: a task that its whole feature's hold held let go by moving it out; an old pass taken for a hold; a name from an earlier move
// dropped by the next.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_move_keeps_a_whole_feature_s_hold_and_every_earlier_name() {
    let (_dir, root) = world("holds-whole");
    let c = common(&root);
    let hold = json!({"tasks": [
        {"name": "9001", "reason": "not yet", "utc": "u", "on": ["session"]},
        {"name": "9001 T05", "state": "an old pass"},
        {"name": "9001 T06", "reason": "its own", "utc": "u", "was": ["standalone S9"]},
    ]});
    put(&c.join(pool_hold::FILE), &hold.to_string());
    for (id, new) in [("T05", "S3"), ("T06", "S4")] {
        let done = moved(&root, &[id, "9001", "standalone"]);
        assert!(done.stdout.contains(new), "{}{}", done.stdout, done.stderr);
    }
    let now: Value = serde_json::from_str(&read(&c.join(pool_hold::FILE))).unwrap();
    assert_eq!(
        now["tasks"],
        json!([
            {"name": "9001", "reason": "not yet", "utc": "u", "on": ["session"]},
            {"name": "standalone S3", "state": "an old pass"},
            {"name": "standalone S4", "reason": "its own", "utc": "u", "was": ["standalone S9", "9001 T06"]},
            {"name": "standalone S3", "reason": "not yet", "utc": "u", "on": ["session"], "was": ["9001 T05"]},
        ])
    );
}

// Would catch: a move whose hold cannot be carried that moves its task all the same.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_move_that_cannot_have_the_lists_lock_is_refused() {
    let (_dir, root) = world("holds-stuck");
    let c = common(&root);
    std::fs::create_dir(c.join(pool_hold::lock::FILE)).unwrap();
    let no = moved(&root, &["T05", "9001", "standalone"]);
    assert_eq!(no.code, 2, "{}", no.stderr);
    assert!(no.stderr.contains("refused, nothing written - "));
    let d = root.join("specs/open/features/9001-x/tasks");
    assert!(d.join("F9001.T05.md").exists());
}

// Would catch: a hold gone by the move's end and nobody told, or the command that sets it again left out.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_gone_at_the_end_is_said_with_its_command() {
    let dir = karo_os::tempdir::TempDir::new("holds-gone");
    let kept = ["9 T1".to_owned(), "9 T2".to_owned()];
    pool_hold::set(&dir, &kept, "why", "u").unwrap();
    assert_eq!(read_back(&dir, &kept), Ok(()));
    pool_hold::clear(&dir, &kept[1..], "a test").unwrap();
    let said = read_back(&dir, &kept).unwrap_err();
    assert!(said.starts_with(LOST), "{said}");
    let held = said.contains("make pool-hold TASKS=\"9 T2\" ON=session");
    assert!(held, "{said}");
    let reply = super::super::answered(Err(said.clone()));
    assert_eq!((reply.code, reply.stderr), (1, format!("{said}\n")));
}

// Would catch: one of 13 moves in a row losing its task's hold to another writer of the holds, or a reader meeting the file half written.
// On the real lock: the world of the other tests answers `flock` itself.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn moves_in_a_row_keep_every_hold_while_others_read_and_write() {
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    let dir = karo_os::tempdir::TempDir::new("holds-row");
    let c: &std::path::Path = &dir;
    let on = ["session".to_owned()];
    let was: Vec<String> = (3381..3394).map(|n| format!("standalone S{n}")).collect();
    pool_hold::set_as(c, &was, ("his word", "u"), (None, &on)).unwrap();
    let over = AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            let other = ["900 T1".to_owned()];
            while !over.load(Relaxed) {
                pool_hold::set(c, &other, "why", "u").unwrap();
                pool_hold::clear(c, &other, "a test").unwrap();
            }
        });
        let reader = s.spawn(|| {
            let mut fewest = was.len();
            while !over.load(Relaxed) {
                fewest = fewest.min(pool_hold::recorded(c).len());
            }
            fewest
        });
        for n in 1..=13 {
            let (old, new) = (format!("S{}", 3380 + n), format!("T{n:02}"));
            let kept = carried(c, &one(&old, &new)).unwrap();
            assert_eq!(kept, [format!("538 {new}")]);
            assert_eq!(read_back(c, &kept), Ok(()));
        }
        over.store(true, Relaxed);
        assert_eq!(reader.join().unwrap(), 13);
    });
    let held = pool_hold::recorded(c);
    for (k, old) in was.iter().enumerate() {
        let name = format!("538 T{:02}", k + 1);
        let h = held.iter().find(|h| h.name == name).unwrap();
        assert_eq!((&h.on[..], &h.was[..]), (&on[..], &[old.clone()][..]));
    }
}

// The move of the standalone task `old` into 538 as `new`, settled.
fn one(old: &str, new: &str) -> Settled {
    Settled {
        closing: "standalone".to_owned(),
        found: super::super::gather::Found::default(),
        dir: std::path::PathBuf::new(),
        taken: vec![(old.to_owned(), new.to_owned())],
        moved: [(super::id_key(old), ("538".to_owned(), new.to_owned()))].into(),
        crossing: std::collections::BTreeMap::new(),
    }
}

// Would catch: a move cut short once its holds are carried, run again under another new id and leaving the hold with the first; or the old id,
// open on `staging` still, covered no more.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_move_cut_short_and_run_again_keeps_the_hold_over_old_and_new() {
    let dir = karo_os::tempdir::TempDir::new("holds-cut");
    let old = ["standalone S3390".to_owned()];
    pool_hold::set(&dir, &old, "his word", "u").unwrap();
    for new in ["T10", "T10", "T11"] {
        let name = format!("538 {new}");
        assert_eq!(carried(&dir, &one("S3390", new)), Ok(vec![name.clone()]));
        let held = pool_hold::recorded(&dir);
        assert_eq!(
            (held.len(), &held[0].name, &held[0].was[..]),
            (1, &name, &old[..])
        );
        for n in [&old[0], &name] {
            assert!(pool_hold::holding(&held, n).is_some(), "{n}");
        }
    }
    // a task the move renamed nowhere, and a hold file of no list, give no hold
    let mut lost = one("S3390", "T12");
    lost.moved.clear();
    assert_eq!(carried(&dir, &lost), Ok(Vec::new()));
    let mut none = json!({});
    assert!(super::held(&json!({}), &mut none, &one("S3390", "T12")).is_empty());
    // a task nothing holds is given no hold
    assert_eq!(carried(&dir, &one("S3391", "T12")), Ok(Vec::new()));
}

// Would catch: the holds changed by a move refused because a list after them cannot be written.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_list_that_cannot_be_written_leaves_every_list() {
    let dir = karo_os::tempdir::TempDir::new("holds-unwritten");
    pool_hold::set(&dir, &["standalone S1".to_owned()], "why", "u").unwrap();
    let file = pool_hold::run::PRIORITY_FILE;
    put(&dir.join(file), "{\"tasks\": []}");
    std::fs::create_dir(dir.join(format!("{file}.{}.tmp", std::process::id()))).unwrap();
    assert!(carried(&dir, &one("S1", "T1")).unwrap_err().contains(file));
    assert_eq!(pool_hold::recorded(&dir)[0].name, "standalone S1");
}

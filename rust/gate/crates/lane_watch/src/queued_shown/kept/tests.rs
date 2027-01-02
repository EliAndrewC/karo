use karo_os::tempdir::TempDir;

use super::{file, keep, number, rows, KEPT_S, LARGE};

const AT: f64 = 1_798_761_600.0;

fn counted(dir: &TempDir, names: &str) {
    let to = dir
        .path()
        .join(karo_queue::builder_queue::policy::count::FILE);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::write(to, format!("1 2 -\n{names}\n")).unwrap();
}

// Would catch: a row at every redraw, or none when a hold alone changed; the hand-ins' `2 queued` read as the builders'; a count that left
// the line unseen; and a task's hold told by the count and not by the holds.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_row_is_kept_as_what_the_line_says_changes() {
    let dir = TempDir::new("queued-kept");
    std::fs::create_dir_all(karo_text::names::lane_dir(dir.path())).unwrap();
    counted(&dir, "standalone S2,standalone S1");
    let line = "1 / 6 builders, 2 designated queued · 3 promoting, 9 queued";
    keep(dir.path(), line, AT);
    keep(dir.path(), line, AT + 15.0);
    let hold =
        r#"{"tasks": [{"name": "standalone S2", "reason": "r", "utc": "2026-12-01T00:00:00Z"}]}"#;
    std::fs::write(dir.path().join(karo_lane::pool_hold::FILE), hold).unwrap();
    keep(dir.path(), line, AT + 30.0);
    keep(
        dir.path(),
        "2 / 6 builders, more wait · 2 queued",
        AT + 45.0,
    );
    let all = rows(dir.path());
    assert_eq!(all.len(), 3, "{all:?}");
    assert_eq!(all[0].tasks, ["standalone S1", "standalone S2"]);
    assert_eq!((all[0].shown, all[0].held.len()), (Some(2), 0));
    assert_eq!(all[1].held, ["standalone S2"]);
    assert_eq!(all[2].shown, None);
    assert_eq!(all[2].said, "2 / 6 builders, more wait");
    keep(
        dir.path(),
        "2 / 6 builders, 2 to come · 9 queued",
        AT + 60.0,
    );
    assert_eq!(rows(dir.path())[3].shown, Some(2));
}

// Would catch: a count lost where its word is changed, the number of builders taken for it, or a part of a tree's name.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_count_is_read_whatever_word_stands_beside_it() {
    for (said, counted, is) in [
        ("1 / 6 builders, 7 designated queued", 3, Some(7)),
        ("1 / 6 builders (b2, b4), 3 to come", 3, Some(3)),
        ("1 / 6 builders, to come: 3", 3, Some(3)),
        ("3 / 6 builders (b3)", 3, None),
        ("1 / 6 builders, 30 to come", 3, None),
        ("1 / 6 builders, 0 to come", 0, None),
    ] {
        assert_eq!(number(said, counted), is, "{said}");
    }
}

// Would catch: a log that grows without end, or one whose sweep drops what a complaint is still judged by.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_large_log_is_swept_of_its_old_rows() {
    let dir = TempDir::new("queued-swept");
    std::fs::create_dir_all(karo_text::names::lane_dir(dir.path())).unwrap();
    keep(dir.path(), "1 / 6 builders, 1 queued", AT - KEPT_S - 60.0);
    keep(dir.path(), "1 / 6 builders, 2 queued", AT - 60.0);
    let blank = " ".repeat(usize::try_from(LARGE).unwrap()) + "\n";
    let text = std::fs::read_to_string(file(dir.path())).unwrap() + &blank;
    std::fs::write(file(dir.path()), text).unwrap();
    keep(dir.path(), "1 / 6 builders, 3 queued", AT);
    let shown: Vec<_> = rows(dir.path()).iter().map(|r| r.shown).collect();
    assert_eq!(shown, [Some(2), Some(3)]);
    assert!(std::fs::metadata(file(dir.path())).unwrap().len() < LARGE);
}

// Would catch: a task a ruling holds kept in the log as one that nothing holds; the holds read at each line made, or kept past the next count.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: a clone with a feature and its ruling on disk, looked through twice.
#[test]
fn a_task_a_ruling_holds_is_kept_as_held() {
    let clone = TempDir::new("queued-ruled");
    let common = clone.path().join(".git");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let feature = clone.path().join("specs/open/features/502-a");
    std::fs::create_dir_all(&feature).unwrap();
    let ruling = r#"{"trigger": "ask:set-down-502-x", "ruling": "continue", "utc": "2026-11-29T00:00:00Z", "what": "Set 502 down now"}"#;
    std::fs::write(feature.join("tasks.md"), "- [ ] T1 a task\n").unwrap();
    let to = common.join(karo_queue::builder_queue::policy::count::FILE);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    let held = |made: u32| {
        std::fs::write(&to, format!("{made} 2 -\n502 T1,standalone S1\n")).unwrap();
        keep(&common, "1 / 6 builders, 2 queued", AT);
        rows(&common).pop().unwrap().held
    };
    assert!(held(1).is_empty());
    std::fs::write(feature.join("arbiter.jsonl"), ruling).unwrap();
    assert!(held(1).is_empty());
    assert_eq!(held(2), ["502 T1"]);
}

// The status line's queued count, kept beside the ranking that made it.

use super::left_rest::handed_in;
use super::*;
use crate::builder_queue::policy::count::{
    names, queued, read, write, COUNT_KEPT_S, FILE, LISTED_KEPT_S,
};
use karo_lane::lane_wake::Reading;

fn now(clone: &Path) -> usize {
    queued(clone, &Reading::new(clone.join(".git")))
}

// The kept count dated `secs` back.
fn date_back(clone: &Path, secs: f64) {
    let file = clone.join(".git").join(FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    let (at, rest) = text.split_once(' ').unwrap();
    let at: f64 = at.parse().unwrap();
    put(&file, &format!("{} {rest}", at - secs));
}

// The count is shown as last made until it is COUNT_KEPT_S old or another run list stands, then made again; a torn file is no count.
#[test]
fn the_count_is_kept_till_it_is_old_or_the_run_list_is_another() {
    let (_dir, clone) = handed_in("count-kept", "- [ ] T01 first\n- [ ] T03 third\n", &[]);
    let first = now(&clone);
    assert!(first >= 2, "{first}");
    let tasks = clone.join("specs/open/features/462-efficiency-backlog");
    karo_os::testkit::tasks::add(&tasks, "- [ ] T09 ninth\n");
    assert_eq!(now(&clone), first, "kept");
    date_back(&clone, COUNT_KEPT_S + 5.0);
    assert_eq!(now(&clone), first + 1, "made again once old");
    put(
        &clone.join(".git/pool-hold.json"),
        r#"{"tasks": [], "run": {"tasks": ["462 T01"], "reason": "r", "utc": "u"}}"#,
    );
    assert_eq!(now(&clone), 1, "of the run list now standing");
    put(&clone.join(".git").join(FILE), "torn");
    assert_eq!(now(&clone), 1);
}

// Whoever ranks keeps the count for the line; under a run list, which counts by its own rule, a ranking writes none.
#[test]
fn a_ranking_keeps_the_count_but_not_over_a_run_list() {
    let (_dir, clone) = handed_in("count-ranked", "- [ ] T01 first\n", &[]);
    let common = clone.join(".git");
    let rank = || {
        let _ = crate::builder_queue::policy::kept::ranked(&clone, &Reading::new(common.clone()));
        std::fs::read_to_string(common.join(FILE)).ok()
    };
    let kept = rank().unwrap();
    let count = kept.split(' ').nth(1).unwrap().to_owned();
    assert_eq!(now(&clone).to_string(), count);
    std::fs::remove_file(common.join(FILE)).unwrap();
    put(
        &common.join("pool-hold.json"),
        r#"{"tasks": [], "run": {"tasks": ["462 T01"], "reason": "r", "utc": "u"}}"#,
    );
    assert_eq!(rank(), None);
}

// A count is read back at the very moment it was made, whatever the part of the second, and to its last second, and not after.
#[test]
fn a_count_is_read_from_the_moment_it_is_made_to_its_last_second() {
    let dir = karo_os::tempdir::TempDir::new("count-moment");
    let seven: Vec<String> = (1..8).map(|n| format!("standalone S{n}")).collect();
    write(dir.path(), "-", &seven, 1_000.9);
    assert_eq!(names(dir.path()), seven);
    assert_eq!(read(dir.path(), "-", 1_000.9), Some(7));
    assert_eq!(read(dir.path(), "-", 1_000.0 + COUNT_KEPT_S), Some(7));
    assert_eq!(read(dir.path(), "-", 1_001.0 + COUNT_KEPT_S), None);
}

// Would catch: the line's count of 2026-12-30T16:17Z, one kept from the 22 s in which a task was let go and briefed again, shown for five
// minutes; and a count of a list whose tasks a clock alone holds, kept as long as a ranking's.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn a_list_s_count_is_made_again_once_a_tree_or_a_hold_moved_or_a_minute_passed() {
    let (_dir, clone) = handed_in("count-listed", "- [ ] T01 first\n- [ ] T03 third\n", &[]);
    let git = clone.join(".git");
    let holds = |held: &str| {
        let list = r#""run": {"tasks": ["462 T01", "462 T03"], "reason": "r", "utc": "u"}"#;
        put(
            &git.join("pool-hold.json"),
            &format!("{{\"tasks\": [{held}], {list}}}"),
        );
    };
    holds("");
    assert_eq!(now(&clone), 2);
    holds(r#"{"name": "462 T01", "reason": "the GM's go", "utc": "x"}"#);
    assert_eq!(now(&clone), 1, "a hold made");
    holds("");
    assert_eq!(now(&clone), 2, "and lifted");
    super::queued::in_tree(&clone, "T01");
    assert_eq!(now(&clone), 1, "a tree taken");
    // what moves none of the files shows within the minute
    let file = git.join(FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    put(&file, &text.replacen(" 1 ", " 9 ", 1));
    assert_eq!(now(&clone), 9, "kept");
    date_back(&clone, LISTED_KEPT_S + 5.0);
    assert_eq!(now(&clone), 1, "old");
}

// Would catch: the whole queue ranked again at each line of the pool's log that no queue is read from (S3318), and a brief that shows late.
#[test]
fn a_list_s_count_stands_through_a_pool_line_no_queue_is_read_from() {
    use std::io::Write as _;
    let (_dir, clone) = handed_in("count-pool-lines", "- [ ] T01 first\n", &[]);
    let git = clone.join(".git");
    put(
        &git.join("pool-hold.json"),
        r#"{"tasks": [], "run": {"tasks": ["462 T01"], "reason": "r", "utc": "u"}}"#,
    );
    let grow = |line: &str| {
        let mut log = std::fs::File::options()
            .create(true)
            .append(true)
            .open(git.join(karo_text::names::POOL_LOG))
            .unwrap();
        writeln!(log, "{line}").unwrap();
    };
    assert_eq!(now(&clone), 1);
    let file = git.join(FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    put(&file, &text.replacen(" 1 ", " 9 ", 1));
    grow(r#"{"event":"priority","list":"standing"}"#);
    grow(r#"{"event":"builder-ended","tree":"/b1"}"#);
    assert_eq!(now(&clone), 9, "kept");
    grow(r#"{"event":"brief","tree":"/b1","detail":"462 T01"}"#);
    assert_eq!(now(&clone), 1, "made again");
}

// Would catch: the messages of every hand-in read twice for one count, once for the designated work and once for the count (S3360).
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
#[test]
fn a_count_of_designated_work_reads_the_hand_ins_messages_once() {
    use super::designated::designate;
    use crate::builder_queue::policy::on_main::LOGS;
    let (_dir, clone) = handed_in(
        "count-messages",
        "- [ ] T06 handed in\n- [ ] T07 waits for a builder\n",
        &[("T06", "462 T06: whole\n"), ("T09", "462 T09: another\n")],
    );
    designate(&clone, &["462 T06", "462 T07"], &[]);
    LOGS.set(0);
    assert_eq!((now(&clone), LOGS.get()), (1, 1));
    // nothing is kept past the count
    std::fs::remove_file(clone.join(".git").join(FILE)).unwrap();
    assert_eq!((now(&clone), LOGS.get()), (1, 2));
}

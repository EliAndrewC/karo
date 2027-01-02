// A task with no rank is given no tree where it overlaps the next tasks of a feature ranked first.

use super::*;
use crate::builder_queue::policy::early::EARLY;
use karo_lane::pool_hold::{named, run::write_priority};

const UTC: &str = "2027-01-01T15:05:00Z";

// Feature 9101 ranked first beside tasks of 462, each named for the path it shares: T20 of 462 and T5 of 9101 are at work.
fn first_world(tag: &str) -> (TempDir, PathBuf) {
    let (dir, clone) = world(tag, &format!("9101 first{WORDS}\n462 all{WORDS}\n"));
    answered(&clone);
    let home = clone.join("specs/open/features/9101-open");
    put(&home.join("spec.md"), OPEN_SPEC);
    karo_os::testkit::tasks::put(&home, "- [ ] T1 [touches: docs/a.md docs/held.md] behind a tree\n- [ ] T2 [touches: docs/next.md] behind a task at work (waits: T5 lands)\n- [ ] T3 [touches: docs/later.md] behind one not begun (waits: T2 lands)\n- [ ] T4 [touches: docs/day.md] [waits-on: F9101.T5] behind a time too (waits: 2999-01-01T00:00:00Z)\n- [ ] T8 [touches: docs/day.md] behind a day after one at work (waits: a full day after T5 lands)\n- [ ] T5 [touches: docs/five.md] at work\n- [ ] T6 [touches: docs/ready.md] ready\n- [ ] T7 [touches: docs/seven.md] [waits-on: F462.T12] behind another feature's\n");
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T20 [touches: docs/a.md] at work\n- [ ] T21 [touches: docs/held.md] one\n- [ ] T22 [touches: docs/next.md] two\n- [ ] T23 [touches: docs/later.md] three\n- [ ] T24 [touches: docs/day.md] four\n- [ ] T26 [kind: docs/tooling] [touches: docs/ready.md] six, a light builder's\n- [ ] T27 [blocking] [touches: docs/ready.md] seven\n- [ ] T28 [touches: docs/ready.md] put first in the GM's words\n- [ ] T29 [touches: docs/ready.md] put first by its number\n- [ ] T30 [touches: docs/free.md] in nobody's way\n- [ ] T12 [touches: docs/ready.md] waited on by 9101 T7\n");
    hold(&clone, &[("462", "T20"), ("9101", "T5")]);
    let common = clone.join(".git");
    write_priority(&common, &["462 T28".to_owned(), "462 T29".to_owned()], UTC).unwrap();
    named::set(&common, "462 T28", "this one first", UTC).unwrap();
    (dir, clone)
}

// The pool's trees, one for each of `tasks`.
fn hold(clone: &Path, tasks: &[(&str, &str)]) {
    let at = |n: usize| clone.join(format!(".worktrees/b{n}"));
    let trees: Vec<Tree> = (tasks.iter().enumerate())
        .map(|(n, (key, t))| tree(&at(n).to_string_lossy(), key, &[t]))
        .collect();
    karo_text::builder_pool::write(&clone.join(".git"), &trees).unwrap();
}

fn offered(r: &Ranking, tasks: &[&str]) -> Vec<bool> {
    let all = names(&r.work);
    let has = |t: &&str| all.contains(&format!("462 {t}"));
    tasks.iter().map(has).collect()
}

// Catches the case of 2027-01-01: a standalone task given a tree while it overlaps a task of a feature ranked first that waits for another
// tree alone, which then waits for both. And the way kept clear for one that cannot start soon, or kept from work with a rank of its own.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_decision.
#[test]
fn work_with_no_rank_waits_for_the_next_tasks_of_a_feature_ranked_first() {
    let (_dir, clone) = first_world("clear-way");
    let r = ranked(&clone, "");
    let why = |n: &str| {
        let p = r.passed.iter().find(|p| p.name == n);
        p.map(|p| p.why.clone()).unwrap_or_default()
    };
    assert!(why("9101 T1").starts_with("overlaps 462 T20's held tree at docs/a.md"));
    for (task, of, when) in [
        (
            "T21",
            "9101 T1, of a feature ranked first, at docs/held.md",
            "once 462 T20 is in",
        ),
        (
            "T22",
            "9101 T2, of a feature ranked first, at docs/next.md",
            "once 9101 T5 is in",
        ),
        (
            "T26",
            "9101 T6, of a feature ranked first, at docs/ready.md",
            "now",
        ),
        (
            "T29",
            "9101 T6, of a feature ranked first, at docs/ready.md",
            "now",
        ),
    ] {
        let want = format!("overlaps {of}: that one goes first, it can start {when} (ahead of it by the GM's words alone: make prioritize T=<task> F=<feature> NAMED=\"<their words>\")");
        assert_eq!(why(&format!("462 {task}")), want);
    }
    assert_eq!(
        offered(&r, &["T21", "T22", "T26", "T29"]),
        [false; 4],
        "in the way"
    );
    assert_eq!(
        offered(&r, &["T23", "T24", "T27", "T28", "T12", "T30"]),
        [true; 6],
        "ranked itself, waited on, or in the way of none that starts soon"
    );
    // its wait over, the ranked task is a pick, ahead of the one it was kept clear of
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [x] T20 [touches: docs/a.md] in\n- [ ] T21 [touches: docs/held.md] one\n",
    );
    hold(&clone, &[("9101", "T5")]);
    let all = names(&ranked(&clone, "").work);
    assert_eq!(all, ["9101 T1", "9101 T6", "461 T82"]);
}

// Catches a place left empty for a ranked task that cannot start: one that the GM holds, and one behind a tree that itself stands still, which
// may wait for the very task kept back.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn no_way_is_kept_clear_for_a_ranked_task_that_stands_still() {
    let (_dir, clone) = first_world("clear-way-still");
    let common = clone.join(".git");
    let early = serde_json::json!({"utc": "2999-01-01T00:00:00Z", "event": "move", "move": EARLY, "task": "462 T20", "why": "waits", "after": "462 T21"});
    put(&common.join("karo-lane/lane.jsonl"), &format!("{early}\n"));
    karo_lane::pool_hold::set(&common, &["9101 T6".to_owned()], "his go", UTC).unwrap();
    let r = ranked(&clone, "");
    assert_eq!(
        offered(&r, &["T21", "T26", "T29", "T22"]),
        [true, true, true, false]
    );
    // behind two trees, or behind a task at work and a tree, of which the one named in its reason is at work and the other stands still
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/461-landing-lane"),
        "- [ ] T76 [touches: docs/held.md docs/two.md] stands still\n",
    );
    hold(&clone, &[("462", "T20"), ("9101", "T5"), ("461", "T76")]);
    let move_ = |task: &str, after: &str| serde_json::json!({"utc": "2999-01-01T00:00:00Z", "event": "move", "move": EARLY, "task": task, "why": "waits", "after": after});
    put(
        &common.join("karo-lane/lane.jsonl"),
        &format!("{}\n", move_("461 T76", "462 T21")),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T20 [touches: docs/a.md] at work\n- [ ] T22 [touches: docs/next.md] two\n- [ ] T25 [touches: docs/b.md] five\n");
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T1 [touches: docs/a.md docs/b.md docs/held.md] behind two trees\n- [ ] T2 [touches: docs/next.md docs/two.md] behind a task and a tree (waits: T5 lands)\n- [ ] T5 [touches: docs/five.md] at work\n");
    let r = ranked(&clone, "");
    let t1 = r.passed.iter().find(|p| p.name == "9101 T1").unwrap();
    assert!(
        t1.why.starts_with("overlaps 462 T20's held tree"),
        "{}",
        t1.why
    );
    assert_eq!(offered(&r, &["T22", "T25"]), [true, true]);
}

// Catches a way kept clear for a ranked task that is not designated, and so would not be handed out when its wait ends.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
// SLOW: builds a repository and ranks its whole queue with git, which is what it proves
#[test]
fn no_way_is_kept_clear_for_a_task_the_designated_work_leaves_out() {
    use karo_lane::pool_hold::designated;
    let (_dir, clone) = first_world("clear-way-designated");
    let common = clone.join(".git");
    designated::change(&common, |d| {
        let names = ["9101 T1", "9101 T6", "462 T21", "462 T22", "462 T26"];
        *d = Some(designated::Designated {
            names: names.map(str::to_owned).to_vec(),
            ..Default::default()
        });
    })
    .unwrap();
    // 9101 T2 starts once T5 is in, but is not designated
    let r = ranked(&clone, "");
    assert_eq!(offered(&r, &["T21", "T22"]), [false, true]);
}

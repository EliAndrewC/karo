// Corners of the ranking and of the designated work that the larger cases pass by.

use std::path::Path;

use super::designated::{designate, tasks};
use super::on_main::{commit, git};
use super::*;
use crate::builder_queue::light::Lights;
use crate::builder_queue::policy::ahead::Lines;
use crate::builder_queue::policy::designated::{standing, why};
use karo_lane::pool_hold::designated::change;

fn members(clone: &Path) -> Vec<String> {
    let set = standing(clone).unwrap();
    set.members.into_iter().map(|m| m.name).collect()
}

// Catches a wait on a whole feature not followed, a feature named twice walked twice, and a task pulled from a feature that
// came into play late left unwalked.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
// SLOW: it walks a repository in memory
#[test]
fn a_wait_on_a_whole_feature_takes_in_its_tasks_and_what_they_wait_on() {
    let (_dir, clone) = world("reached-whole", "");
    tasks(&clone, "470-dep", "- [ ] T1 [waits-on: F480] needs it\n");
    tasks(&clone, "480-other", "- [ ] T1 [waits-on: F490.T1] a\n");
    tasks(&clone, "490-more", "- [ ] T1 b\n- [ ] T2 c\n");
    designate(&clone, &["470 T1", "470", "470"], &[]);
    assert_eq!(members(&clone), ["470 T1", "480 T1", "490 T1"]);
    change(&clone.join(".git"), |d| {
        d.as_mut().unwrap().reset = Some(karo_os::iso::now_secs() + 3600);
    })
    .unwrap();
    // the ranking reads the set for itself, which stands no longer than its week
    let offered = names(&ranked(&clone, "").work);
    assert!(offered.contains(&"490 T1".to_owned()), "{offered:?}");
    assert!(why(&clone, "480", &["T1".to_owned()], false).is_some());
    // weighed again under a designation, which is no run list of the GM's naming
    let r = ranked(&clone, "");
    let labels = &r.read.policy.labels;
    let again = crate::builder_queue::policy::reweighed(&r, &clone, labels);
    assert_eq!(names(&again).len(), names(&r.work).len());
}

// Catches the task that builds an arbiter's fix, or the one a fix is pending on, left out of the set of the task it holds.
// Asserts POOL_TREES_KEPT_BUSY.designated_only, ROUND_ARBITER_RULES_AT_TRIPWIRE.work_a_fix_refuses_waits.
// SLOW: it walks a repository in memory
#[test]
fn a_member_held_by_a_tooling_fix_takes_in_the_task_that_builds_it() {
    let (_dir, clone) = world("reached-fix", "");
    tasks(
        &clone,
        "470-dep",
        "- [ ] T1 held\n- [ ] T2 builds it (ask:x-stuck)\n- [ ] T3 pending on\n",
    );
    let open = "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end it\"}\n";
    let rows = clone.join("specs/open/features/470-dep/arbiter.jsonl");
    let staged = |text: &str| {
        put(&rows, text);
        commit(&clone, "ruled");
        git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
        git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    };
    staged(open);
    designate(&clone, &["470 T1"], &[]);
    assert_eq!(members(&clone), ["470 T1", "470 T2"]);
    let pending = "{\"status\": \"pending\", \"fix_of\": \"ask:x-stuck\", \"task\": \"470 T3\"}\n";
    staged(&format!("{open}{pending}"));
    assert_eq!(members(&clone), ["470 T1", "470 T3"]);
}

// Catches a hand-in that left a rest unread by the set.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
// SLOW: it walks a repository in memory
#[test]
fn a_task_left_open_to_its_rest_takes_the_rest_into_the_set() {
    let (_dir, clone) = super::left_rest::handed_in(
        "reached-rest",
        "- [ ] T06 the readers\n- [ ] T27 the rest\n- [ ] T50 unlanded\n",
        &[
            ("T06", "462 T06: part\n\nLeaves open: T06 -> T27\n"),
            ("T50", "462 T50: part\n"),
        ],
    );
    designate(&clone, &["462 T06"], &[]);
    assert_eq!(members(&clone), ["462 T06", "462 T27"]);
}

// Catches a wait on a range of ids read as its ends, or as nothing.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_wait_on_a_range_names_each_open_task_in_it() {
    let open = |_: &str| {
        let boxed = |id: &str| (id.to_owned(), "x".to_owned());
        Some(vec![boxed("T1"), boxed("T3"), boxed("T4")])
    };
    let mut lines = Lines::new(&open);
    let said = lines.said("470", "(waits: T1-T3 land) x");
    let on: Vec<&str> = said.iter().map(|(_, t, _)| t.as_str()).collect();
    assert_eq!(on, ["T1", "T3"]);
}

// Catches the class of a labeled task said as another.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_task_next_by_its_label_is_said_so() {
    assert_eq!(Class::Next.word(), "next by its label");
}

// Catches a ranking weighed again that loses a task, or an unlisted task's own line.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// SLOW: it ranks a repository in memory
#[test]
fn a_ranking_weighed_again_with_the_same_labels_reads_the_same() {
    let (_dir, clone) = world("reached-reweighed", "");
    answered(&clone);
    let r = ranked(&clone, "");
    let again = crate::builder_queue::policy::reweighed(&r, &clone, &r.read.policy.labels);
    assert_eq!(names(&again), names(&r.work));
}

// Catches an open task read where the tiers stand and missed at `staging`.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// SLOW: it reads a repository in memory
#[test]
fn the_open_tasks_are_read_at_staging_where_the_tiers_stand() {
    let (_dir, clone) = world("reached-staged", "");
    tasks(&clone, "470-dep", "- [ ] T1 staged\n");
    commit(&clone, "filed");
    for branch in ["refs/heads/develop", "refs/heads/staging"] {
        git(&clone, &["update-ref", branch, "HEAD"]);
    }
    let open = crate::builder_queue::policy::goal::open_tasks(&clone);
    assert!(open.iter().any(|(name, _, _)| name == "470 T1"));
}

// Catches a task that only ticks, or one of coverage work, read as any other.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches, BUILDER_TREES_FROM_POOL.coverage_kept_in_one.
// SLOW: it reads task files
#[test]
fn a_line_s_tags_say_whether_it_ticks_or_covers() {
    let (_dir, clone) = world("reached-lights", "");
    tasks(
        &clone,
        "470-dep",
        "- [ ] T1 [coverage] lines\n- [ ] T2 plain\n",
    );
    let lights = Lights::at(&clone, &clone.join(".git"), 0);
    let asked = |t: &str| [t.to_owned()];
    assert!(lights.covers("470", &asked("T1")) && !lights.covers("470", &asked("T2")));
    assert!(!lights.ticks("470", &asked("T2")));
}

// Catches a wait that another open line states by `lands before` left out of the piece's own.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_line_that_lands_before_a_task_is_waited_on_by_it() {
    let lines = [("T1", "the one"), ("T2", "lands before T1")];
    let facts = crate::builder_queue::Facts {
        key: "470".to_owned(),
        ticked: std::collections::BTreeSet::new(),
        open: lines.map(|(t, l)| (t.to_owned(), l.to_owned())).into(),
    };
    let piece = crate::builder_queue::Entry {
        tasks: vec!["T1".to_owned()],
        paths: Vec::new(),
        waits: Vec::new(),
    };
    let joined = crate::builder_queue::lined::joined(&[piece], &facts);
    assert_eq!(joined[0].waits, ["T2"]);
}

// Catches a repair entry's batch not followed to its state.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_is_resolved_to_the_batch_its_line_names() {
    use karo_lane::lane_log::{Batch, BatchState};
    let batches = [Batch {
        id: "lane-1".to_owned(),
        changes: Vec::new(),
        lines: Vec::new(),
        state: BatchState::Landed,
    }];
    let repairs = [serde_json::json!({"repair": "r1", "batch": "lane-1"})];
    let found = crate::builder_queue::lane::resolve("r1", &batches, &repairs);
    assert_eq!(found, Some(("lane-1".to_owned(), BatchState::Landed)));
}

// Catches a reading made twice within one scope.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_reading_is_kept_while_its_scope_stands() {
    use crate::builder_queue::memo::{kept, Scope};
    let _scope = Scope::begin();
    let at = Path::new("/reached/memo");
    let both = (kept("reached", at, || 1), kept("reached", at, || 2));
    assert_eq!(both, (1, 1));
}

// Catches a task that is a ticked line of a list, added on `staging` alone, said to have no commit that brought it.
// (An open box of `tasks.md` is read by nothing, so a ticked one is the line left to a task with no file.)
// Asserts TASK_TICK_BRANCH.waits_read_develop.
// SLOW: it reads a repository in memory
#[test]
fn a_listed_line_on_staging_alone_is_named_by_the_commit_that_added_it() {
    let (_dir, clone) = world("reached-listed", "");
    let of = clone.join("specs/open/features/480-listed");
    std::fs::create_dir_all(&of).unwrap();
    put(&of.join("spec.md"), crate::testkit::OPEN_SPEC);
    let list = of.join("tasks.md");
    commit(&clone, "the start");
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    put(&list, "- [x] T90 ticked as a line\n");
    commit(&clone, "the line filed");
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let said = crate::builder_queue::policy::unpromoted::wait(&clone, "480", "T90");
    assert!(said.contains("the line filed"), "{said}");
}

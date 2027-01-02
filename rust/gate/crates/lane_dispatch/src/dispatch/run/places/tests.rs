// Would catch a place given away while the builder of a stopped task is being started in its tree: a second builder past the recorded
// count, or a brief refused for it, which then held its task back (538 T20, seen under load 83 to 102 on 2027-01-01).

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_lane::lane_wake::Reading;
use karo_lane::tiers::{set, BUILDER_COUNT, RUN_DISPATCH};
use karo_text::builder_pool::{self, Tree};
use serde_json::json;

use super::super::tests::{run_list, BY};
use super::super::{stopped, DISPATCHED};
use super::{has, taken};
use crate::dispatch::stand::{repo, Stand};
use crate::{log, moves};

const SINCE: &str = "2026-12-22T01:00:00Z";

// A clone of one builder's place whose trees b1 and b2 are held for 900 T1 and T2, the builder of each briefed by hand and ended.
fn world(tag: &str) -> (Stand, PathBuf) {
    let (t, common) = repo(tag);
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    set(t.path(), BUILDER_COUNT, "1", BY).unwrap();
    run_list(&common, &["900 T1", "900 T2"], SINCE);
    let (mut trees, mut lines) = (Vec::new(), String::new());
    for n in 1..=2 {
        let tree = t.path().join(format!("b{n}"));
        std::fs::create_dir_all(&tree).unwrap();
        let (brief, end) = (
            json!({"utc": SINCE, "event": "brief", "tree": tree, "detail": format!("900 T{n}"), "kind": "fix", "hand": true}),
            json!({"utc": "2026-12-22T03:18:00Z", "event": "builder-ended", "tree": tree, "started": "2026-12-22T01:00:30Z", "transcript": t.path().join("gone.jsonl")}),
        );
        lines.push_str(&format!("{brief}\n{end}\n"));
        trees.push(Tree {
            tree,
            feature: "900".to_owned(),
            tasks: vec![format!("T{n}")],
            since: SINCE.to_owned(),
        });
    }
    builder_pool::write(&common, &trees).unwrap();
    put(&common, karo_text::names::POOL_LOG, &lines);
    (t, common)
}

// The line of T<n>'s start written, as the start writes it once its builder runs.
fn sent(common: &Path, n: usize) {
    let tree = common.parent().unwrap().join(format!("b{n}"));
    let mv = json!({"move": DISPATCHED, "task": format!("900 T{n}"), "agent_log": format!("/a/{n}.log"), "builder": tree, "run": SINCE});
    log::append(common, "2026-12-22T03:58:00Z", moves::MOVE, &mv).unwrap();
}

fn named(n: &str) -> Vec<String> {
    vec![n.to_owned()]
}

// The start's line is written here while its tree still reads as idle: what a pick meets whose reading of the processes came before the
// builder and whose reading of the log came after it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_stopped_task_being_started_has_its_place_whatever_its_tree_reads_as() {
    let (_t, common) = world("t20-new");
    let all = builder_pool::read(&common);
    let count = |trees: &[Tree], builders: usize, under: &[String]| {
        taken(&Reading::new(common.clone()), trees, builders, under)
    };
    // before its start's line: its own place as a stopped one, counted once where it is under way too
    assert_eq!(count(&all[..1], 1, &[]), 1);
    assert_eq!(count(&all[..1], 1, &named("900 T1")), 1);
    sent(&common, 2);
    assert_eq!(count(&all, 2, &named("900 T1")), 0, "T2's place is open");
    sent(&common, 1);
    assert_eq!(count(&all[..1], 1, &named("900 T1")), 1);
    // ended and not read yet, with no start under way: its place is open
    assert_eq!(count(&all[..1], 1, &[]), 0);
    // a repair's tree stands outside the count
    assert_eq!(count(&all[..1], 1, &named("900 T1 (repair r9)")), 0);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_next_stopped_task_waits_for_the_place_of_the_one_being_started() {
    let (_t, common) = world("t20-stopped");
    sent(&common, 1);
    let due = stopped::due(&common);
    assert_eq!(due.iter().map(|s| s.name()).collect::<Vec<_>>(), ["900 T2"]);
    assert!(!has(&common, &due, &named("900 T1")));
    assert!(has(&common, &due, &[]));
}

// Catches a stopped task briefed again under a pause that starts nothing, or one the GM named under the soft cap's that is not.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn a_stopped_task_is_briefed_again_under_a_pause_only_where_the_gm_named_it() {
    let (_t, common) = world("t538-paused");
    assert!(has(&common, &[], &[]), "none to place");
    let at = karo_os::iso::parse("2026-12-22T04:00:00Z").unwrap();
    let picked = || stopped::pick(&common, (&[], &[]), (at, 60.0), false).map(|(name, _)| name);
    karo_lane::pool_hold::pause(&common, "the GM's pause", SINCE).unwrap();
    assert_eq!(picked(), None);
    let soft = |start: &str| karo_lane::pool_hold::Pause {
        start: vec![start.to_owned()],
        one_by_one: false,
        reason: "the weekly soft cap (100%) is reached".to_owned(),
        utc: SINCE.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "t538-none".to_owned(),
            usage: 100.0,
            cap: 100.0,
            resets: None,
        }),
    };
    for (start, goes) in [("900 T9", None), ("900 T1", Some("900 T1"))] {
        karo_lane::pool_hold::pause_as(&common, &soft(start)).unwrap();
        assert_eq!(picked().as_deref(), goes);
    }
}

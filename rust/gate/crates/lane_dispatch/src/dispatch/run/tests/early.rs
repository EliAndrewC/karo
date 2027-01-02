// A run-list builder that stopped before building, too early, leaves its task held off, or the runner would brief it again at
// once for the next builder to find too early. One `run-early` move is written at its end beside the end's own, and the ranking
// passes the task over until its time (`karo_queue`'s `policy::early`).

use serde_json::json;

use super::repo;
use crate::dispatch::builder::FIELD;
use crate::dispatch::run::{ended, DISPATCHED, ENDED};
use crate::{log, moves};
use karo_queue::builder_queue::policy::early::{standing, EARLY};

// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_builder_that_stopped_too_early_leaves_its_task_held_off() {
    let (t, common) = repo("t73-ended");
    let proc = t.path().join("proc");
    let reports = common.join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    let report = reports.join("499-T63.md");
    std::fs::write(&report, "STATE: 499 T63; stopped before building: too early, not before 2999-01-01T00:00Z; tree released\nFOR THE SESSION: brief it again no earlier than that\n").unwrap();
    let mv = json!({"move": DISPATCHED, "task": "499 T63", "run": "u", "pid": 4242, "agent_log": "/a/63.log", FIELD: "/pool/b3", "marker": "run-499-T63", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-21T02:00:00Z", moves::MOVE, &mv).unwrap();
    let made = ended(
        &common,
        &crate::dispatch::tests::no_env,
        "2026-12-21T02:12:00Z",
        &proc,
    );
    assert_eq!(made.len(), 2, "{made:?}");
    let named = |m: &str| {
        log::read(&common)
            .to_vec()
            .into_iter()
            .filter(|l| l["move"] == m)
            .collect::<Vec<_>>()
    };
    assert_eq!(named(ENDED).len(), 1);
    let early = named(EARLY);
    assert_eq!(early.len(), 1);
    // no box of it is read here, so nothing is kept to tell a change by
    assert!(early[0]["reads"].is_null());
    assert_eq!(early[0]["until"], json!("2999-01-01T00:00:00Z"));
    // its own builder was briefed after the pass that read its end had begun: that brief ends no hold
    let brief = json!({"utc": "2026-12-21T02:12:01Z", "event": "brief", "detail": "499 T63"});
    std::fs::write(common.join("builder-pool.log"), format!("{brief}\n")).unwrap();
    let held = standing(&common, t.path(), karo_os::iso::now());
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].why, "its run-list builder stopped before building (too early, not before 2999-01-01T00:00Z): held off not before 2999-01-01T00:00:00Z");
}

// 532 T23's STATE line: its task gets no hold, and its end owes another builder though its report asks nothing. Would catch it held
// off four hours as stopped too early.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_builder_stopped_at_its_context_cap_is_not_held_off() {
    let (t, common) = repo("s2744-ended");
    let proc = t.path().join("proc");
    let report = common.join("karo-reports/532-T23.md");
    std::fs::create_dir_all(common.join("karo-reports")).unwrap();
    std::fs::write(&report, "STATE: stopped before building was finished, at the context cap (301k tokens)\nFOR THE SESSION: nothing owed\n").unwrap();
    let mv = json!({"move": DISPATCHED, "task": "532 T23", "run": "u", "pid": 4242, "agent_log": "/a/23.log", FIELD: "/pool/b5", "marker": "run-532-T23", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-29T01:00:00Z", moves::MOVE, &mv).unwrap();
    let env = crate::dispatch::tests::no_env;
    let made = ended(&common, &env, "2026-12-29T01:42:00Z", &proc);
    let lines = log::read(&common).to_vec();
    assert!(!lines.iter().any(|l| l["move"] == EARLY));
    assert!(lines
        .iter()
        .any(|l| l["move"] == ENDED && l["owes"] == true));
    let said = made[0]["line"].as_str().unwrap();
    assert!(said.contains("nothing awaited"), "{said}");
}

// A stop that owes nothing is said as one held off, not as a hand-in; the move keeps how the task's own file reads, so that one
// changed since is offered again at once.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_stop_that_owes_nothing_is_said_held_off_and_keeps_how_its_task_reads() {
    let (t, common) = repo("t538-early");
    let home = "specs/open/features/499-x";
    karo_gate_core::ci::fixtures::tasks(t.path(), home, &["T63 open"]);
    super::git(t.path(), &["add", "-A"]);
    super::git(t.path(), &["commit", "-qm", "tasks"]);
    super::git(t.path(), &["branch", "-f", "staging"]);
    let report = common.join("karo-reports/499-T63.md");
    std::fs::create_dir_all(common.join("karo-reports")).unwrap();
    std::fs::write(&report, "STATE: 499 T63; stopped before building: too early, not before 2999-01-01T00:00Z; tree released\nFOR THE SESSION: nothing owed\n").unwrap();
    let mv = json!({"move": DISPATCHED, "task": "499 T63", "run": "u", "pid": 4242, "agent_log": "/a/63.log", FIELD: "/pool/b3", "marker": "run-499-T63", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-21T02:00:00Z", moves::MOVE, &mv).unwrap();
    let env = crate::dispatch::tests::no_env;
    let proc = t.path().join("proc");
    let made = ended(&common, &env, "2026-12-21T02:12:00Z", &proc);
    let line = made[0]["line"].as_str().unwrap();
    assert!(line.contains("stopped and its task is held off"), "{line}");
    let early = super::moves_named(&common, EARLY);
    assert!(early[0]["reads"].is_string(), "{early:?}");
}

// A run-list builder whose API key ran out of credit, resumed on the next account.

use serde_json::json;

use super::super::moves_named;
use super::{dispatch_with, held, pool, swept, told, woke, RUN};
use crate::dispatch::account::refused::described::{env, keys, launched, launches, refused};
use crate::dispatch::builder::FIELD;
use crate::dispatch::run::launch::BRIEFING_KNOB;
use crate::dispatch::run::{restart, resume, started_at, switched, CGROUP, DISPATCHED, ENDED};
use crate::log;

// Catches a builder whose key ran out read as one that failed: its task briefed anew, counted as a try, or the session woken.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_whose_key_ran_out_is_resumed_and_counts_as_no_try() {
    let h = held("s3647-run", "NOT met: a draft");
    keys(h.t.path());
    let out = launched(&h.common, h.t.path(), (&h.tree, "run-477-T16"));
    dispatch_with(&h, &out, "2026-12-14T08:02:00Z", &json!({"passed": "x"}));
    // the first dispatch, its end read already
    let first = json!({"move": ENDED, "task": h.name, "agent_log": "/a/1.log", "owes": true});
    log::append(&h.common, "2026-12-14T08:01:30Z", "move", &first).unwrap();
    refused(
        h.t.path(),
        &h.tree,
        "billing_error",
        "Credit balance is too low",
    );
    let _ = swept(&h);
    let sent = moves_named(&h.common, DISPATCHED);
    let on = sent.last().unwrap();
    assert_eq!(sent.len(), 3);
    assert_eq!(on["on"], "julie's API key");
    assert!(on["passed"]
        .as_str()
        .unwrap()
        .starts_with("eli's key was refused"));
    assert_eq!(on["began"], "2026-12-14T08:02:00Z");
    assert_eq!(on["run"], RUN);
    assert_eq!(launches(&h.common)[1]["account"], "julie");
    let ends = moves_named(&h.common, ENDED);
    assert_eq!(ends.last().unwrap()["switched"], "julie");
    assert!(woke(&h.common).is_empty());
    // its report stays in place, and it is no try of its task
    assert!(h.report.is_file());
    let lines = log::read(&h.common).to_vec();
    assert_eq!(restart::attempts(&lines, on).len(), 2);
    assert_eq!(resume::attempted(&lines, on), 2);
    assert_eq!(
        Some(started_at(on)),
        karo_os::iso::parse("2026-12-14T08:02:00Z")
    );
}

// Catches one resumed with no memory for it, or beside another command that has its task, or its end read and lost meanwhile.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn a_builder_whose_key_ran_out_waits_for_room_and_for_its_briefing_lock() {
    use karo_gate_task_base::run_held::{briefing_within, BRIEFED};
    let h = held("s3647-waits", "NOT met: a draft");
    h.t.real_locks();
    keys(h.t.path());
    let out = launched(&h.common, h.t.path(), (&h.tree, "run-477-T16"));
    refused(h.t.path(), &h.tree, "billing_error", "");
    let d = json!({"task": h.name, FIELD: h.tree.to_string_lossy(), "agent_log": out, "utc": RUN});
    let full = h.t.path().join("cgroup");
    std::fs::create_dir_all(&full).unwrap();
    for (file, text) in [
        ("memory.max", "1048576"),
        ("memory.current", "1048576"),
        ("memory.stat", ""),
    ] {
        std::fs::write(full.join(file), text).unwrap();
    }
    let home = env(h.t.path());
    let asked = |cgroup: Option<&std::path::Path>| {
        let env = |k: &str| match k {
            CGROUP => cgroup.map(|c| c.to_string_lossy().into_owned()),
            BRIEFING_KNOB => Some("0".to_owned()),
            _ => home(k),
        };
        let at = restart::At {
            common: &h.common,
            env: &env,
            now: RUN,
        };
        switched::resumed(at, &d).map(|made| made.len())
    };
    assert_eq!(asked(Some(&full)), Some(0));
    let hand = briefing_within(&h.common, h.name, (4343, BRIEFED), 0.0);
    assert_eq!(asked(None), Some(0));
    drop(hand);
    // its command not on record, its end is read as any other's
    std::fs::remove_file(crate::dispatch::alone::cmd_of(std::path::Path::new(&out))).unwrap();
    assert_eq!(asked(None), None);
    assert_eq!(launches(&h.common).len(), 1);
}

// One whose tree is no longer its task's handed in before its key ran out: its end is read as any other's, its key marked all the same.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn a_builder_that_let_its_tree_go_is_not_resumed() {
    let h = held("s3647-gone", "handed in: 477 T16");
    keys(h.t.path());
    let out = launched(&h.common, h.t.path(), (&h.tree, "run-477-T16"));
    dispatch_with(&h, &out, "2026-12-14T08:02:00Z", &json!({}));
    refused(h.t.path(), &h.tree, "billing_error", "");
    pool(&h.common, &h.tree, &[]);
    let _ = swept(&h);
    let _ = told(&h.common);
    assert_eq!(launches(&h.common).len(), 1);
    assert!(moves_named(&h.common, ENDED)
        .iter()
        .all(|e| e["switched"].is_null()));
    let now = karo_gate_core::record::repo::utc_now();
    let marked = crate::dispatch::account::marks::standing(&h.common, "eli", &now, &|_| false);
    assert!(marked.is_some());
}

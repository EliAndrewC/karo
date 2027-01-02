// A run-list builder whose API key ran out of credit, resumed on the next account.

use serde_json::json;

use super::super::moves_named;
use super::{dispatch_with, held, pool, swept, told, woke, RUN};
use crate::dispatch::account::refused::described::{env, keys, launched, launches, refused};
use crate::dispatch::builder::{descendants, FIELD};
use crate::dispatch::run::launch::BRIEFING_KNOB;
use crate::dispatch::run::{restart, resume, started_at, switched, CGROUP, DISPATCHED, ENDED};
use crate::dispatch::{finished, stand, stderr_of};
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

// Catches a repair's builder resumed beside another path that dispatches the repair.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
// SLOW: a whole sweep of the builders that ended
#[test]
fn a_repair_s_builder_whose_key_ran_out_is_resumed_under_its_own_name() {
    let h = super::held_as(
        "t538-key-repair",
        "NOT met: a draft",
        "477 T16 (repair r9)",
        "",
    );
    keys(h.t.path());
    let out = launched(&h.common, h.t.path(), (&h.tree, "run-477-T16"));
    dispatch_with(&h, &out, "2026-12-14T08:02:00Z", &json!({}));
    let first = json!({"move": ENDED, "task": h.name, "agent_log": "/a/1.log", "owes": true});
    log::append(&h.common, "2026-12-14T08:01:30Z", "move", &first).unwrap();
    let why = "Credit balance is too low";
    refused(h.t.path(), &h.tree, "billing_error", why);
    let _ = swept(&h);
    let sent = moves_named(&h.common, DISPATCHED);
    let on = sent.last().unwrap();
    assert_eq!(
        (&on["on"], &on["task"]),
        (&json!("julie's API key"), &json!(h.name))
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

// A live builder of `h`'s task on eli's key, `under` the processes under it, its last turn refused now: its process id and its output.
fn live_and_refused(h: &super::Held, under: &[&[&str]]) -> (u32, String) {
    keys(h.t.path());
    let out = launched(&h.common, h.t.path(), (&h.tree, MARK));
    let claude: &[&str] = &["claude", "-p"];
    let all = [&[claude], under].concat();
    let pid = stand::standing(&all, MARK, &h.tree);
    dispatch_with(h, &out, "2026-12-14T08:02:00Z", &json!({"pid": pid}));
    let text = "Credit balance is too low";
    refused(h.t.path(), &h.tree, "billing_error", text);
    (pid, out)
}

// What the sweep ends of `h`'s live builders `after` seconds from now.
fn ended_after(h: &super::Held, after: u64) -> Vec<serde_json::Value> {
    let since = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    let at = restart::At {
        common: &h.common,
        env: &env(h.t.path()),
        now: &karo_os::iso::utc(since + after),
    };
    finished::refused::end(at, &h.t.proc())
}

const MARK: &str = "run-477-T16";
const RUNS: &[&str] = &[
    "/bin/bash",
    "-c",
    "source /h/.claude/shell-snapshots/snapshot-bash-x.sh && eval 'make test-times'",
];

// Catches a refused builder left idle while a background run of its own goes on (536 T11, 2027-01-02, ten minutes), the run ended with
// it, or the builder resumed not told of the run, which it would start again.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
// SLOW: the run list's whole sweep is asked, since the ended builder is resumed only by the steps together.
#[test]
fn a_live_builder_whose_key_ran_out_is_ended_and_resumed_and_its_run_goes_on() {
    let h = held("s3756-live", "NOT met: a draft");
    let (pid, out) = live_and_refused(&h, &[RUNS, &["sh", "-c", "a hook's waiter"]]);
    let proc = h.t.proc();
    let mut under = descendants(&proc, pid);
    under.sort_unstable();
    // one that ends by itself is given the time to
    assert!(ended_after(&h, 0).is_empty());
    let made = ended_after(&h, 30);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(
        (&made[0]["why"], &made[0]["signal"], &made[0]["below"]),
        (
            &json!(finished::refused::REFUSED),
            &json!("KILL"),
            &json!(1)
        )
    );
    assert_eq!(made[0]["agent_log"], out.as_str());
    let lives: Vec<bool> = under.iter().map(|p| stand::lives(*p, MARK)).collect();
    assert!(!stand::lives(pid, MARK));
    assert_eq!(lives, [true, false]);
    assert!(ended_after(&h, 30).is_empty());
    let _ = swept(&h);
    let sent = moves_named(&h.common, DISPATCHED);
    let on = sent.last().unwrap();
    assert_eq!(on["on"], "julie's API key");
    let told = std::fs::read_to_string(on["agent_log"].as_str().unwrap()).unwrap();
    let run = format!("- pid {}: 'make test-times'\n", under[0]);
    assert!(
        told.contains("STILL RUNNING") && told.contains(&run),
        "{told}"
    );
    assert!(woke(&h.common).is_empty());
}

// Catches a hand-in cut short by the end of its refused builder, and a sweep at no time that reads.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn a_live_builder_whose_key_ran_out_is_left_while_it_hands_in() {
    let h = held("s3756-hands-in", "NOT met: a draft");
    let (pid, _) = live_and_refused(&h, &[&["make", "builder-done", "T=T16"]]);
    assert!(ended_after(&h, 30).is_empty());
    assert!(stand::lives(pid, MARK));
    let at = restart::At {
        common: &h.common,
        env: &env(h.t.path()),
        now: "no time",
    };
    assert!(finished::refused::end(at, &h.t.proc()).is_empty());
}

// Catches a resume that `claude` refused to begin counted as one of the task's two, or sent to a reviewer as a third stop.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
// SLOW: the run list's whole sweep is asked, since the task is briefed again only at its end.
#[test]
fn a_resume_whose_session_was_not_taken_up_spends_no_try() {
    let h = held("s3756-not-taken-up", "NOT met: a draft");
    let ended = |out: &str| {
        let end = json!({"move": ENDED, "task": h.name, "agent_log": out, "owes": true});
        log::append(&h.common, "2026-12-14T08:03:00Z", "move", &end).unwrap();
    };
    ended("/a/1.log");
    for out in ["/a/2.log", "/a/3.log"] {
        dispatch_with(&h, out, "2026-12-14T08:02:00Z", &json!({}));
        ended(out);
    }
    let out = h.t.path().join("4.log").to_string_lossy().into_owned();
    let began = json!({"began": "2026-12-14T08:02:30Z"});
    dispatch_with(&h, &out, "2026-12-14T08:04:00Z", &began);
    let said = "Failed to resume session: This session was started with an API key\n";
    std::fs::write(stderr_of(std::path::Path::new(&out)), said).unwrap();
    let _ = swept(&h);
    let sent = moves_named(&h.common, DISPATCHED);
    assert_eq!(sent.len(), 5, "{sent:?}");
    let lines = log::read(&h.common).to_vec();
    assert_eq!(resume::attempted(&lines, &sent[4]), 4);
    assert!(woke(&h.common).is_empty());
}

// A builder's own trials, left out of the builds without an edit and of the red runs.

use serde_json::{json, Value};

use super::super::trials::{MINUTES, PLANTED_MINUTES, PLANTED_RUNS, RUNS};
use super::{figures, line, unit, World, IDLE, REDS, T0};

// One run of S1 in `b2` at the minute `at`: the crate `name`, of `dir`, built from `text` for the reason `why`, and its tests `only` ended with `code`.
fn ran(
    w: &World,
    at: u32,
    (dir, name, text): (&str, &str, &str),
    why: &str,
    (only, code): (&str, i64),
) {
    let who = ("S1", "b2");
    let more = |v: Value| {
        let mut all = json!({"run": at, "make": "rust-test", "crates": [dir]});
        all.as_object_mut()
            .unwrap()
            .extend(v.as_object().unwrap().clone());
        all
    };
    let units = json!([unit(name, text, "opt 0", 5.0, why)]);
    w.line(who, "build", at, &more(json!({"units": units})));
    w.line(
        who,
        "test",
        at + 1,
        &more(json!({"only": only, "code": code})),
    );
}

// S1, which changed `low` and its `kept.rs`, finished.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.file("rust/gate/low/src/deep/kept.rs", "// two\n");
    w.commit("S1: low does more");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    w
}

const LOW: &str = "rust/gate/low";
const GUARD: &str = "rust/guard";

// Catches 536 T01's 132 runs of a test file it wrote anew each time told as builds without an edit and as red runs, one of them built for another
// reason counted, their minutes dropped, and S3439's probe of a module in its own crate missed.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_trial_is_told_under_a_name_of_its_own() {
    let w = world("pace-trials");
    let low = "file /x/.worktrees/b2/rust/gate/low/src/lib.rs";
    ran(&w, 1, (LOW, "karo_low", "1"), low, ("deep", 101));
    let fast = "file /x/.worktrees/b2/rust/guard/tests/fast_new.rs";
    ran(
        &w,
        4,
        (GUARD, "karo_guard", "a"),
        "none",
        ("fast_ slow_", 0),
    );
    ran(&w, 7, (GUARD, "karo_guard", "b"), fast, ("fast_ slow_", 1));
    ran(&w, 10, (GUARD, "karo_guard", "c"), fast, ("fast_ slow_", 1));
    let probe = "file /x/.worktrees/b2/rust/gate/low/src/deep/probe.rs";
    ran(
        &w,
        13,
        (LOW, "karo_low", "2"),
        probe,
        ("deep::probe probe::one", 1),
    );
    // the edit that the trial was built from is the next run's
    ran(&w, 16, (LOW, "karo_low", "2"), low, ("deep", 0));
    let look = w.look(T0);
    let of = |k: &str| figures(&look)[k].as_f64().unwrap();
    assert_eq!((of(IDLE), of(REDS)), (0.0, 1.0));
    assert_eq!((of(RUNS), of(MINUTES)), (4.0, 8.0));
    assert!(line(&look).contains("trial-runs 4.0  trial-min 8.0"));
    assert!(w.page(T0).contains("- standalone S1: 4 runs, 8.0 min\n"));
}

// Catches a needless build of another crate let through as a trial, and with it a red run of the task's own new file, of more tests than the
// thrown file's, one of no named test, and one for a settings file that cargo names by steps up from `tests/`.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_needless_build_and_a_red_test_still_count() {
    let w = world("pace-no-trials");
    w.file("rust/guard/tests/old.rs", "// it stands\n");
    w.commit("a test of the guard's");
    let old = "file /x/.worktrees/b2/rust/guard/tests/old.rs";
    ran(&w, 1, (GUARD, "karo_guard", "a"), old, ("old", 1));
    ran(
        &w,
        4,
        (GUARD, "karo_guard", "a"),
        "dep karo_text",
        ("old", 1),
    );
    let kept = "file /x/.worktrees/b2/rust/gate/low/src/deep/kept.rs";
    ran(&w, 7, (LOW, "karo_low", "1"), kept, ("deep::kept", 1));
    let probe = "file /x/.worktrees/b2/rust/gate/low/src/deep/probe.rs";
    ran(
        &w,
        10,
        (LOW, "karo_low", "2"),
        probe,
        ("deep::probe deep::kept", 1),
    );
    ran(&w, 13, (LOW, "karo_low", "3"), probe, ("deep", 1));
    ran(&w, 16, (LOW, "karo_low", "4"), probe, ("", 1));
    let names = "file /x/.worktrees/b2/rust/guard/tests/../../../.settings/names.toml";
    ran(&w, 19, (GUARD, "karo_guard", "b"), names, ("other", 1));
    let look = w.look(T0);
    let of = |k: &str| figures(&look)[k].as_f64().unwrap();
    assert_eq!((of(IDLE), of(REDS)), (1.0, 7.0));
    assert_eq!((of(RUNS), of(MINUTES)), (0.0, 0.0));
    assert!(!w.page(T0).contains("## Trials"));
}

// Catches 535 T13's and T11's planted faults told as red runs and as builds without an edit, their minutes dropped, and one that asked
// for a thrown file told twice.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_planted_fault_is_told_under_a_name_of_its_own() {
    let w = world("pace-planted");
    let low = "file /x/.worktrees/b2/rust/gate/low/src/lib.rs";
    ran(&w, 1, (LOW, "karo_low", "1"), low, ("deep", 0));
    let probe = "file /x/.worktrees/b2/rust/gate/low/src/deep/probe.rs";
    for (at, why) in [(4, low), (7, probe)] {
        let units = json!([unit("karo_low", "1", "opt 0", 5.0, why)]);
        let of = |more: Value| {
            let mut all = json!({"run": at, "make": "rust-test", "crates": [LOW]});
            all.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            all
        };
        w.line(("S1", "b2"), "build", at, &of(json!({"units": units})));
        let test = json!({"only": "deep::probe", "code": 101, "planted": "f swapped"});
        w.line(("S1", "b2"), "test", at + 1, &of(test));
    }
    let look = w.look(T0);
    let of = |k: &str| figures(&look)[k].as_f64().unwrap();
    assert_eq!((of(IDLE), of(REDS), of(RUNS)), (0.0, 0.0, 0.0));
    assert_eq!((of(PLANTED_RUNS), of(PLANTED_MINUTES)), (2.0, 4.0));
    assert!(line(&look).contains("planted-runs 2.0  planted-min 4.0"));
    let page = w.page(T0);
    assert!(
        page.contains("## Planted faults") && page.contains("- standalone S1: 2 runs, 4.0 min\n")
    );
    assert!(!page.contains("## Trials"));
}

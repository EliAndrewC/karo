// The hold a report's STATE makes: its reason, its time and its task, and none where the task was built, now or already.

use serde_json::json;

use super::*;

fn state(s: &str) -> String {
    format!("STATE: {s}\nFOR THE SESSION: nothing owed\n")
}

// A STATE as a builder wrote it, with the time it gave only to the session put where the runner reads it.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_too_early_stop_names_its_reason_and_its_time() {
    let text = state("499 T63 (recount); stopped before building, second dispatch: too early - 8 of 40 code tasks, not before 2026-12-22 01:00Z; tree released");
    assert_eq!(
        of("499 T63", Some(&text)),
        Some(
            json!({"move": EARLY, "task": "499 T63", "why": "second dispatch: too early - 8 of 40 code tasks, not before 2026-12-22 01:00Z", "until": "2026-12-22T01:00:00Z"})
        )
    );
    let text = state("499 T65; stopped before building: its day has not passed, not before 2026-12-22T01:08Z, until 499 T56 lands.");
    let mv = of("499 T65", Some(&text)).unwrap();
    assert_eq!(
        (mv["until"].as_str(), mv["after"].as_str()),
        (Some("2026-12-22T01:08:00Z"), Some("499 T56"))
    );
}

// Naming neither, the move holds the reason alone; a time it cannot read is no time.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_stop_naming_neither_holds_its_reason_alone() {
    let mv = of(
        "499 T62",
        Some(&state("499 T62; Stopped before building; tree b2")),
    )
    .unwrap();
    assert_eq!(mv, json!({"move": EARLY, "task": "499 T62", "why": ""}));
    let mv = of("499 T62", Some(&state("499 T62; stopped before building: waits, not before tomorrow until rx lands, not before 2026-12-22 01:00"))).unwrap();
    assert!(mv.get("until").is_none() && mv.get("after").is_none());
}

// A wait on a lane repair names the repair.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_stop_waiting_on_a_repair_names_the_repair() {
    let text = state("499 T62; stopped before building: it waits on repair r673, until r673 lands");
    let mv = of("499 T62", Some(&text)).unwrap();
    assert_eq!(mv["after"], json!("r673"));
}

// No hold for a built task, one built already, a report with no STATE, or no report at all.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_built_or_already_built_task_is_not_held() {
    assert!(of("1 T1", Some(&state("1 T1; STOP POINT met; handed in: x"))).is_none());
    assert!(of(
        "1 T1",
        Some(&state("1 T1; stopped before building: already built (abc)"))
    )
    .is_none());
    assert!(of("1 T1", Some("FOR THE SESSION: nothing owed\n")).is_none());
    assert!(of("1 T1", None).is_none());
}

// The hold logged as a move of the lane's log; nothing logged where there is none.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn the_hold_is_logged_on_the_lane_s_log() {
    let (_t, common) = crate::dispatch::stand::repo("t73-held");
    let d = json!({"task": "1 T1"});
    assert!(!held(&common, &d, None));
    let text = state("1 T1; stopped before building: too early, until 1 T2 lands");
    assert!(held(&common, &d, Some(&text)));
    let lines = log::read(&common);
    let last = lines.last().unwrap();
    assert_eq!(
        (&last["move"], &last["task"], &last["after"]),
        (&json!(EARLY), &json!("1 T1"), &json!("1 T2"))
    );
}

// A task built and waiting on others is held till each has landed. Would catch S1518's second report (2026-12-25), its wait put in the
// form read, starting a third builder a minute on.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_built_task_that_waits_on_others_names_them_all() {
    let name = "standalone S1518";
    let text = state("standalone S1518 - the code is removed; STOP POINT NOT met: the 228 files still stand, until S128, 502 T26, T27, F499.T3 and r673 land; tree b9");
    assert_eq!(
        of(name, Some(&text)),
        Some(
            json!({"move": EARLY, "task": name, "built": true, "why": "the 228 files still stand, until S128, 502 T26, T27, F499.T3 and r673 land", "after": "standalone S128, 502 T26, 502 T27, 499 T3, r673"})
        )
    );
    let timed = state("S1; NOT met: the figure's day, not before 2026-12-22T01:00Z");
    let mv = of(name, Some(&timed)).unwrap();
    assert_eq!(
        (&mv["until"], &mv["built"]),
        (&json!("2026-12-22T01:00:00Z"), &json!(true))
    );
}

// A `T<n>` with no feature before it is the stopped task's own feature's, or that of the task named before it; of a standalone task it
// names none. Would catch 532 T44's stop of 2026-12-29, briefed again 11 minutes on with 532 T70 not on `develop`.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_bare_task_number_is_of_the_stopped_task_s_own_feature() {
    let after = |name: &str, wait: &str| {
        let text = state(&format!("{name}; NOT met: its trial, until {wait}"));
        of(name, Some(&text)).map(|mv| mv["after"].clone())
    };
    for (wait, read) in [
        ("T70 lands", "532 T70"),
        ("T22, T25 and T27 land", "532 T22, 532 T25, 532 T27"),
        ("S128 and T70 land", "standalone S128, 532 T70"),
        ("T70, 499 T3 and T4 land", "532 T70, 499 T3, 499 T4"),
        ("F499.T3 and T4 land", "499 T3, 499 T4"),
    ] {
        assert_eq!(after("532 T44", wait), Some(json!(read)), "{wait}");
    }
    assert_eq!(after("standalone S9", "T70 lands"), None);
}

// Would catch S2839's report of 2026-12-29, its `not handed in:` read as a hand-in: no hold was set, and its tree stood empty.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_builder_that_says_it_did_not_hand_in_is_held_till_the_landing_it_names() {
    let text = state("S2839, the runner is built and checked but not handed in: S2834 (`TOOLS_AT`), which it stands on, was reverted as red (4c1f4987c2); `NOT met: the hand-in`; its tree held; nothing staged or committed on a branch, until S2834 lands");
    let mv = of("standalone S2839", Some(&text)).unwrap();
    assert_eq!(
        (&mv["after"], &mv[BUILT]),
        (&json!("standalone S2834"), &json!(true))
    );
}

// The words a builder briefed again is told to report a wait in are words the runner reads.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn the_words_a_resume_line_gives_are_read_as_a_wait() {
    let said = crate::dispatch::run::resume::WAIT_WORDS;
    let told: Vec<&str> = said.split('`').skip(1).step_by(2).collect();
    let mv = of("1 T1", Some(&state(told[0]))).unwrap();
    assert_eq!(mv["after"], json!("standalone S128, 502 T26"));
    let timed = told[1].replace("<YYYY-MM-DDTHH:MMZ>", "2026-12-22T01:00Z");
    let mv = of("1 T1", Some(&state(&timed))).unwrap();
    assert_eq!(mv["until"], json!("2026-12-22T01:00:00Z"));
}

// An open end that names no wait, or one not read whole, is briefed again as any stop is; so is a lane repair, and a hand-in made or
// refused is no wait.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn an_open_end_with_no_wait_read_is_not_held() {
    for s in [
        "1 T1; NOT met: its context cap",
        "1 T1; NOT met: because S128 and S164 are still at work",
        "1 T1, a hold kept until 1 T2 lands; NOT met: red",
        "1 T1; NOT met: red, until 1 T2 is held by a builder or lands",
        "1 T1; NOT met: red, until Fx.y lands",
        "1 T1; NOT met: red, until lands",
        "1 T1; NOT met: red, until 1 T2",
        "1 T1; NOT met: held, until 1 T2 lands; refused: tick",
        "1 T1; NOT met: one test, until 1 T2 lands; handed in: x",
        "1 T1; a task stopped before building is offered again; STOP POINT met; handed in: x",
    ] {
        assert_eq!(of("1 T1", Some(&state(s))), None, "{s}");
    }
    let waits = state("1 T1; NOT met: red, until 1 T2 lands");
    assert!(of("1 T1", Some(&waits)).is_some());
    assert!(of("1 T1 (repair r9)", Some(&waits)).is_none());
}

// A builder the context cap stopped is not held, whatever time it wrote. Would catch 532 T23 and 535 T04, each held four hours as
// stopped too early.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_stop_at_the_context_cap_is_not_held() {
    for s in [
        "stopped before building was finished, at the context cap (301k tokens)",
        "stopped before building was finished, NOT met: the builder reached its context cap",
        "S2868: NOT met: 5 judged; stopped at the context cap, nothing handed in, not before 2026-12-30T03:30Z",
    ] {
        assert_eq!(of("532 T23", Some(&state(s))), None, "{s}");
    }
    let waits = state("stopped before building was finished, at the context cap, until S128 lands");
    assert_eq!(
        of("532 T23", Some(&waits)).unwrap()["after"],
        "standalone S128"
    );
}

// One cut short is owed another builder: at the cap, or with a handoff and work outside `specs/` and nothing awaited. One that
// wrote its spec line alone, or names a landing, a time or the GM's word, is not.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_builder_cut_short_is_told_from_one_that_stopped_too_early() {
    let (_t, common) = crate::dispatch::stand::repo("s2744-cut");
    let tree = common.parent().unwrap();
    let env = |_: &str| None;
    let at = restart::At {
        common: &common,
        env: &env,
        now: "2027-01-01T00:00:00Z",
    };
    let d = json!({"task": "532 T23", FIELD: tree, "utc": "2020-01-01T00:00:00Z"});
    let cut = |s: &str| cut_short(at, &d, Some(&state(s)));
    let capped = "stopped before building was finished, at the context cap";
    assert!(cut(capped) && !cut("NOT met: at the context cap"));
    assert!(!cut(&format!("{capped}, until S128 lands")));
    assert!(!cut(&format!("{capped}; it needs the GM's word")));
    assert!(!cut_short(at, &d, None));
    let plain = "stopped before building was finished";
    std::fs::create_dir_all(common.join("karo-handoffs")).unwrap();
    std::fs::write(common.join("karo-handoffs/532-T23-notes.md"), "notes").unwrap();
    std::fs::create_dir_all(tree.join("specs")).unwrap();
    std::fs::write(tree.join("specs/T23.md"), "rule-confirmed").unwrap();
    assert!(!cut(plain));
    std::fs::write(tree.join("early.rs"), "work").unwrap();
    assert!(cut(plain));
    assert!(!cut(&format!("{plain}, not before 2027-01-02T00:00Z")));
}

// A report that asks the session for a suite's estimate holds its task, the suites, the tree and when it asked kept. Would catch S3793's
// reports of 2027-01-02, each followed by another builder a minute on.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_report_that_asks_for_an_estimate_holds_its_task_till_it_is_made() {
    let report = |state: &str, asks: &str| format!("STATE: {state}\nFOR THE SESSION:\n- {asks}\n");
    let asks = "in /p/b8 run `make expected-suites SUITE=\"tool-counts placed-cargo\"` (placed-cargo gained cases), then hand in";
    let state = "S3793; `NOT met: tool-counts has no lines`; /p/b8; nothing staged or committed";
    let of = |state: &str, asks: &str| {
        let mv = of("standalone S3793", Some(&report(state, asks)));
        mv.map(|m| m[ESTIMATE].as_str().unwrap_or("none").to_owned())
    };
    let suites = Some("tool-counts placed-cargo".to_owned());
    assert_eq!(of(state, asks), suites);
    let one = Some("tool-counts".to_owned());
    let bare = "make expected-suites SUITE=tool-counts";
    for ask in [
        bare.to_owned(),
        format!("{bare}."),
        format!("`{bare}`, {bare}"),
    ] {
        assert_eq!(of(state, &ask), one, "{ask}");
        assert_eq!(of(&format!("NOT met: {ask}"), "nothing owed"), one, "{ask}");
    }
    let begun = "stopped before building was finished";
    assert_eq!(of(begun, bare), one);
    // no ask of it, one only told, one of no suite, one of a builder done or refused, or at its cap
    for (state, ask) in [
        (state, "which bar is meant"),
        (
            state,
            "NOTE: make expected-suites SUITE=tool-counts was run",
        ),
        (state, "run make expected-suites SUITE=<suite>"),
        ("STOP POINT met; handed in: x", bare),
        ("NOT met; refused: tick", bare),
        ("NOT met: at the context cap", bare),
    ] {
        assert_eq!(of(state, ask), None, "{state}: {ask}");
    }
    let (_t, common) = crate::dispatch::stand::repo("s3801-held");
    let file = common.join("report.md");
    std::fs::write(&file, "x").unwrap();
    let d = json!({"task": "standalone S3793", FIELD: "/p/b8", "report": file});
    assert!(held(&common, &d, Some(&report(state, asks))));
    let lines = log::read(&common);
    let last = lines.last().unwrap();
    assert_eq!(last[TREE], "/p/b8");
    assert!(last[SINCE].as_f64().unwrap() > 0.0);
}

// Would catch one with a handoff and work in its tree taken as cut short, and briefed again before the estimate.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_builder_that_asks_for_an_estimate_is_not_cut_short() {
    let (_t, common) = crate::dispatch::stand::repo("s3801-cut");
    let tree = common.parent().unwrap();
    let env = |_: &str| None;
    let now = "2027-01-01T00:00:00Z";
    let (common, env) = (common.as_path(), &env);
    let at = restart::At { common, env, now };
    let d = json!({"task": "532 T23", FIELD: tree, "utc": "2020-01-01T00:00:00Z"});
    std::fs::create_dir_all(common.join("karo-handoffs")).unwrap();
    std::fs::write(common.join("karo-handoffs/532-T23-notes.md"), "notes").unwrap();
    std::fs::write(tree.join("suite.sh"), "work").unwrap();
    let cut = |asks: &str| {
        let text =
            format!("STATE: stopped before building was finished\nFOR THE SESSION: {asks}\n");
        cut_short(at, &d, Some(&text))
    };
    assert!(cut("nothing owed") && !cut("make expected-suites SUITE=tool-counts"));
}

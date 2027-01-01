// No refused set runs again on the same content, and a batch past its bar stops with the round arbiter asked once. What is made of
// the content's reading is tested here on values; its reading from a repository is in `tests/e2e.rs`.

use std::cell::Cell;

use super::super::bare::{bare, running};
use super::*;

mod e2e;

// A `run` line of `lane-1`'s attempt `n` over `set`, red on `content` where given, at `utc`.
fn run(n: u64, set: &[&str], content: Option<&str>, utc: &str) -> Value {
    let mut x = json!({"utc": utc, "event": "run", "batch": "lane-1", "n": n, "set": set, "code": 2, "minutes": 2.0,
        "attempt": format!("/a/lane-1-{n}.log")});
    if let Some(c) = content {
        x[CONTENT] = json!(c);
    }
    x
}

const AT: &str = "2026-12-20T20:00:00Z";
const FULL: [&str; 3] = ["aaaaaaaaaa", "bbbbbbbbbb", "cccccccccc"];
const HALF: [&str; 1] = ["aaaaaaaaaa"];

fn names(set: &[&str]) -> Vec<String> {
    set.iter().map(|s| (*s).to_owned()).collect()
}

// The lines of a batch whose full set was red, its first half refused and the runner stopped.
fn lane_628() -> Vec<Value> {
    vec![
        json!({"event": "batch", "batch": "lane-1", "changes": FULL}),
        run(1, &FULL, Some("t1"), AT),
        run(2, &HALF, Some("t2"), AT),
        json!({"event": "owed", "batch": "lane-1", "stopped": true, "line": "refused", REFUSED: 2}),
    ]
}

fn now() -> f64 {
    karo_os::iso::parse(AT).unwrap()
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn a_set_red_on_the_same_content_before_a_refusal_is_not_run_again() {
    let lines = lane_628();
    let full = before(&lines, "lane-1", (&names(&FULL), "t1"), now(), None);
    assert_eq!(
        full,
        Before::Repeat {
            red: 1,
            refused: 2,
            by_hand: false
        }
    );
    // a full sha names the same commit as its short form
    let long = vec!["a".repeat(40)];
    let half = before(&lines, "lane-1", (&long, "t2"), now(), None);
    assert_eq!(
        half,
        Before::Repeat {
            red: 2,
            refused: 2,
            by_hand: false
        }
    );
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn a_set_moved_content_unknown_content_or_another_batch_runs() {
    let lines = lane_628();
    for (id, set, content) in [
        ("lane-1", names(&FULL), "moved"),
        ("lane-1", names(&FULL[..2]), "t1"),
        ("lane-1", names(&FULL), ""),
        ("lane-2", names(&FULL), "t1"),
    ] {
        let got = before(&lines, id, (&set, content), now(), None);
        assert_eq!(got, Before::Run, "{set:?} {content}");
    }
    // no refusal yet, or the red run after the refusal: within one runner's life a set may run again, for a flake or a ledger row
    let unrefused = &lines[..3];
    assert_eq!(
        before(unrefused, "lane-1", (&names(&FULL), "t1"), now(), None),
        Before::Run
    );
    let mut after = lines.clone();
    after[3][REFUSED] = json!(0);
    assert_eq!(
        before(&after, "lane-1", (&names(&FULL), "t1"), now(), None),
        Before::Run
    );
}

// The bar counts from the batch's start, whatever it pushes, ejects, holds out or fixes up, and again only from the first `eject`
// after a stop at the bar, which is the round arbiter's ruling acted on.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped.
#[test]
fn only_an_ejection_after_a_bar_s_stop_starts_the_count_again() {
    for event in ["push", "eject", "held-out", "fixed", crate::lines::EVENT] {
        let mut lines = lane_628();
        lines.push(json!({"event": event, "batch": "lane-1", "change": "a"}));
        for n in 3..=6 {
            lines.push(run(n, &FULL, Some("t"), AT));
        }
        let past = before(&lines, "lane-1", (&names(&FULL), "t"), now(), None);
        let six = matches!(past, Before::Bar { runs: 6, .. });
        assert!(six, "{event} {past:?}");
    }
    let mut lines = lane_628();
    for n in 3..=6 {
        lines.push(run(n, &FULL, Some("t"), AT));
    }
    lines.push(json!({"event": "owed", "batch": "lane-1", BAR: {"asked": "m"}}));
    lines.push(json!({"event": "eject", "batch": "lane-1", "change": "a"}));
    assert_eq!(
        before(&lines, "lane-1", (&names(&FULL), "t"), now(), None),
        Before::Run
    );
    for n in 7..=12 {
        lines.push(run(n, &FULL, Some("t"), AT));
    }
    let again = before(&lines, "lane-1", (&names(&FULL), "t"), now(), None);
    let fresh = matches!(&again, Before::Bar { runs: 6, asked: None, attempts, .. } if attempts[0] == "/a/lane-1-7.log");
    assert!(fresh, "{again:?}");
}

// A stop after green gates is answered by a runner started by hand, never by the supervisor's restart.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn a_refusal_the_session_answers_stands_until_a_runner_started_by_hand() {
    let start = json!({"event": "start", "pid": 2});
    let stop = json!({"event": "stop", "pid": 1, "why": "error: x"});
    let restart = json!({"event": "restart", "supervisor": "lane", "n": 1});
    let mut lines = lane_628();
    lines[3][ANSWER] = json!("make lane-start");
    lines.push(stop.clone());
    lines.push(restart);
    lines.push(start.clone());
    // the correctness tier's own start, and a batch's line, are no runner's start by hand
    lines.push(json!({"event": "start", "tier": "check"}));
    lines.push(json!({"event": "start", "batch": "lane-9"}));
    let restarted = before(&lines, "lane-1", (&names(&FULL), "t1"), now(), None);
    assert_eq!(
        restarted,
        Before::Repeat {
            red: 1,
            refused: 2,
            by_hand: true
        }
    );
    assert!(!answered(&lines, 3));
    lines.push(stop);
    lines.push(start);
    assert!(answered(&lines, 3));
    assert_eq!(
        before(&lines, "lane-1", (&names(&FULL), "t1"), now(), None),
        Before::Run
    );
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped.
#[test]
fn a_batch_past_its_runs_or_its_minutes_meets_its_bar() {
    let mut lines = vec![json!({"event": "batch", "batch": "lane-1"})];
    for n in 1..=5 {
        lines.push(run(n, &FULL, Some("t"), AT));
    }
    assert_eq!(
        before(&lines, "lane-1", (&names(&FULL), ""), now(), None),
        Before::Run
    );
    // the first run began two minutes before its line: 88 minutes after it is 90 from its start
    let later = now() + 88.0 * 60.0;
    let timed = before(&lines, "lane-1", (&names(&FULL), ""), later, None);
    let files: Vec<String> = (1..=5).map(|n| format!("/a/lane-1-{n}.log")).collect();
    let want = Before::Bar {
        runs: 5,
        minutes: 90.0,
        attempts: files.clone(),
        asked: None,
    };
    assert_eq!(timed, want);
    assert_eq!(
        before(&lines, "lane-1", (&names(&FULL), ""), later - 60.0, None),
        Before::Run
    );
    lines.push(run(6, &FULL, Some("t"), AT));
    lines.push(
        json!({"event": "owed", "batch": "lane-1", BAR: {"asked": "dispatch round-arbiter on m"}}),
    );
    let past = before(&lines, "lane-1", (&names(&FULL), ""), now(), None);
    let asked = matches!(&past, Before::Bar { runs: 6, asked: Some(a), .. } if a == "dispatch round-arbiter on m");
    assert!(asked, "{past:?}");
}

// A run that judged nothing (refused by the lock or the disk floor, or a prefix gated alone) is not counted, nor an earlier batch
// of the same id.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped.
#[test]
fn only_this_batch_s_red_runs_count_toward_its_bar() {
    let mut lines = vec![json!({"event": "batch", "batch": "lane-1"})];
    for n in 1..=6 {
        lines.push(run(n, &FULL, Some("t"), AT));
    }
    lines.push(json!({"event": "batch", "batch": "lane-1"}));
    for n in 1..=6 {
        lines.push(run(n, &FULL, None, AT));
    }
    let got = before(&lines, "lane-1", (&names(&FULL), "t"), now(), None);
    assert_eq!(got, Before::Run);
}

// The asker of a guard that must ask nothing: an ask fails the test.
fn never(subject: &str, _: &str, _: &str) -> String {
    panic!("asked the arbiter of {subject}")
}

// Catches the stand-in asker answering in place of failing, which would let a guard that asks pass unseen.
#[test]
#[should_panic(expected = "asked the arbiter of lane-1-bar")]
fn the_stand_in_asker_fails_where_it_is_asked() {
    never("lane-1-bar", "", "");
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn a_repeat_stops_the_runner_saying_so_once() {
    let b = bare("lane-repeat-stop");
    for x in lane_628() {
        let event = x["event"].as_str().unwrap().to_owned();
        b.append(&event, &x);
    }
    let one = "a".repeat(40);
    let err = guard(&b.lane(), "lane-1", 3, (&[&one], "t2"), &never).unwrap_err();
    assert!(err.contains("attempt 3 not run"), "{err}");
    let red = "red at attempt 2, and a refusal stopped the runner at attempt 2";
    assert!(err.contains(red), "{err}");
    assert!(err.contains("make lane-eject BATCH=lane-1"), "{err}");
    let owed = b.lines().len();
    let stop = b.lines().pop().unwrap();
    assert_eq!(
        (&stop[crate::lines::STOPPED], &stop[REPEAT]),
        (&json!(true), &json!(2))
    );
    assert_eq!(
        stopped_before(&b.lines(), "lane-1", None),
        Some("a repeat of a refused set")
    );
    // a restart meets the same: stopped again, no second line
    let again = guard(&b.lane(), "lane-1", 3, (&[&one], "t2"), &never).unwrap_err();
    assert_eq!((again, b.lines().len()), (err, owed));
    // another content runs
    assert_eq!(
        guard(&b.lane(), "lane-1", 3, (&[&one], "t3"), &never),
        Ok(())
    );
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped.
#[test]
fn a_batch_past_its_bar_asks_the_arbiter_once_naming_its_attempts() {
    let b = bare("lane-repeat-bar");
    for n in 1..=6 {
        b.append("run", &run(n, &FULL, Some("t"), AT));
    }
    let asks = Cell::new(0);
    let asker = |subject: &str, why: &str, files: &str| {
        asks.set(asks.get() + 1);
        assert_eq!(subject, "lane-1-bar");
        assert!(why.contains("ran 6 attempt(s)"), "{why}");
        let first = "/a/lane-1-1.log /a/lane-1-2.log";
        assert!(files.starts_with(first), "{files}");
        "dispatch round-arbiter on m".to_owned()
    };
    let one = "a".repeat(40);
    let err = guard(&b.lane(), "lane-1", 7, (&[&one], ""), &asker).unwrap_err();
    let past = "stopped before attempt 7, past its bar (6 attempt(s)";
    assert!(err.contains(past), "{err}");
    let owed = "the round arbiter is owed - dispatch round-arbiter on m";
    assert!(err.contains(owed), "{err}");
    let events = b.events();
    assert_eq!(events[6..], ["owed"]);
    let owed = &b.lines()[6];
    assert_eq!(owed[crate::lines::STOPPED], true);
    assert_eq!(owed[BAR]["attempts"].as_array().unwrap().len(), 6);
    assert_eq!(owed[BAR]["asked"], "dispatch round-arbiter on m");
    let again = guard(&b.lane(), "lane-1", 7, (&[&one], ""), &asker).unwrap_err();
    assert_eq!((again, asks.get(), b.lines().len()), (err, 1, 7));
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn a_stop_after_green_gates_names_its_answer_and_its_repeat_the_hand_start() {
    let b = bare("lane-repeat-hand");
    b.append("batch", &json!({"batch": "lane-1"}));
    b.append("run", &run(1, &HALF, Some("t"), AT));
    let err = answer_by_hand::<()>(&b.lane(), "lane-1", 1, "stop".to_owned()).unwrap_err();
    let line = b.lines().pop().unwrap();
    assert_eq!(
        (err.as_str(), &line[REFUSED], &line[ANSWER]),
        ("stop", &json!(1), &json!("make lane-start"))
    );
    let one = "a".repeat(40);
    let err = guard(&b.lane(), "lane-1", 2, (&[&one], "t"), &never).unwrap_err();
    let then = "then make lane-start runs it (a supervisor's restart does not)";
    assert!(err.contains(then), "{err}");
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn a_refusal_writes_its_line() {
    let b = bare("lane-repeat-refused");
    let err = refused::<()>(&b.lane(), "lane-1", 4, "stop".to_owned()).unwrap_err();
    let line = b.lines().pop().unwrap();
    assert_eq!(
        (err.as_str(), &line["event"], &line[REFUSED]),
        ("stop", &json!("owed"), &json!(4))
    );
    assert_eq!(line[crate::lines::STOPPED], true);
}

// A tree that git read is the content, trimmed; a git that failed or did not start gives none.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn content_is_the_tree_read_and_none_where_git_failed() {
    let tree = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    assert_eq!(content_of(Some(0), &format!("{tree}\n")), tree);
    assert_eq!(content_of(Some(128), "fatal: not a git repository\n"), "");
    assert_eq!(content_of(None, ""), "");
}

// A restart by another supervisor is no restart of the lane's runner, so a start after it was made by hand. A line of no runner
// between the lane's restart and its start leaves that start the supervisor's.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn a_start_after_another_supervisor_s_restart_is_by_hand_and_a_batch_line_between_changes_nothing()
{
    let at = json!({"event": "stop", "pid": 1});
    let start = json!({"event": "start", "pid": 2});
    let tier = json!({"event": "restart", "supervisor": "tier", "n": 1});
    assert!(answered(&[at.clone(), tier, start.clone()], 0));
    let lane = json!({"event": "restart", "supervisor": "lane", "n": 1});
    let batch = json!({"event": "batch", "batch": "lane-9"});
    assert!(!answered(&[at, lane, batch, start], 0));
}

// A batch whose last line is the guard's stop, at the bar or at a repeat that no start by hand has answered, stands stopped, so
// the lane runner's supervisor reads it as no work. A line of the batch after it, or a refusal answered by hand, is work again.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped.
#[test]
fn a_batch_stopped_at_its_repeat_or_its_bar_stands_until_a_line_of_it_or_a_hand_start() {
    let mut lines = lane_628();
    // a refusal alone is not yet a stop: the attempt after a restart may meet moved content
    assert_eq!(stopped_before(&lines, "lane-1", None), None);
    let repeat =
        json!({"event": "owed", "batch": "lane-1", "stopped": true, "line": "x", REPEAT: 1});
    lines.push(repeat.clone());
    // the runner's own lines and another batch's leave it standing
    lines.push(json!({"event": "stop", "pid": 1, "why": "error: x"}));
    lines.push(json!({"event": "run", "batch": "lane-2", "n": 1}));
    assert_eq!(
        stopped_before(&lines, "lane-1", None),
        Some("a repeat of a refused set")
    );
    assert_eq!(stopped_before(&lines, "lane-2", None), None);
    // a run of the batch since, or no such batch, is no stop
    let mut ran = lines.clone();
    ran.push(run(3, &FULL, Some("t3"), AT));
    assert_eq!(stopped_before(&ran, "lane-1", None), None);
    assert_eq!(stopped_before(&[], "lane-1", None), None);
    // a repeat of a refusal the session answers, once a runner is started by hand, is work again
    let mut hand = lane_628();
    hand[3][ANSWER] = json!("make lane-start");
    hand.push(repeat);
    assert_eq!(
        stopped_before(&hand, "lane-1", None),
        Some("a repeat of a refused set")
    );
    hand.push(json!({"event": "start", "pid": 2}));
    assert_eq!(stopped_before(&hand, "lane-1", None), None);
    // a bar's stop stands until its ejection
    let mut bar = lane_628();
    bar.push(json!({"event": "owed", "batch": "lane-1", BAR: {"asked": "m"}}));
    assert_eq!(stopped_before(&bar, "lane-1", None), Some("past its bar"));
    bar.push(json!({"event": "eject", "batch": "lane-1", "change": "a"}));
    assert_eq!(stopped_before(&bar, "lane-1", None), None);
}

// A first pass's refusal at attempt 2, made by `build`, its set red on `t2`.
fn refused_on(build: &Value) -> Vec<Value> {
    let mut lines = lane_628();
    lines[3][BUILD] = build.clone();
    lines
}

// Catches a batch kept off its gate by a fault of our own check after the mend serves its project, one run again under the build that
// refused it or in a project with tools of its own, and a session's owed answer taken as given by a build.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work.
#[test]
fn a_refused_set_runs_again_only_where_another_build_serves_the_project() {
    let repeat =
        json!({"event": "owed", "batch": "lane-1", "stopped": true, "line": "x", REPEAT: 2});
    let stands = Some("a repeat of a refused set");
    for (build, by, runs) in [
        (json!("b1"), Some("b1"), false),
        (json!("b1"), Some("b2"), true),
        (json!("b1"), None, false),
        // a refusal from before the builds were named
        (Value::Null, Some("b2"), true),
    ] {
        let mut lines = refused_on(&build);
        let met = before(&lines, "lane-1", (&names(&HALF), "t2"), now(), by);
        assert_eq!(met == Before::Run, runs, "{build} {by:?}");
        lines.push(repeat.clone());
        let want = stands.filter(|_| !runs);
        assert_eq!(stopped_before(&lines, "lane-1", by), want);
        lines[3][ANSWER] = json!("make lane-start");
        assert_eq!(stopped_before(&lines, "lane-1", by), stands);
    }
}

// Catches a mend that comes after the bar's minutes stopped by them, a batch that every new build runs again with no end, and a stop at
// the bar lifted by a build.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped.
#[test]
fn a_mend_starts_the_bar_s_minutes_again_and_not_its_runs() {
    let mut lines = refused_on(&json!("b1"));
    let day = now() + 86_400.0;
    let met = |lines: &[Value], at: f64, by: &str| {
        before(lines, "lane-1", (&names(&HALF), "t2"), at, Some(by))
    };
    assert_eq!(met(&lines, day, "b2"), Before::Run);
    // the minutes count from the first run after the mend
    lines.push(run(3, &HALF, Some("t9"), "2026-12-21T20:00:00Z"));
    assert_eq!(met(&lines, day, "b2"), Before::Run);
    let late = met(&lines, day + 5_400.0, "b2");
    assert!(matches!(late, Before::Bar { runs: 3, .. }), "{late:?}");
    let mut barred = lines.clone();
    barred.push(json!({"event": "owed", "batch": "lane-1", BAR: {"asked": "m"}}));
    let still = met(&barred, day, "b2");
    assert!(matches!(still, Before::Bar { runs: 3, .. }), "{still:?}");
    for n in 4..=6 {
        lines.push(run(n, &HALF, Some("t9"), "2026-12-21T20:00:00Z"));
    }
    let past = met(&lines, day, "b2");
    assert!(matches!(past, Before::Bar { runs: 6, .. }), "{past:?}");
}

// Catches a refusal written without its build, which every build would run again, and a stop whose words leave out what runs it.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn a_refusal_names_its_build_and_the_guard_lets_the_next_build_run_it() {
    let b = bare("lane-repeat-build");
    running(b.dir.path(), "b1");
    b.append("batch", &json!({"batch": "lane-1"}));
    b.append("run", &run(1, &HALF, Some("t"), AT));
    refused::<()>(&b.lane(), "lane-1", 1, "stop".to_owned()).unwrap_err();
    assert_eq!(b.lines().pop().unwrap()[BUILD], "b1");
    let one = "a".repeat(40);
    let met = || guard(&b.lane(), "lane-1", 2, (&[&one], "t"), &never);
    let err = met().unwrap_err();
    let then = "it runs again by itself once another build of karo's tools serves this project";
    assert!(err.contains(then), "{err}");
    running(b.dir.path(), "b2");
    assert_eq!(met(), Ok(()));
    karo_text::env::unset("KARO_TOOLS_DIR");
}

// Catches a lane started at a move of our build that the move cannot have freed, and one left still that it may have.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work.
#[test]
fn a_lane_is_freed_only_by_another_build_than_the_one_that_refused_it() {
    let open = Some("lane-1");
    let mut lines = refused_on(&json!("b1"));
    // parked, a runner writes no repeat: the refusal itself is the last line
    assert!(freed_by(&lines, open, Some("b2")));
    assert!(!freed_by(&lines, open, Some("b1")));
    assert!(!freed_by(&lines, open, None));
    lines.push(json!({"event": "owed", "batch": "lane-1", REPEAT: 2}));
    assert!(freed_by(&lines, open, Some("b2")));
    assert!(!freed_by(&lines, open, Some("b1")));
    // a stop at the bar, and a line of the batch since, are not the build's to free
    let mut bar = lines.clone();
    bar.push(json!({"event": "owed", "batch": "lane-1", BAR: {"asked": "m"}}));
    assert!(!freed_by(&bar, open, Some("b2")));
    let mut ran = lines.clone();
    ran.push(run(3, &FULL, Some("t3"), AT));
    assert!(!freed_by(&ran, open, Some("b2")));
    // a refusal that the session answers waits for its start
    for x in lines.iter_mut().filter(|x| x[REFUSED].is_u64()) {
        x[ANSWER] = json!("make lane-start");
    }
    assert!(!freed_by(&lines, open, Some("b2")));
}

// Catches a refused tip of `develop` left still after a mend, its runner gone idle, and one started again once it was answered.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work.
#[test]
fn a_refused_tip_with_no_batch_open_is_freed_by_another_build_until_it_is_answered() {
    let mut lines = vec![json!({"event": "batch", "batch": "lane-1"})];
    assert!(!freed_by(&lines, None, Some("b2")));
    assert!(!freed_by(&[], None, Some("b2")));
    lines.push(json!({"event": unowned::EVENT, "batch": "lane-1", "build": "b1"}));
    assert!(freed_by(&lines, None, Some("b2")));
    assert!(!freed_by(&lines, None, Some("b1")));
    lines.push(json!({"event": develop::WAIT, "state": "refused", "build": "b2"}));
    assert!(!freed_by(&lines, None, Some("b2")));
    assert!(freed_by(&lines, None, Some("b3")));
    lines.push(json!({"event": develop::WAIT, "state": "answered", "build": "b3"}));
    assert!(!freed_by(&lines, None, Some("b4")));
    // a tip at fault itself is not asked at every build for ever
    lines.pop();
    let again = lines[2].clone();
    lines.extend(vec![again.clone(); RUNS - 2]);
    assert!(freed_by(&lines, None, Some("b3")));
    lines.push(again);
    assert!(!freed_by(&lines, None, Some("b3")));
}

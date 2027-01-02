// `make build-lengths` over a small event log, each figure worked by hand beside it.

use super::held::{both, union, without};
use super::queue::{at_once, more_places, short, Short};
use super::{builds, cli, Build, Read};

// The stamp `s` seconds after 01:00 of the log's day, and that hour.
const HOUR: f64 = 1_767_229_200.0;

fn stamp(s: u32) -> String {
    format!(
        "2026-01-01T{:02}:{:02}:{:02}Z",
        1 + s / 3600,
        s / 60 % 60,
        s % 60
    )
}

// A step's line: of the pool tree b1 and the session `one`.
fn step(step: &str, make: &str, (a, b): (u32, u32), more: &str) -> String {
    format!(
        r#"{{"ev":"Phase","step":"{step}","t0":"{}","t1":"{}","clone":"/d/.worktrees/b1","make":"{make}","sid":"one"{more}}}"#,
        stamp(a),
        stamp(b)
    )
}

// A call's start and its end.
fn call(id: &str, make: &str, (a, b): (u32, u32)) -> [String; 2] {
    let of = |ev: &str, t: u32| {
        format!(
            r#"{{"t":"{}","sid":"one","ev":"{ev}","tool":"Bash","id":"{id}","make":"{make}"}}"#,
            stamp(t)
        )
    };
    [of("PreToolUse", a), of("PostToolUse", b)]
}

fn read(lines: &[String]) -> Read {
    let mut read = Read::default();
    for line in lines {
        read.take(line.as_bytes(), (HOUR, HOUR + 7200.0));
    }
    read.whole()
}

fn build(began: f64, ran: f64, waited: f64, held: f64, wait_held: f64) -> Build {
    Build {
        began: HOUR + began,
        ran,
        waited,
        held: Some(held),
        wait_held: Some(wait_held),
    }
}

// Catches a fast build that waited long counted as a slow one, and a build's wait counted as its run.
#[test]
fn a_build_is_as_long_as_it_ran_past_its_own_wait() {
    let [from, to] = call("c", "rust-test", (0, 300));
    let (got, loose) = builds(&read(&[
        from,
        step("slot-wait", "rust-test", (10, 190), r#","line":"first""#),
        step("build", "rust-test", (10, 200), ""),
        // a run that owes several builds waits before the first, whose line begins after
        step("slot-wait", "rust-test", (200, 260), ""),
        step("build", "rust-test", (265, 285), ""),
        // the next comes too late to be the one that waited
        step("slot-wait", "rust-test", (285, 290), ""),
        step("build", "rust-test", (305, 306), ""),
        to,
    ]));
    assert_eq!(
        got,
        [
            build(10.0, 10.0, 180.0, 10.0, 180.0),
            build(265.0, 20.0, 60.0, 20.0, 60.0),
            build(305.0, 1.0, 0.0, 0.0, 0.0)
        ]
    );
    assert_eq!(loose, [(HOUR + 285.0, HOUR + 290.0)]);
}

// Catches a minute said to hold a task up while the session did something else, or while a longer build or test ran beside it.
#[test]
fn a_build_holds_its_task_up_only_while_it_is_waited_on_and_ends_last() {
    // the call returns at 60 while the build runs on; a short search beside it names no make; the same make is asked again from 100
    let mut lines: Vec<String> = [
        call("a", "builder-checks", (0, 60)),
        call("b", "", (70, 76)),
        call("c", "builder-checks", (100, 250)),
    ]
    .concat();
    lines.push(step("build", "builder-checks", (0, 120), ""));
    // beside it a shorter one, which the longer outlasts, and a test that outlasts both from 110
    lines.push(step("check", "builder-checks", (20, 50), ""));
    lines.push(step("test", "builder-checks", (110, 200), ""));
    let (got, _) = builds(&read(&lines));
    assert_eq!(
        got,
        [
            build(0.0, 120.0, 0.0, 70.0, 0.0),
            build(20.0, 30.0, 0.0, 0.0, 0.0)
        ]
    );
}

// Catches a script that runs the make read as other work: its call names no make, or another's (the plan review of S2659 found 29 minutes an
// hour of slow builds so).
#[test]
fn a_build_is_waited_on_through_a_script_and_a_make_that_runs_another() {
    let held = |calls: &[[String; 2]]| {
        let mut lines = calls.concat();
        lines.push(step("build", "builder-checks", (10, 100), ""));
        builds(&read(&lines)).0[0].held
    };
    // the call that began it, cut off at 40, and a second that follows it
    assert_eq!(
        held(&[call("a", "", (9, 40)), call("b", "", (50, 90))]),
        Some(70.0)
    );
    assert_eq!(held(&[call("a", "builder-done", (0, 60))]), Some(50.0));
    // another make asked while the build runs on by itself, and a call over before it began
    assert_eq!(
        held(&[call("a", "decide", (20, 60)), call("b", "where", (0, 10))]),
        Some(0.0)
    );
}

// Catches a session with no call on record read as one that waited for nothing, a call whose session stopped left out, and one that a hook
// refused, which the log never sees end, read as open to the session's last line (714 of a day's 19,402: nothing then ran beside other work).
#[test]
fn a_session_with_no_call_is_not_known_and_a_call_with_no_end_lasts_to_the_next() {
    let lines = [step("build", "rust-test", (0, 30), "")];
    assert_eq!(builds(&read(&lines)).0[0].held, None);
    let [open, _] = call("a", "rust-test", (0, 0));
    let [other, _] = call("b", "where", (20, 0));
    let [line] = lines;
    let held = |calls: &[String]| builds(&read(&[calls, &[line.clone()]].concat())).0[0].held;
    assert_eq!(held(&[open.clone(), other]), Some(20.0));
    let [next, ended] = call("c", "where", (5, 25));
    assert_eq!(held(&[open, next, ended]), Some(5.0));
}

// Catches a line read twice, a scratch run's, one out of the window, and one that is no step or no call.
#[test]
fn only_the_windows_own_lines_are_read_each_once() {
    let ok = step("build", "rust-test", (0, 30), "");
    let [late, _] = call("a", "rust-test", (7300, 0));
    let got = read(&[
        ok.clone(),
        ok.clone(),
        step("build", "rust-test", (40, 50), r#","scratch":true"#),
        step("build", "rust-test", (7200, 7210), ""),
        step("format", "rust-test", (1, 2), ""),
        ok.replace("2026-01-01T01:00:30Z", "never"),
        ok.replace('}', ""),
        late,
    ]);
    assert_eq!((got.work.len(), got.waits.len()), (1, 0));
    assert!(got.calls.is_empty());
}

#[test]
fn stretches_are_joined_shared_and_cut() {
    let one = union(vec![(5.0, 7.0), (0.0, 2.0), (1.0, 3.0)]);
    assert_eq!(one, [(0.0, 3.0), (5.0, 7.0)]);
    assert_eq!(both(&one, &[(2.0, 6.0)]), [(2.0, 3.0), (5.0, 6.0)]);
    assert_eq!(
        without(&one, &[(1.0, 2.0), (6.0, 9.0)]),
        [(0.0, 1.0), (2.0, 3.0), (5.0, 6.0)]
    );
}

// Catches a queue miscounted at the window's ends, and places named that would leave a build waiting over a tenth of the time.
#[test]
fn the_queue_is_told_by_how_long_so_many_waited_at_once() {
    let held = at_once(
        &[(-5.0, 20.0), (10.0, 30.0), (30.0, 35.0), (200.0, 201.0)],
        (0.0, 100.0),
    );
    // one to 10, two to 20, one to 35, then none
    assert_eq!(held, [65.0, 25.0, 10.0]);
    assert_eq!(more_places(&held, 0.1), 1);
    assert_eq!(more_places(&held, 0.05), 2);
    assert_eq!(more_places(&at_once(&[], (0.0, 9.0)), 0.1), 0);
}

// Catches a started build's shortage put at the wrong time, and an old line, which does not say when, read as no shortage.
#[test]
fn a_started_builds_shortage_is_placed_back_from_its_end() {
    let dir = karo_gate_core::checks::scratch("build-lengths-short");
    let old = r#"{"ev":"Lack","t0":"2026-01-01T01:00:10.000Z","pid":1,"s":9,"gave":0}"#;
    std::fs::write(dir.join("holds.1.jsonl"), format!("{old}\n")).unwrap();
    assert_eq!(short(&dir), Short::default());
    let new = r#"{"ev":"Lack","t0":"2026-01-01T01:01:40.000Z","pid":1,"s":15,"at":[[90,10],[5,5]],"gave":0}"#;
    std::fs::write(dir.join("holds.jsonl"), format!("{new}\n")).unwrap();
    let got = short(&dir);
    assert_eq!(got.since, Some(HOUR + 100.0));
    assert_eq!(
        got.spans,
        [(HOUR + 10.0, HOUR + 20.0), (HOUR + 95.0, HOUR + 100.0)]
    );
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.held_minutes_read_first.
// Catches a class, a side or a line of the queue put in the wrong row, and a window read with the other's lines.
#[test]
fn the_report_sets_two_windows_side_by_side() {
    let dir = karo_gate_core::checks::scratch("build-lengths-report");
    let events = dir.join("karo-events");
    std::fs::create_dir_all(&events).unwrap();
    let mut lines: Vec<String> = call("a", "rust-test", (0, 300)).to_vec();
    lines.push(step(
        "slot-wait",
        "rust-test",
        (0, 180),
        r#","line":"first""#,
    ));
    lines.push(step("build", "rust-test", (0, 190), ""));
    lines.push(step("build", "scratch-build", (400, 640), ""));
    lines.push(step("slot-wait", "", (4000, 4360), ""));
    lines.push(step("lint", "lint-fix", (5000, 5030), "").replace("\"one\"", "\"two\""));
    std::fs::write(events.join("one.jsonl"), lines.join("\n")).unwrap();
    std::fs::write(events.join("notes.txt"), "no log").unwrap();
    let lack = r#"{"ev":"Lack","t0":"2026-01-01T02:00:00.000Z","s":1,"at":[],"gave":0}"#;
    std::fs::write(dir.join("holds.jsonl"), lack).unwrap();
    let at = dir.to_str().unwrap();
    let ask = |before: &str, after: &str| {
        let words = [
            "--common", at, "--slots", at, "--before", before, "--after", after,
        ];
        cli(&words.map(str::to_owned))
    };
    let got = ask(
        "2026-01-01T01:00:00Z..2026-01-01T02:00:00Z",
        "2026-01-01T02:00:00Z..2026-01-01T03:00:00Z",
    );
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    for row in [
        "before 2026-01-01T01:00:00Z..2026-01-01T02:00:00Z / after 2026-01-01T02:00:00Z..2026-01-01T03:00:00Z",
        "| under 15 s | 1 / 0 | 0.2 / 0.0 | 10 / - | 10 / - | 3.0 / 0.0 | 3.0 / 0.0 | 0.2 / 0.0 | 0.0 / 0.0 |",
        "| 15 to 60 s | 0 / 1 | 0.0 / 0.5 | - / 30 | - / 30 | 0.0 / 0.0 | 0.0 / 0.0 | 0.0 / 0.0 | 0.0 / 0.0 |",
        "| 1 to 3 min | 0 / 0 |",
        "| over 3 min | 1 / 0 | 4.0 / 0.0 | 240 / - | 240 / - | 0.0 / 0.0 | 0.0 / 0.0 | 0.0 / 0.0 | 4.0 / 0.0 |",
        "| all | 2 / 1 | 4.2 / 0.5 |",
        "calls are not on record: 0.0 / 0.5 min an hour.",
        "Waited with no build after, as where a run was stopped: 0.0 / 6.0 min an hour.",
        "| all | before | 3.0 | 95% | 5% | 0% | 0% | 0% | 0 |",
        "| all | after | 6.0 | 90% | 10% | 0% | 0% | 0% | 0 |",
        "| first | before | 3.0 | 95% |",
        "| first | after | 0.0 | 100% |",
        "| not said | after | 6.0 | 90% |",
        "| started, short of a further place | before | not on record |",
        "| started, short of a further place | after | 0.0 | 100% |",
    ] {
        assert!(got.stdout.contains(row), "wanted {row} in:\n{}", got.stdout);
    }
    // with every call on record the line of those not known is left out
    let known = ask(
        "2026-01-01T01:00:00Z..2026-01-01T01:30:00Z",
        "2026-01-01T01:30:00Z..2026-01-01T02:00:00Z",
    );
    assert!(!known.stdout.contains("not on record: "));
    for wrong in ["", "2026-01-01T02:00:00Z..2026-01-01T01:00:00Z"] {
        let got = ask(wrong, wrong);
        assert_eq!(got.code, 2);
        assert!(
            got.stderr.contains("usage: make build-lengths"),
            "{}",
            got.stderr
        );
    }
    assert_eq!(cli(&["--nothing".to_owned()]).code, 2);
}

// Catches a log that cannot be read ending the report.
#[test]
fn a_file_that_is_not_there_has_no_lines() {
    super::each_line(std::path::Path::new("/nowhere/at/all"), |_| {
        panic!("a line")
    });
}

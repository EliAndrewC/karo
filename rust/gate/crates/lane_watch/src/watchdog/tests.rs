// The coordinator's watchdog wakes the session only where a condition holds and the session has been inactive for its bound:
// never on every check, and never over work it has begun. The lane's owed lines are the exception and wake it at once. Each wake
// and stop is recorded, the session's stop with a reason ends it, and a clone has one.

use std::cell::Cell;
use std::path::Path;

use crate::real::described;
use karo_gate_task_tree::told;
use serde_json::{json, Value};

use super::{lines, report_cli, state, stop, take, watch, Finding, Watch, RESTART};

mod command_tests;
mod report_tests;
mod stand_in_tests;

// `make watchdog` over a clone whose status line shows nothing.
fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> karo_gate_core::Reply {
    let shown = |_: &Path| super::line::Shown::default();
    super::cli(common, env, &|what| {
        super::apart::answer(common, env, &shown, what)
    })
}

fn finding(kind: &'static str) -> Finding {
    Finding {
        kind,
        line: format!("watchdog: {kind} holds"),
        evidence: json!({}),
    }
}

fn lane(common: &Path) {
    std::fs::create_dir_all(karo_text::names::lane_dir(common)).unwrap();
}

// Checks 1 and 2 find nothing, check 3 finds a pick with the session at work (written 10 s ago), check 4 finds it with the session
// quiet 90 s: only check 4 wakes, its line recorded with the idle seconds.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn it_wakes_only_where_a_condition_holds_and_the_session_is_inactive() {
    let t = told::dir("lane-watchdog-wake");
    let common = t.path();
    lane(common);
    let clock = Cell::new(1_000.0);
    let checks = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        checks.set(checks.get() + 1);
    };
    let find = || match checks.get() {
        1 | 2 => Vec::new(),
        _ => vec![finding("pick")],
    };
    let active = || {
        Some(if checks.get() == 3 {
            clock.get() - 10.0
        } else {
            clock.get() - 90.0
        })
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &now,
        sleep: &sleep,
        find: &find,
        active: &active,
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &as_given,
        outrun: &bool::default,
        unattended: false,
    };
    let said = watch(&w).unwrap();
    assert_eq!(checks.get(), 4);
    assert_eq!(said, ["watchdog: pick holds", RESTART]);
    let log = lines(common);
    assert_eq!(log.len(), 2, "{log:?}");
    assert_eq!(log[0]["event"], "start");
    assert_eq!(log[1]["event"], "wake");
    assert_eq!(log[1]["idle_s"], 90.0);
    assert_eq!(log[1]["found"][0]["kind"], "pick");
    // a session whose activity cannot be read is woken at the first finding, its idle seconds unknown
    let unknown = || None;
    let first = Watch {
        active: &unknown,
        ..w
    };
    assert_eq!(watch(&first).unwrap().len(), 2);
    assert_eq!(lines(common)[3]["idle_s"], Value::Null);
    // a standstill of develop is said to a session at work, and of what is found with it nothing else
    // Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
    let both = || vec![finding("pick"), finding(super::progress::DEVELOP)];
    let busy = Watch {
        find: &both,
        active: &|| Some(clock.get()),
        ..first
    };
    assert_eq!(
        watch(&busy).unwrap(),
        ["watchdog: develop-unmoved holds", RESTART]
    );
    // an overload too, which the session at work may be the cause of
    // Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
    let full = || vec![finding("pick"), finding(super::overload::KIND)];
    let busy = Watch {
        find: &full,
        ..busy
    };
    assert_eq!(
        watch(&busy).unwrap(),
        ["watchdog: overloaded holds", RESTART]
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_stop_recorded_since_its_start_ends_it_and_a_stop_needs_a_reason() {
    let t = told::dir("lane-watchdog-stop");
    let common = t.path();
    lane(common);
    // an earlier stop does not end a later watch
    assert_eq!(
        stop(common, Some("the GM's stop"), (None, None), 10.0).code,
        0
    );
    let clock = Cell::new(100.0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        // the session's stop, said during the first wait
        let _ = stop(common, Some("waiting on the GM"), (None, None), clock.get());
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        // the stop said in the first wait ends the watch before it asks either
        find: &Vec::new,
        active: &Option::default,
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &as_given,
        outrun: &bool::default,
        unattended: false,
    };
    assert_eq!(
        watch(&w).unwrap(),
        ["watchdog: stopped (waiting on the GM)"]
    );
    // the watch ended before it stepped the wait, which says nothing here
    assert!((w.lane)().unwrap().is_none());
    let bare = stop(common, Some("idle"), (None, None), 1.0);
    assert_eq!(bare.code, 2);
    assert!(bare.stderr.contains("REASON="), "{}", bare.stderr);
    assert_eq!(stop(common, None, (None, None), 1.0).code, 2);
    let said = stop(common, Some("nothing owed now"), (None, None), 1.0);
    assert!(
        said.stdout.contains("stop recorded (nothing owed now)"),
        "{}",
        said.stdout
    );
    // the last line says that it stays off, till when the guard is quiet (10 minutes where none are named), and the restart
    let last = said.stdout.lines().last().unwrap_or_default();
    let quiet =
        "Its guard is quiet till 1970-01-01T00:10:01Z (10 min), then wakes you every 10 min";
    assert!(last.contains("IT STAYS OFF until you run `make watchdog`"));
    assert!(last.contains(quiet), "{last}");
    assert!(last.contains("make watchdog-restart"), "{last}");
    // minutes named, blank, none, or past the most
    let named = |m: &str| stop(common, Some("nothing owed now"), (Some(m), None), 1.0);
    assert_eq!((named(" 120 ").code, named("").code), (0, 0));
    let until: Vec<_> = lines(common)
        .iter()
        .rev()
        .take(2)
        .map(|l| l["until"].clone())
        .collect();
    assert_eq!(until, [json!(601.0), json!(7201.0)]);
    for m in ["0", "-5", "121", "soon", "NaN"] {
        let refused = named(m);
        assert_eq!(refused.code, 2, "{m}");
        assert!(refused.stderr.contains("from 1 to 120"));
    }
    // a log that cannot be written is the error, exit 1
    let gone = t.path().join("none");
    assert_eq!(
        stop(&gone, Some("nothing owed now"), (None, None), 1.0).code,
        1
    );
    // a log that opens but takes no write (a full disk) is the error too
    let full = t.path().join("full");
    lane(&full);
    std::os::unix::fs::symlink("/dev/full", state::log_path(&full)).unwrap();
    let said = stop(&full, Some("nothing owed now"), (None, None), 1.0);
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("watchdog: "), "{}", said.stderr);
    let w = Watch { common: &gone, ..w };
    assert!(watch(&w).is_err());
}

// Would catch the GM's words lost on the way to the guard, and a stop on them made while the scheduler runs.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_stop_keeps_the_gm_s_words_only_while_the_scheduler_is_off() {
    let t = told::dir("lane-watchdog-stop-gm");
    let common = &t.path().join("common");
    lane(common);
    // the GM's words are kept and said, blank ones are none, and with the scheduler on they are refused
    let gm = |w: &str| stop(common, Some("the scheduler is off"), (None, Some(w)), 1.0);
    assert!(gm(" off till Monday ")
        .stdout
        .contains("(10 min) and, on the GM's word, for as long after as the scheduler is off"));
    assert_eq!(lines(common).last().unwrap()["gm"], "off till Monday");
    assert!(!gm(" ").stdout.contains("on the GM's word"));
    let clone = karo_lane_facts::knobs::clone_of(common);
    let by = karo_lane::tiers::By {
        why: "the GM said so",
        who: "E",
        utc: "2026-12-28T20:00:00Z",
    };
    karo_lane::tiers::set(&clone, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let on = gm("off till Monday");
    assert_eq!(on.code, 2);
    assert!(on.stderr.contains("it is on"), "{}", on.stderr);
}

// Would catch a filing that wakes the session, one held back while the session works, one not left at all, a finding with something to answer
// swallowed beside it, and a filing marked as left that could not be written.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_finding_to_file_goes_to_the_runner_and_wakes_nobody() {
    let t = told::dir("lane-watchdog-filing");
    let common = t.path();
    lane(common);
    let one = |key: &str| karo_lane_facts::watch_filing::Filing {
        key: key.to_owned(),
        ..Default::default()
    };
    let to_file = Finding {
        evidence: super::filing::with(json!({"to": 5}), &[one("a"), one("b")]),
        ..finding("needless-tool-build")
    };
    // the lane's directory holds a file where the filings go: nothing is left and nothing marked, and it is found again
    let folder = karo_text::names::lane_dir(common).join("to-file");
    std::fs::write(&folder, "").unwrap();
    let clock = Cell::new(0.0);
    let checks = Cell::new(0);
    let found = || {
        checks.set(checks.get() + 1);
        match checks.get() {
            1 => vec![to_file.clone()],
            2 => {
                assert_eq!(lines(common).len(), 1);
                std::fs::remove_file(&folder).unwrap();
                vec![to_file.clone()]
            }
            3 => Vec::new(),
            _ => vec![to_file.clone(), finding("pick")],
        }
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &|s| clock.set(clock.get() + s),
        find: &found,
        // at work at the first three checks
        active: &|| Some(if checks.get() < 4 { clock.get() } else { 0.0 }),
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &as_given,
        outrun: &bool::default,
        unattended: false,
    };
    assert_eq!(watch(&w).unwrap(), ["watchdog: pick holds", RESTART]);
    let log = lines(common);
    let events: Vec<_> = log.iter().map(|l| l["event"].as_str().unwrap()).collect();
    assert_eq!(events, ["start", "filing", "filing", "wake"]);
    assert_eq!(log[1]["found"][0]["evidence"], json!({"to": 5, "file": 2}));
    assert_eq!(log[3]["found"].as_array().unwrap().len(), 1);
    let left = karo_lane_facts::watch_filing::waiting(common);
    assert_eq!(left, [one("a"), one("b")]);
}

// The command: a knob that is no number refused, a second watchdog refused while one holds the lock, a lock that cannot be made the
// error; and a whole run over an owed item due wakes at once with no transcript read (`LANE_WATCHDOG_S=0`).
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
// SLOW: the whole command is run under its real lock
#[test]
fn the_command_refuses_a_second_and_wakes_over_a_due_owed_item() {
    let t = told::dir("lane-watchdog-cli");
    t.real_locks();
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let bad = |n: &str| (n == "LANE_WATCHDOG_S").then(|| "soon".to_owned());
    assert_eq!(cli(&common, &bad).code, 2);
    assert_eq!(report_cli(&common, &bad, 0.0).code, 2);
    let bad_orphan = |n: &str| (n == super::orphan::ORPHAN_KNOB).then(|| "late".to_owned());
    assert_eq!(cli(&common, &bad_orphan).code, 2);
    let bad_slow = |n: &str| (n == super::progress::SLOW_KNOB).then(|| "thrice".to_owned());
    assert_eq!(cli(&common, &bad_slow).code, 2);
    let bad_line = |n: &str| (n == super::line::LINE_KNOB).then(|| "long".to_owned());
    assert_eq!(cli(&common, &bad_line).code, 2);
    let bad_priority = |n: &str| (n == super::line::PRIORITY_KNOB).then(|| "long".to_owned());
    assert_eq!(cli(&common, &bad_priority).code, 2);
    let bad_behind = |n: &str| (n == super::stray::BEHIND_KNOB).then(|| "far".to_owned());
    assert_eq!(cli(&common, &bad_behind).code, 2);
    let bad_hook = |n: &str| (n == super::hooks::SLOW_KNOB).then(|| "long".to_owned());
    assert_eq!(cli(&common, &bad_hook).code, 2);
    let row = json!({"utc": "2026-12-01T00:00:00Z", "note": "brief T5", "when": "2026-12-01", "state": "open"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{row}\n")).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    let lock = karo_text::names::lane_dir(&common).join(karo_lane::lane_wake::WATCHDOG_LOCK);
    let held = karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    let second = cli(&common, &env);
    assert_eq!(second.code, 2);
    assert!(second.stderr.contains("already runs"), "{}", second.stderr);
    // let go by `flock -u` and not by the drop alone: a child that another test's thread forked before its exec keeps a copy of
    // the descriptor, and the zero-wait take below would read the lock as held
    assert!(karo_os::tool::flock(&held, "-u"));
    drop(held);
    let _host = described::host(|_| {});
    // a stray's builds, which the desk takes with no helper to start, and the GM's last word, by which urgent questions are asked for
    let bare = t.path().join("bare");
    std::fs::create_dir(&bare).unwrap();
    let store = t.path().join(".cache/l7r-tools/store");
    std::fs::create_dir_all(&store).unwrap();
    let now = super::stamp(crate::real::now());
    let built = format!("{now}\t{}\tkaro-gate\tk\tbuilt\t-\t-\t-\n", bare.display());
    std::fs::write(store.join("asks.log"), built.repeat(3)).unwrap();
    let gm = json!({(karo_records::gm_questions::GM_AT): now}).to_string();
    std::fs::write(common.join("escalation-state.json"), gm).unwrap();
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    assert!(
        woke.stdout.contains("owed item due - #1 brief T5"),
        "{}",
        woke.stdout
    );
    assert!(
        woke.stdout.contains("owed item(s) #1 stand open"),
        "{}",
        woke.stdout
    );
    let report = report_cli(&common, &|_| None, 1e12);
    assert!(
        report.stdout.contains("1 wake(s) judged, 0 correct"),
        "{}",
        report.stdout
    );
    // the lane's directory a file: no lock can be made
    let t2 = told::dir("lane-watchdog-cli-nolock");
    std::fs::write(t2.path().join(karo_text::names::LANE_DIR), "").unwrap();
    assert_eq!(cli(t2.path(), &|_| None).code, 1);
}

// The lane's owed lines are a finding whose wake prints the lines that the take returns, and the mark moves as the wait moves it.
// Where another reader took them first, the take is empty and wakes nothing, and the watch goes on.
//
// The wait's step runs every `poll_s`, between the checks every `every_s`. Its lines wake the watch at once, whether the session
// is at work or not, recorded as a wake of kind `lane-owed`, and a step that errs is the watch's error.
//
// The lines open with `lane:`, so a session that reads only the wake's `watchdog: ` lines would miss them; the wake therefore
// heads them with a `watchdog: ` line that names them.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_wait_s_step_wakes_it_at_once_between_its_checks() {
    let t = told::dir("lane-watchdog-lane");
    let common = t.path();
    lane(common);
    let clock = Cell::new(1_000.0);
    let steps = Cell::new(0);
    let finds = Cell::new(0);
    let sleep = |s: f64| clock.set(clock.get() + s);
    let find = || {
        finds.set(finds.get() + 1);
        vec![finding("pick")]
    };
    let step = || {
        steps.set(steps.get() + 1);
        Ok((steps.get() == 3)
            .then(|| vec!["lane: r4 filed".to_owned(), "lane: r5 filed".to_owned()]))
    };
    // the session at work: the pick is never said, the step's lines are
    let w = Watch {
        common,
        poll_s: 5.0,
        every_s: 10.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &find,
        active: &|| Some(clock.get()),
        lane: &step,
        heal: &Vec::new,
        desk: &as_given,
        outrun: &bool::default,
        unattended: false,
    };
    let said = watch(&w).unwrap();
    assert_eq!(
        said,
        [
            "watchdog: woke on the lane's owed line(s) - the 2 below, each opening \"lane:\" or \"owed:\"",
            "lane: r4 filed",
            "lane: r5 filed",
            RESTART
        ]
    );
    // a read of its `watchdog: ` lines alone names the finding, never the restart alone
    let heads: Vec<&String> = said
        .iter()
        .filter(|l| l.starts_with("watchdog: "))
        .collect();
    assert!(heads.len() == 2 && heads[0] != RESTART, "{heads:?}");
    // steps at 5, 10 and 15 s; the check at 10 s alone
    assert_eq!((steps.get(), finds.get()), (3, 1));
    let wake = lines(common).pop().unwrap();
    assert_eq!(wake["found"][0]["kind"], super::find::LANE);
    assert_eq!(wake["found"][0]["evidence"]["lines"], 2);
    assert_eq!(wake["idle_s"], 0.0);
    let erring = || Err("lane: the log cannot be written".to_owned());
    let w = Watch { lane: &erring, ..w };
    assert_eq!(watch(&w).unwrap_err(), "lane: the log cannot be written");
}

// Catches the count and the flags written and never asked for: the watch says a check that compiled twice and a flag with no answer, a slow
// run is told with what it compiled, and `make slow-run` reads the same logs.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
// SLOW: a whole command reads a recorded day of builds
#[test]
fn the_watch_counts_second_compiles_and_says_an_open_flag() {
    use super::progress::{self, CHECK, LAND};
    let t = told::dir("lane-watchdog-twice");
    let (common, _) = super::flag::figures::tests::clone(t.path());
    let at = |s: &str| karo_os::iso::parse(s).unwrap();
    let starts = progress::live::lines(&common);
    let raised = json!({"event": "wake", "t": 1.0, "found": [{"kind": "slow-run", "evidence": {"flag": "check-1"}}]});
    let bounds = progress::Bounds::of(&|_| None, 3600.0).unwrap();
    let now = at("2026-12-25T20:26:00Z");
    let found = super::compiled_twice(&common, &starts, &[raised], now, &bounds);
    let said = |kind: &str, words: &str| {
        let of = |f: &&Finding| f.kind == kind && f.line.contains(words);
        found.iter().filter(of).count()
    };
    assert_eq!(said(super::twice::KIND, "check-4027 has compiled "), 1,);
    assert_eq!(said(super::flag::OPEN, "the flag of check-1"), 1);
    let whole = |tier, since: &str| super::whole(&common, &starts, tier, "check-4027", at(since));
    let own = whole(&CHECK, "2026-12-25T20:09:26Z").unwrap();
    assert!(own.count.again > 0 && own.should.is_some_and(|m| m > 0.0));
    assert_eq!(own.change, None);
    assert_eq!(whole(&LAND, "2026-12-25T20:09:26Z"), None);
    assert_eq!(whole(&CHECK, "2026-12-25T23:00:00Z"), None);
    let env = |n: &str| (n == "SLOW_RUN").then(|| "check-4027".to_owned());
    let shown = super::slow_run_cli(&common, &env, at("2026-12-25T21:00:00Z"));
    assert!(shown.stdout.contains("2. Was anything compiled twice? 1"),);
    // of two runs in the tree since, the first is the one asked of
    let tree = karo_text::layout::Layout::from_common(&common).role_tree(CHECK.tree);
    let end = "2026-12-25T20:59:00Z";
    let later = json!({"ev": "Phase", "step": "build", "t0": "2026-12-25T20:58:00Z", "t1": end, "t": end, "code": 0, "make": "m", "clone": tree, "run": 999_999, "crates": ["x"], "compiled": 1});
    std::fs::write(
        super::events_dir(&common).join("b.jsonl"),
        later.to_string(),
    )
    .unwrap();
    assert_eq!(
        whole(&CHECK, "2026-12-25T20:09:26Z").unwrap().count,
        own.count
    );
}

// Would catch a report's command read with no bounds and saying nothing at all.
// Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
#[test]
fn each_report_s_command_refuses_a_stretch_that_is_no_time() {
    let t = told::dir("lane-watchdog-clis");
    let env = |k: &str| (k == "SINCE").then(|| "no time".to_owned());
    let now = "2026-12-30T00:00:00Z";
    for run in [
        super::screen_turns_cli,
        super::passed_over_cli,
        super::queued_unstartable_cli,
        super::screen_drawn_cli,
        super::screen_rows_cli,
        super::messages_held_cli,
        super::ttt_shown_cli,
    ] {
        let got = run(t.path(), &env, now);
        assert_ne!(got.code, 0, "{got:?}");
    }
    let turns = super::turns_cli(t.path(), &|_| None);
    assert!(!format!("{}{}", turns.stdout, turns.stderr).is_empty());
}

// The desk as it stands where nothing waits at it.
#[allow(clippy::unnecessary_wraps, reason = "the signature the watch takes")]
fn as_given(_: f64, found: Vec<Finding>) -> Result<Vec<Finding>, String> {
    Ok(found)
}

// Catches an overload that the watch's check of the lane never says, or says without asking who uses the machine.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
// SLOW: the lane's whole check over a made clone, which alone asks who uses the machine
#[test]
fn the_lane_s_check_says_an_overloaded_machine_and_who_uses_it() {
    let dir = karo_os::tempdir::TempDir::new("watchdog-lane-overload");
    let _host = described::host(|_| {});
    let now = 1_798_776_000.0;
    let waits = json!({"cpu_some": [99.0, 99.0, 90.0], "io_full": [0.0, 0.0, 0.0], "mem_full": [0.0, 0.0, 0.0]});
    let all: String = (0..65)
        .rev()
        .map(|n| {
            let utc = super::stamp(now - 10.0 * f64::from(n));
            format!("{}\n", json!({"utc": utc, "host": waits, "own": waits}))
        })
        .collect();
    let file = dir.join(karo_gate_memory::memuse::SAMPLES);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, all).unwrap();
    std::fs::create_dir_all(karo_text::names::lane_dir(dir.path())).unwrap();
    let stalled = super::stall::Bounds::of(&|_| None).unwrap();
    let moved = super::progress::Bounds::of(&|_| None, stalled.again_s).unwrap();
    let found = super::lane_stalls(dir.path(), &|_| None, now, &stalled, &moved);
    let said = found
        .iter()
        .find(|f| f.kind == super::overload::KIND)
        .unwrap();
    assert!(said.line.contains("WHO USES IT"), "{}", said.line);
}

// The stall watchdog's stand-in and the lock it hands to a session's own.

use super::*;

// The stall watchdog's stand-in wakes no one: what it finds becomes an `owed` line of the lane's log and it watches on. It ends
// once a session's own watchdog asks for its lock.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_stand_in_writes_what_it_finds_and_ends_when_a_session_s_own_asks() {
    let t = told::dir("lane-watchdog-stand-in");
    let common = t.path();
    lane(common);
    let clock = Cell::new(1_000.0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        if clock.get() >= 1_180.0 {
            let ask = json!({"t": clock.get(), "event": state::ATTEND});
            state::record(common, &ask).unwrap();
        }
    };
    let asked = Cell::new(0);
    let find = || {
        asked.set(asked.get() + 1);
        vec![finding("slow-run")]
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &find,
        active: &Option::default,
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: true,
    };
    let said = watch(&w).unwrap();
    assert_eq!(
        said,
        ["watchdog: stopped (a session's own watchdog takes over)"]
    );
    assert_eq!(asked.get(), 2);
    let owed = karo_lane::lane_wake::take_unread(common);
    assert_eq!(owed, ["lane: watchdog: slow-run holds"; 2]);
    let log = lines(common);
    assert!(log[0][state::UNATTENDED] == true && log[1][state::UNATTENDED] == true);
    assert_eq!(log[1]["found"][0]["kind"], "slow-run");
    // its wakes, which woke no session, are not judged
    let report = report_cli(common, &|_| None, 1e12);
    assert!(
        report.stdout.contains("0 wake(s) judged"),
        "{}",
        report.stdout
    );
    // a lane's log that takes no line is the error
    std::fs::remove_file(karo_text::names::lane_dir(common).join("lane.jsonl")).unwrap();
    std::fs::create_dir(karo_text::names::lane_dir(common).join("lane.jsonl")).unwrap();
    clock.set(2_000.0);
    let quiet = |s: f64| clock.set(clock.get() + s);
    let w = Watch { sleep: &quiet, ..w };
    assert!(watch(&w).is_err());
}

// The lock handed over: a session's own that finds a stand-in holding it asks and has it once let go; one not let go, one held by
// another session's own, and a second stand-in are refused.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_session_s_own_takes_a_stand_in_s_lock_over() {
    let t = told::dir("lane-watchdog-take");
    t.real_locks();
    let common = t.path();
    lane(common);
    let start = json!({"t": 1.0, "event": "start", (state::UNATTENDED): true});
    state::record(common, &start).unwrap();
    let held = take(common, true, 0.0).unwrap();
    assert_eq!(take(common, true, 5.0).unwrap_err().code, 2);
    assert!(lines(common).iter().all(|l| l["event"] != state::ATTEND));
    assert_eq!(take(common, false, 0.01).unwrap_err().code, 2);
    assert_eq!(lines(common)[1]["event"], state::ATTEND);
    let own = std::thread::scope(|s| {
        let own = s.spawn(|| take(common, false, 10.0));
        // let go once it has asked
        while lines(common).len() < 3 {
            std::thread::yield_now();
        }
        assert!(karo_os::tool::flock(&held, "-u"));
        own.join().unwrap()
    });
    let _own = own.unwrap();
    state::record(common, &json!({"t": 2.0, "event": "start"})).unwrap();
    assert_eq!(take(common, false, 5.0).unwrap_err().code, 2);
}

// The stand-in's command run whole, by its variable: a due owed item, which its prompts say, is not its to say; a stop ends it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_command_runs_a_stand_in_by_its_variable() {
    let t = told::dir("lane-watchdog-cli-stand-in");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let row = json!({"utc": "2026-12-01T00:00:00Z", "note": "brief T5", "when": "2026-12-01", "state": "open"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{row}\n")).unwrap();
    // (a disk sweep on record, so its absence is no finding here)
    let swept = karo_text::names::lane_dir(&common).join(karo_text::names::DISK_SWEEP);
    std::fs::create_dir_all(swept.parent().unwrap()).unwrap();
    std::fs::write(swept, "{\"utc\": \"2126-01-01T00:00:00Z\"}\n").unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0.05".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        state::UNATTENDED_VAR => Some("1".to_owned()),
        _ => None,
    };
    let at = common.clone();
    let _host = described::host(move |n| {
        assert!(state::unattended(&at));
        if n == 5 {
            assert_eq!(
                stop(&at, Some("the test is over"), (None, None), 1e12).code,
                0
            );
        }
    });
    let done = cli(&common, &env);
    assert_eq!(
        (done.code, done.stdout.as_str()),
        (0, "watchdog: stopped (the test is over)\n")
    );
    assert!(lines(&common).iter().all(|l| l["event"] != "wake"));
}

// The command run whole with its live readers: what it wakes over, frees and refuses.

use super::*;

// The command's live lane reader and take: a stall the lane owes past the mark, the wait quiet (`run-dispatch=runner`, a run list
// standing) and nothing alive working it - `wake::quiet::alive` asked and false - so it wakes, its line taken and printed.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_wakes_over_a_stall_the_lane_owes_with_nothing_alive() {
    let t = karo_gate_task_tree::told::repo("lane-watchdog-stall");
    let common = t.path().join(".git");
    let by = karo_lane::tiers::By {
        why: "the watchdog's stall case",
        who: "test",
        utc: "2026-12-12T12:00:00Z",
    };
    karo_lane::tiers::set(t.path(), karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let names = [("477 T1".to_owned(), None)];
    karo_lane::pool_hold::run::set(&common, &names, ("the GM's run", "u"), (false, 2, 10)).unwrap();
    let owed =
        json!({"why": karo_lane::lane_wake::heartbeat::WHY, "line": "lane: the heartbeat stalled"});
    crate::log::append(&common, "2026-11-28T03:00:00Z", "owed", &owed).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    let _host = described::host(|_| {});
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    assert!(
        woke.stdout.contains("lane: the heartbeat stalled"),
        "{}",
        woke.stdout
    );
}

// Catches `make overload` not reading who uses the machine, or an answer not reaching the log.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn the_command_says_who_uses_the_machine() {
    let t = told::dir("lane-watchdog-overload");
    lane(t.path());
    let _host = described::host(|_| {});
    let said = crate::watchdog::overload_cli(t.path(), &|_| None, 0.0);
    assert!(said.stdout.contains("WHO USES IT"), "{}", said.stdout);
}

// Each check frees the trees that mend themselves, a `release` line each, whether the session is idle or not, and the watch goes
// on, waking only at a finding.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_tree_freed_by_the_watch_is_recorded_and_the_watch_goes_on() {
    let t = told::dir("lane-watchdog-heal");
    let common = t.path();
    lane(common);
    let clock = Cell::new(1_000.0);
    let checks = Cell::new(0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        checks.set(checks.get() + 1);
    };
    let find = || match checks.get() {
        1 | 2 => Vec::new(),
        _ => vec![finding("pick")],
    };
    let heal = || match checks.get() {
        1 => vec![json!({"tree": "/w/b1", "holder": "477 T531", "code": 0})],
        2 => vec![json!("not an object")],
        _ => Vec::new(),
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
        heal: &heal,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    assert_eq!(watch(&w).unwrap(), ["watchdog: pick holds", RESTART]);
    assert_eq!(checks.get(), 3);
    let log = lines(common);
    let events: Vec<&str> = log.iter().map(|l| l["event"].as_str().unwrap()).collect();
    assert_eq!(events, ["start", "release", "release", "wake"]);
    assert_eq!(log[1]["tree"], "/w/b1");
    assert_eq!(log[1]["holder"], "477 T531");
    assert_eq!(log[1]["t"], 1_060.0);
    let report = report_cli(common, &|_| None, 1e12);
    assert!(
        report
            .stdout
            .contains("2 tree(s) freed by the watch itself"),
        "{}",
        report.stdout
    );
}

// The release is `make builder-tree-release`'s own call, from the coordinator's tree; with no pool there, its refusal.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_release_is_builder_tree_release_s_own_call() {
    let t = told::dir("lane-watchdog-release");
    let held = karo_text::builder_pool::Tree {
        tree: t.path().join("b1"),
        feature: "477".to_owned(),
        tasks: vec!["T531".to_owned()],
        since: "2026-12-14T18:37:06Z".to_owned(),
    };
    let said = super::super::release(&t.path().join("repo/.git"), &held);
    assert_ne!(said.code, 0, "{said:?}");
    assert!(said.stderr.contains("builder-tree"), "{said:?}");
}

// A session has one wake-up: the watchdog runs `make lane-wait`'s own step, so what the wait writes and wakes on (here a dead
// runner over an open batch, its line written after the grace) wakes the watchdog, with no lane-wait running beside it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_says_what_the_wait_would_a_dead_runner_over_an_open_batch() {
    let t = told::dir("lane-watchdog-dead");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let at = "2026-11-28T03:00:00Z";
    crate::log::append(
        &common,
        at,
        "start",
        &json!({"pid": 7, "why": "make lane-start"}),
    )
    .unwrap();
    let batch = json!({"batch": "461-1", "changes": ["a1b2c3d4e5", "f6a7b8c9d0"]});
    crate::log::append(&common, at, "batch", &batch).unwrap();
    // an owed item due is a finding of its own, so a watch that never takes the wait's step still ends
    let row = json!({"utc": "2026-12-01T00:00:00Z", "note": "brief T5", "when": "2026-12-01", "state": "open"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{row}\n")).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_WAIT_POLL_S" | "LANE_DEAD_GRACE_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    let _host = described::host(|_| {});
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    assert!(
        woke.stdout
            .contains("lane: the runner is not running and batch 461-1 is open"),
        "{}",
        woke.stdout
    );
    let logged = lines(&common).pop().unwrap();
    // no helper starts here, so the desk hands the line back; its own row before that one names the line's kind
    assert_eq!(
        logged["found"][0]["kind"],
        super::super::desk::EVENT,
        "{logged}"
    );
    let laid = &lines(&common)[1];
    assert_eq!(laid["found"][0]["kind"], super::super::find::LANE, "{laid}");
}

// The command: a knob of the wait it steps (`LANE_DEAD_GRACE_S`) that is no number refused, exit 2, as its own knobs are.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_refuses_a_wait_knob_that_is_no_number() {
    let t = told::dir("lane-watchdog-wait-knob");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0".to_owned()),
        "LANE_DEAD_GRACE_S" => Some("soon".to_owned()),
        _ => None,
    };
    let refused = cli(&common, &env);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("LANE_DEAD_GRACE_S"),
        "{}",
        refused.stderr
    );
}

// A runner that stops on its own `owed` line (`"stopped": true`) writes a `stop` line whose `why` is that line, and the wait's
// step says it again as `lane: the runner stopped (error: <line>) - ...`. Where a watchdog's wake already said that line, the
// restatement wakes no one, and the watch goes on to the next line that does.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_runner_stop_restating_a_line_a_wake_said_wakes_no_one() {
    let t = told::dir("lane-watchdog-restated");
    let common = t.path();
    lane(common);
    let owed = "lane: batch lane-508 (develop's snapshot 787220af12): make land's first pass refused at attempt 1 - the runner stopped";
    super::super::record(
        common,
        &json!({"event": "wake", "found": [{"kind": super::super::find::LANE, "line": format!("lane: r4 filed\n{owed}")}]}),
    )
    .unwrap();
    let clock = Cell::new(1_000.0);
    let steps = Cell::new(0);
    let sleep = |s: f64| clock.set(clock.get() + s);
    let step = || {
        steps.set(steps.get() + 1);
        Ok(match steps.get() {
            1 => Some(vec![crate::wake::step::stop_line(&format!(
                "error: {owed}"
            ))]),
            // the second step's stop ends the watch (`steps` is 2 below), so no third step is asked
            _ => Some(vec![crate::wake::step::stop_line("error: no tree")]),
        })
    };
    let w = Watch {
        common,
        poll_s: 5.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &Vec::new,
        active: &|| Some(clock.get()),
        lane: &step,
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    let said = watch(&w).unwrap();
    let want = crate::wake::step::stop_line("error: no tree");
    assert_eq!(said[1], want, "{said:?}");
    assert_eq!(steps.get(), 2);
    // a line the session has not been said is no restatement
    assert_eq!(crate::wake::step::restated("lane: r4 filed"), None);
}

// A step whose one line [`super::unsaid`] drops, as a restatement of what a wake already said, has nothing left to say and wakes no one.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_step_left_with_nothing_to_say_wakes_no_one() {
    let t = told::dir("lane-watchdog-info");
    let common = t.path();
    lane(common);
    let owed = "lane: batch lane-9 red, the runner stopped";
    super::super::record(
        common,
        &json!({"event": "wake", "found": [{"kind": super::super::find::LANE, "line": owed}]}),
    )
    .unwrap();
    let clock = Cell::new(1_000.0);
    let steps = Cell::new(0);
    let sleep = |s: f64| clock.set(clock.get() + s);
    let step = || {
        steps.set(steps.get() + 1);
        Ok(match steps.get() {
            1 => None,
            // a stop restating the line the wake above said
            2 => Some(vec![crate::wake::step::stop_line(&format!(
                "error: {owed}"
            ))]),
            _ => Some(vec!["lane: r5 filed".to_owned()]),
        })
    };
    let w = Watch {
        common,
        poll_s: 5.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &Vec::new,
        active: &|| Some(clock.get()),
        lane: &step,
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    let said = watch(&w).unwrap();
    assert_eq!(steps.get(), 3, "{said:?}");
    assert_eq!(
        said,
        [
            "watchdog: woke on the lane's owed line(s) - the 1 below, each opening \"lane:\" or \"owed:\"",
            "lane: r5 filed",
            RESTART
        ]
    );
}

// The command's live reader of `/proc`: a command of the harness's shell standing still in the clone, past a bound of 0, wakes
// it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_command_wakes_over_a_command_that_stands_still_in_the_clone() {
    use std::os::unix::process::CommandExt as _;
    let t = karo_gate_task_tree::told::repo("lane-watchdog-still-live");
    let common = t.path().join(".git");
    lane(&common);
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_WATCHDOG_STILL_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    // `sleep` under the name the harness's shell has on its command line; it ends by itself were the test to fail before the kill
    let mut hung = std::process::Command::new("sleep")
        .arg0("/h/.claude/shell-snapshots/s.sh")
        .arg("60")
        .current_dir(t.path())
        .spawn()
        .unwrap();
    let woke = cli(&common, &env);
    hung.kill().unwrap();
    hung.wait().unwrap();
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    let said = format!("no CPU spent and no output - pid {}", hung.id());
    assert!(woke.stdout.contains(&said), "{}", woke.stdout);
}

// The command reads its own session's agents: one that is hung inside a tool call, past a bound of 0, wakes it.
// Asserts AGENT_STALL_REPORTED.silent_agent_woken.
// SLOW: it runs the whole command once over a repository's files, the one test that the session's transcript reaches the check
#[test]
fn the_command_wakes_over_an_agent_of_its_session_gone_silent() {
    let t = karo_gate_task_tree::told::repo("lane-watchdog-silent-live");
    let common = t.path().join(".git");
    lane(&common);
    let sid = "00000000-0000-4000-8000-000000000002";
    let project = t.path().join(".claude/projects/p");
    let agents = project.join(sid).join("subagents");
    std::fs::create_dir_all(&agents).unwrap();
    let launched = r#"{"toolUseResult": {"status": "async_launched", "agentId": "a1"}}"#;
    std::fs::write(project.join(format!("{sid}.jsonl")), launched).unwrap();
    let call = r#"{"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Bash", "input": {}}]}}"#;
    std::fs::write(agents.join("agent-a1.jsonl"), call).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_WATCHDOG_IDLE_S" | "LANE_WATCHDOG_SILENT_S" => {
            Some("0".to_owned())
        }
        "HOME" => Some(t.path().display().to_string()),
        "CLAUDE_CODE_SESSION_ID" => Some(sid.to_owned()),
        _ => None,
    };
    let _host = described::host(|_| {});
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    let said = "your agent a1 (\"no description\") has written nothing for 0 minutes - its last tool Bash has given no result";
    assert!(woke.stdout.contains(said), "{}", woke.stdout);
}

// The command reads the queues of page sessions: one with no runner, a minute old, wakes it.
// Asserts AGENT_STALL_REPORTED.page_queue_woken.
// SLOW: it runs the whole command once over a repository's files, the one test that the queues' folder reaches the check
#[test]
fn the_command_wakes_over_a_queue_of_page_sessions_gone() {
    let t = karo_gate_task_tree::told::repo("lane-watchdog-page-queue-live");
    let common = t.path().join(".git");
    lane(&common);
    let dir = common.join(karo_project::text("{folders.reading-runs}"));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("run-1.log");
    std::fs::write(&log, "started s1 p1.md\n").unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(90);
    let f = std::fs::File::options().write(true).open(&log).unwrap();
    f.set_modified(old).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_WATCHDOG_IDLE_S" => Some("0".to_owned()),
        _ => None,
    };
    let _host = described::host(|_| {});
    let init = crate::real::proc().join("1");
    std::fs::create_dir_all(&init).unwrap();
    std::fs::write(init.join("cmdline"), "init\0").unwrap();
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    assert!(woke.stdout.contains("run-1.log is GONE"), "{}", woke.stdout);
}

// The command names an orphaned hold with its report's STATE line, and a slow run of the tier with what its attempt log says.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_names_an_orphan_s_state_and_a_slow_run_s_log() {
    let t = karo_gate_task_tree::told::repo("lane-watchdog-live-readers");
    let common = t.path().join(".git");
    let held = karo_text::builder_pool::Tree {
        tree: t.path().join("b1"),
        feature: "477-x".to_owned(),
        tasks: vec!["T5".to_owned()],
        since: "2026-12-12T00:00:00Z".to_owned(),
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    let put = |rel: &str, text: &str| {
        let file = common.join(rel);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    put("karo-reports/477-T5.md", "STATE: built, not handed in\n");
    // the session's transcript, no agent running in it
    let sid = "00000000-0000-4000-8000-000000000001";
    let session = t.path().join(format!(".claude/projects/p/{sid}.jsonl"));
    std::fs::create_dir_all(session.parent().unwrap()).unwrap();
    std::fs::write(&session, "{}\n").unwrap();
    // the recorded tier lines, check-3485 the last one begun and never ended
    let tier: Vec<Value> = include_str!("../progress/fixtures/tier-2026-12-21.jsonl")
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .take_while(|l| !(l["event"] == "snapshot" && l["id"] == "check-3486"))
        .collect();
    for l in &tier {
        crate::log::append(
            &common,
            l["utc"].as_str().unwrap(),
            l["event"].as_str().unwrap(),
            l,
        )
        .unwrap();
    }
    let attempts = karo_text::names::lane_dir(&common).join(crate::ask::ATTEMPTS);
    std::fs::create_dir_all(&attempts).unwrap();
    std::fs::write(attempts.join("check-3485.log"), "a line\n").unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_WATCHDOG_IDLE_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        "CLAUDE_CODE_SESSION_ID" => Some(sid.to_owned()),
        _ => None,
    };
    let _host = described::host(|_| {});
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    for want in [
        "STATE: built, not handed in",
        "check-3485 has run",
        "check-3485.log",
    ] {
        assert!(woke.stdout.contains(want), "{want}: {}", woke.stdout);
    }
}

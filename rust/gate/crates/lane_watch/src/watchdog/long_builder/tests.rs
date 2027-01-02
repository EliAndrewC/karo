// A builder past the bound, or likely to pass it, is flagged once each time, and no other is.

use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

use karo_os::tempdir::TempDir;

use super::*;

fn at(t: &str) -> f64 {
    karo_os::iso::parse(&format!("2027-01-02T{t}Z")).unwrap()
}

// A clone's common directory and a `/proc`, and the lane's log's lines.
struct World {
    dir: TempDir,
    lines: Vec<String>,
}

impl World {
    fn new() -> Self {
        let dir = TempDir::new("watchdog-long-builder");
        let lane = karo_text::names::lane_dir(dir.path());
        std::fs::create_dir_all(lane.join("agents")).unwrap();
        let lines = Vec::new();
        Self { dir, lines }
    }

    fn log_of(task: &str, from: &str) -> String {
        let (task, from) = (task.replace(' ', "-"), from.replace(':', ""));
        format!("/old/agents/run-{task}-2027-01-02T{from}Z.log")
    }

    // A launch of `task`'s builder `pid`, its line in the log 40 minutes before its output's name says.
    fn launch(&mut self, task: &str, from: &str, pid: u32) {
        let early = super::super::stamp(at(from) - 2400.0);
        self.lines.push(
            json!({"utc": early, "event": "move", "move": RUN_DISPATCHED, "task": task, "pid": pid, "builder": "/k/b1",
                "marker": format!("run-{pid}"), "agent_log": Self::log_of(task, from)})
            .to_string(),
        );
    }

    fn end(&mut self, task: &str, from: &str, read: &str) -> PathBuf {
        let log = Self::log_of(task, from);
        let utc = format!("2027-01-02T{read}Z");
        let line =
            json!({"utc": utc, "event": "move", "move": RUN_ENDED, "task": task, "agent_log": log});
        self.lines.push(line.to_string());
        let lane = karo_text::names::lane_dir(self.dir.path());
        lane.join("agents").join(log.rsplit('/').next().unwrap())
    }

    fn alive(&self, pid: u32) {
        let at = self.dir.join("proc").join(pid.to_string());
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("stat"), format!("{pid} (claude) S 1")).unwrap();
        let env = format!("{}=run-{pid}\0", karo_lane_facts::agent::ENV);
        std::fs::write(at.join("environ"), env).unwrap();
    }

    fn found(&self, log: &[Value], now: &str) -> Vec<Finding> {
        let text = self.lines.join("\n") + "\n";
        std::fs::write(crate::log::path(self.dir.path()), text).unwrap();
        let proc = self.dir.join("proc");
        found((self.dir.path(), &proc), log, at(now))
    }
}

fn woken(found: &[Finding]) -> Value {
    json!({"event": "wake", "t": 1.0, "found": super::super::said(found)})
}

// Catches the case of 2026-12-05, a builder found by chance at 103 minutes, unsaid; one told at every check, one judged by the lane's early start, and one that is gone.
// Asserts COORDINATOR_KEPT_AWAKE.long_builder_said.
#[test]
fn a_builder_is_flagged_once_at_each_bound_of_its_own_time() {
    let mut w = World::new();
    assert_eq!(w.found(&[], "04:00:00"), []);
    w.launch("standalone S1", "02:00:00", 11);
    w.launch("standalone S2", "01:00:00", 12);
    w.alive(11);
    assert_eq!(w.found(&[], "03:29:00"), []);
    let first = w.found(&[], "03:43:00");
    assert_eq!((first.len(), first[0].kind), (1, KIND));
    for part in [
        "the builder of standalone S1 in /k/b1 has been at work far past the usual time - 103 minutes now, 0 in 0 builder(s) before it",
        "make slow-run RUN=run-standalone-S1-2027-01-02T020000Z prints",
    ] {
        assert!(first[0].line.contains(part), "{}", first[0].line);
    }
    let mut log = vec![woken(&first)];
    assert_eq!(w.found(&log, "04:59:00"), []);
    let second = w.found(&log, "05:00:00");
    assert_eq!(second.len(), 1);
    log.push(woken(&second));
    assert_eq!(w.found(&log, "05:01:00"), []);
    // it waits on no answer, and is counted apart from the runs of a check
    assert_eq!(flag::found(&log, at("07:00:00")), []);
    assert!(flag::tally(&log, true).starts_with("1 flag(s), 1 with no answer"));
    assert!(flag::tally(&log, false).starts_with("0 flag(s)"));
}

// Catches a task that took its bound already started again unsaid, its earlier builders counted by the runner's late reading of their ends, and
// one whose output is gone not counted at all.
// Asserts COORDINATOR_KEPT_AWAKE.long_builder_said.
#[test]
fn a_task_whose_builders_took_the_bound_is_said_as_the_next_starts() {
    let mut w = World::new();
    w.launch("standalone S1", "00:00:00", 1);
    let out = w.end("standalone S1", "00:00:00", "03:00:00");
    let wrote = std::fs::File::create(&out).unwrap();
    let to = UNIX_EPOCH + Duration::from_secs_f64(at("00:50:00"));
    wrote.set_modified(to).unwrap();
    w.launch("standalone S1", "03:00:00", 2);
    w.alive(2);
    assert_eq!(w.found(&[], "03:05:00"), []);
    w.launch("standalone S1", "01:00:00", 3);
    w.end("standalone S1", "01:00:00", "02:30:00");
    let got = w.found(&[], "03:05:00");
    let want = "is likely to be at work far past the usual time - 5 minutes now, 140 in 2 builder(s) before it";
    assert!(got[0].line.contains(want), "{}", got[0].line);
    let log = vec![woken(&got)];
    assert_eq!(w.found(&log, "04:29:00"), []);
    assert_eq!(w.found(&log, "04:30:00").len(), 1);
}

// Catches a batch's fix-up or a promotion's repair at work for hours unsaid, either said twice where a later red joined it, and a build half held
// to a fix's bound.
// Asserts COORDINATOR_KEPT_AWAKE.long_builder_said.
#[test]
fn a_repair_is_said_as_a_task_is_and_a_build_half_at_its_own_bound() {
    let mut w = World::new();
    let owed = |of: (&str, &str), marker: Option<&str>, pid: u32, log: &str| {
        let mut l = json!({"event": "owed", "moved": true, "repair": "r5", "pid": pid, "builder": "/k/b2",
            "agent_log": format!("/a/{log}-2027-01-02T020000Z.log")});
        l[of.0] = json!(of.1);
        l["agent"] = json!(marker);
        l.to_string()
    };
    w.lines.push(owed(("batch", "run-21"), None, 21, "lane-7"));
    let repair = owed(("id", "check-8"), Some("run-22"), 22, "check-8-r5");
    w.lines.extend([repair.clone(), repair]);
    w.launch("536 T1", "02:00:00", 23);
    let half = w.lines.pop().unwrap();
    let half = half.replacen(
        '{',
        r#"{"cmd":"make builder-brief T=T1 KIND=build-half","#,
        1,
    );
    w.lines.push(half);
    for pid in [21, 22, 23] {
        w.alive(pid);
    }
    let got = w.found(&[], "04:29:00");
    let works: Vec<bool> = ["repair r5 of run-21 in", "repair r5 of check-8 in"]
        .iter()
        .zip(&got)
        .map(|(want, f)| f.line.contains(want))
        .collect();
    assert_eq!((got.len(), works), (2, vec![true, true]));
    // `make run-stop` refuses such a builder, so its flag does not name it
    assert!(got
        .iter()
        .all(|f| f.line.contains("no command stops") && !f.line.contains("run-stop")));
    let late = w.found(&[woken(&got)], "04:31:00");
    assert_eq!(late.len(), 1);
    assert!(late[0].line.contains("make run-stop"));
    assert!(late[0].line.contains("536 T1 in /k/b1") && late[0].line.contains("end within 150"));
}

// Catches a start made up for a run whose name bears no time: it has none of its own, so its launch's line is taken.
// Asserts COORDINATOR_KEPT_AWAKE.long_builder_said.
#[test]
fn a_name_that_bears_no_time_gives_none() {
    for run in [
        "run",
        "run-standalone-S1-and-no-time-in-it",
        "2027-01-02T0é1825Z",
    ] {
        assert_eq!(begun(run), None, "{run}");
    }
}

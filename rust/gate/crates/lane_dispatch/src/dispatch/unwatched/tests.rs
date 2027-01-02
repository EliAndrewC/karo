// Processes nobody watches, their `/proc` files the fixture's: one that is to be ended is a process of the test's own, and any other a pid
// past the largest Linux gives, so that a signal goes to no other's process.

use std::path::Path;
use std::process::{Child, Command};

use karo_os::tempdir::TempDir;
use serde_json::Value;

use super::{kind, left, look, processes, sweep, STATE};

// A pid that no process can have: the largest is 4,194,304.
const NOBODY: u32 = 5_000_000;
// The fixture's machine started at this second, 2026-12-23T00:00:00Z.
const BOOT: u64 = 1_797_984_000;
const WAIT: &str = "tail -f /dev/null";

struct World {
    t: TempDir,
}

// What a process is shown as: its parent, its start in seconds since the boot, its processor seconds and its environment.
#[derive(Clone, Copy)]
struct Shown<'a> {
    parent: u32,
    start: u64,
    used: f64,
    env: &'a str,
}

const ORPHAN: Shown<'static> = Shown {
    parent: 1,
    start: 60,
    used: 0.0,
    env: "A=1\0CLAUDE_CODE_SESSION_ID=abc\0CLAUDE_PID=5999999\0",
};

impl World {
    fn new(tag: &str) -> Self {
        let t = TempDir::new(tag);
        std::fs::create_dir_all(t.join("common/karo-lane")).unwrap();
        std::fs::create_dir_all(t.join("proc/self")).unwrap();
        std::fs::write(t.join("proc/stat"), format!("cpu 1\nbtime {BOOT}\n")).unwrap();
        let w = Self { t };
        let init = Shown {
            parent: 0,
            start: 0,
            ..ORPHAN
        };
        w.show(1, init, "tini -- sleep");
        w
    }

    fn show(&self, pid: u32, p: Shown, cmd: &str) {
        let dir = self.t.join("proc").join(pid.to_string());
        std::fs::create_dir_all(&dir).unwrap();
        let put = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        self.stat(pid, p);
        // a megabyte of its own beside one shared
        put("statm", "900 512 256 0 0 0 0");
        // `\u{a0}` stands for a space within a word
        let words = cmd.replace(' ', "\0").replace('\u{a0}', " ");
        put("cmdline", &format!("{words}\0"));
        put("environ", p.env);
    }

    // Its time is spread over its own and its waited children's.
    fn stat(&self, pid: u32, p: Shown) {
        let (parent, start, quarter) = (p.parent, p.start * 100, p.used * 25.0);
        let file = self.t.join(format!("proc/{pid}/stat"));
        let text = format!("{pid} (a) b) S {parent} 1 1 0 -1 0 0 0 0 0 {quarter} {quarter} {quarter} {quarter} 20 0 1 0 {start} 0");
        std::fs::write(file, text).unwrap();
    }

    fn memory(&self, pid: u32, mb: u32) {
        let pages = mb * 256;
        std::fs::write(
            self.t.join(format!("proc/{pid}/statm")),
            format!("0 {pages} 0 0"),
        )
        .unwrap();
    }

    // A look at `minute` of the day.
    fn look(&self, minute: u64) -> Vec<Value> {
        let utc = karo_os::iso::utc(BOOT + minute * 60);
        look(true, &self.t.join("common"), &self.t.join("proc"), &utc)
    }

    // Looks at each of `minutes`, every one of `pids` shown as `cmd` with `share` of a core over each minute; the lines and when.
    fn run(
        &self,
        minutes: std::ops::RangeInclusive<u64>,
        pids: &[u32],
        (p, cmd): (Shown, &str),
        share: f64,
    ) -> Vec<(u64, Value)> {
        let mut out = Vec::new();
        for pid in pids {
            self.show(*pid, p, cmd);
        }
        // the look before is what the first minute is measured from
        for m in minutes.start() - 1..=*minutes.end() {
            for pid in pids {
                #[expect(clippy::cast_precision_loss, reason = "a few minutes")]
                let used = m as f64 * 60.0 * share;
                self.stat(*pid, Shown { used, ..p });
            }
            out.extend(self.look(m).into_iter().map(|l| (m, l)));
        }
        out
    }
}

fn line(v: &Value) -> &str {
    v["line"].as_str().unwrap()
}

// It ends by itself, and with no signal, where the look sends it none.
fn sleeper() -> Child {
    Command::new("sleep").arg("20").spawn().unwrap()
}

// The case of 2026-12-23: 42 waits of one form, each a small share of a core, their session gone. Two are the test's own processes.
// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch each judged by itself, where none is past the bar, and a wait that holds no work named and left to run.
// SLOW: the files of the case's 42 processes, which are its point
#[test]
fn many_small_waits_of_a_session_that_is_gone_are_told_as_one_and_ended() {
    use std::os::unix::process::ExitStatusExt as _;
    let w = World::new("unwatched-case");
    let mut own = [sleeper(), sleeper()];
    let pids: Vec<u32> = own
        .iter()
        .map(Child::id)
        .chain(NOBODY..NOBODY + 40)
        .collect();
    let said = w.run(10..=20, &pids, (ORPHAN, WAIT), 0.08);
    for c in &mut own {
        assert_eq!(c.wait().unwrap().signal(), Some(super::SIGTERM));
    }
    let [(20, one)] = &said[..] else {
        panic!("{said:?}")
    };
    let text = line(one);
    let held_2 = text.starts_with(
        "lane: nobody watches 42 `tail`: 3.4 cores and 42 MB for 10 minutes. The oldest, pid ",
    );
    assert!(held_2, "{text}");
    assert!(text.ends_with("19 minutes old, was started by session abc, which is gone: tail -f /dev/null. 42 held no work and had no session left: ended. Find what leaves them running, and file it."), "{text}");
    // it wakes the session: what left them may do it again
    assert!(one.get("info").is_none());
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch a process that ignores TERM left to run, and one that took a dead one's pid sent KILL.
#[test]
fn one_still_there_at_the_next_look_is_killed_and_another_of_its_pid_is_not() {
    use std::os::unix::process::ExitStatusExt as _;
    let w = World::new("unwatched-kill");
    let (mut deaf, mut other) = (sleeper(), sleeper());
    for (c, start) in [(&deaf, "60.00"), (&other, "61.00")] {
        w.show(c.id(), ORPHAN, WAIT);
        let file = w.t.join("common/karo-lane").join(STATE);
        let mut state: Value = std::fs::read_to_string(&file).map_or_else(
            |_| serde_json::json!({"asked": []}),
            |t| serde_json::from_str(&t).unwrap(),
        );
        let key = format!("{}:{BOOT}", c.id());
        let key = key.replace(
            &BOOT.to_string(),
            &format!(
                "{}{}",
                BOOT + start[..2].parse::<u64>().unwrap(),
                &start[2..]
            ),
        );
        state["asked"].as_array_mut().unwrap().push(key.into());
        std::fs::write(&file, state.to_string()).unwrap();
    }
    assert!(w.look(5).is_empty());
    assert_eq!(deaf.wait().unwrap().signal(), Some(super::SIGKILL));
    assert!(other.try_wait().unwrap().is_none());
    other.kill().unwrap();
    other.wait().unwrap();
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch a script's work ended, its line said at each look, and a fault that came back after an hour passed over.
#[test]
fn a_script_is_told_once_with_the_kill_and_left_to_run() {
    let w = World::new("unwatched-script");
    let script = (ORPHAN, "bash /tmp/x/all.7.sh 3");
    w.show(
        NOBODY + 1,
        Shown {
            parent: NOBODY,
            ..ORPHAN
        },
        "make x",
    );
    let said = w.run(10..=60, &[NOBODY], script, 0.6);
    let [(20, one)] = &said[..] else {
        panic!("{said:?}")
    };
    let text = line(one);
    let held = text.contains("nobody watches 1 `bash all.#.sh`: 0.6 cores");
    assert!(held, "{text}");
    let held_2 = text.ends_with("if nobody does, end it: kill 5000000 5000001");
    assert!(held_2, "{text}");
    assert!(one.get("info").is_none());
    // idle for over an hour and busy again
    assert!(w.look(125).is_empty());
    w.show(
        NOBODY,
        Shown {
            used: 9000.0,
            ..ORPHAN
        },
        script.1,
    );
    assert!(w.look(126).is_empty());
    w.show(
        NOBODY,
        Shown {
            used: 9600.0,
            ..ORPHAN
        },
        script.1,
    );
    assert_eq!(w.look(136).len(), 1);
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch a builder's own script told as soon as an orphan's, and a wait ended under a session that runs.
#[test]
fn what_a_live_session_started_is_told_later_and_never_ended() {
    let w = World::new("unwatched-live");
    let live = "claude --resume abc";
    w.show(NOBODY + 9, ORPHAN, live);
    let said = w.run(10..=45, &[NOBODY], (ORPHAN, WAIT), 0.9);
    let [(40, one)] = &said[..] else {
        panic!("{said:?}")
    };
    let held = line(one).contains("by session abc, which runs: tail");
    assert!(held, "{one}");
    assert!(line(one).ends_with("end it: kill 5000000"), "{one}");
    // by its process id, where its command line names no session
    let w = World::new("unwatched-live-pid");
    w.show(5_999_999, ORPHAN, "/h/claude/versions/2.1.354 -p");
    assert!(w.run(10..=35, &[NOBODY], (ORPHAN, WAIT), 0.9).is_empty());
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch a wait ended whose session nobody knows, and a group ended for one idle member of it.
#[test]
fn only_a_group_all_idle_and_of_a_known_session_is_ended() {
    let w = World::new("unwatched-mixed");
    let unknown = Shown { env: "", ..ORPHAN };
    w.show(
        NOBODY + 1,
        Shown {
            parent: NOBODY,
            ..ORPHAN
        },
        "grep x",
    );
    let first = w.run(10..=20, &[NOBODY], (ORPHAN, WAIT), 0.9);
    let held_2 = line(&first[0].1).ends_with("end it: kill 5000000 5000001");
    assert!(held_2, "{first:?}");
    let w = World::new("unwatched-unknown");
    let said = w.run(10..=20, &[NOBODY], (unknown, WAIT), 0.9);
    let held_3 = line(&said[0].1).contains("was started by no session known: tail");
    assert!(held_3, "{said:?}");
    // one more, of a session that is gone: that one alone is ended, which is news
    w.show(NOBODY + 2, ORPHAN, WAIT);
    let later = Shown {
        used: 21.0 * 54.0,
        ..unknown
    };
    w.show(NOBODY, later, WAIT);
    let next = w.look(21);
    let text = line(&next[0]);
    assert!(text.contains("1 held no work and had no session left: ended. Find what leaves them running, and file it. Look whether"), "{text}");
    assert!(next[0].get("info").is_none());
    // and a further one is only put down
    w.show(NOBODY + 3, ORPHAN, WAIT);
    let used = 22.0 * 54.0;
    w.show(NOBODY, Shown { used, ..unknown }, WAIT);
    assert_eq!(w.look(22)[0]["info"], true);
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch what runs on left unsaid because others of its kind were ended first.
#[test]
fn those_left_to_run_are_told_though_others_of_the_kind_were_ended_before() {
    let w = World::new("unwatched-left");
    let first = w.run(10..=20, &[NOBODY], (ORPHAN, WAIT), 0.9);
    assert_eq!(first[0].1["left"], 0);
    std::fs::remove_dir_all(w.t.join(format!("proc/{NOBODY}"))).unwrap();
    let unknown = Shown { env: "", ..ORPHAN };
    let next = w.run(22..=40, &[NOBODY + 1], (unknown, WAIT), 0.9);
    assert_eq!(next.len(), 1, "{next:?}");
    assert!(next[0].1.get("info").is_none() && line(&next[0].1).ends_with("kill 5000001"));
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch a check that spins for good passed over for its name, and one still within its time told.
#[test]
fn a_check_that_goes_on_without_its_call_is_passed_over_for_two_hours() {
    let w = World::new("unwatched-run");
    let run = "bash /k/scripts/gates/last-run/../last-run.sh builder-checks CRATE=x";
    let said = w.run(100..=140, &[NOBODY], (ORPHAN, run), 2.0);
    let [(132, one)] = &said[..] else {
        panic!("{said:?}")
    };
    assert!(line(one).contains("`bash last-run.sh`: 2.0 cores"), "{one}");
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch two runners each telling of the same processes, and neither looking where the factory's is stopped.
#[test]
fn of_two_projects_the_factory_s_runner_looks_while_it_lives() {
    let t = TempDir::new("unwatched-pair");
    let pair = karo_lane::pair::Pair {
        factory: t.join("f"),
        other: t.join("o"),
        name: "o".to_owned(),
    };
    let lock = crate::check_lock::lock_path(&pair.factory);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::create_dir_all(&pair.other).unwrap();
    assert!(!left(&pair.other, Some(&pair)) && !left(&pair.other, None));
    let _held = karo_os::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    std::fs::write(&lock, std::process::id().to_string()).unwrap();
    assert!(left(&pair.other, Some(&pair)) && !left(&pair.factory, Some(&pair)));
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch a large process that computes nothing passed over, and a long list of pids said whole.
#[test]
fn memory_alone_is_a_cost() {
    let w = World::new("unwatched-memory");
    let pids: Vec<u32> = (NOBODY..NOBODY + 14).collect();
    for p in &pids {
        // a parent that is not among the processes, as of one started from outside the container
        let outside = Shown {
            parent: 77,
            ..ORPHAN
        };
        w.show(*p, outside, "node /x/server.js");
        w.memory(*p, 80);
    }
    assert!((10..20).all(|m| w.look(m).is_empty()));
    let said = w.look(20);
    let text = line(&said[0]);
    let held = text.contains("14 `node server.js`: 0.0 cores and 1120 MB");
    assert!(held, "{text}");
    let held_2 = text.ends_with(" 5000011 (and 2 more of the kind)");
    assert!(held_2, "{text}");
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch the lane's runner, a hand-in, a page queue or a live session told as unwatched, each at two cores.
#[test]
fn what_stands_alone_by_design_or_holds_a_session_is_passed_over() {
    for cmd in [
        "/t/karo-gate lane --supervise check /k",
        "/t/karo-gate lane --work --tier check /k",
        "bash /k/scripts/gates/last-run/../last-run.sh builder-done T=S1",
        "/p/karo-pages page-session --work /k a b c d",
        "/t/karo-gate measure sampler run --common /k",
        "/h/.cache/karo-sccache/0.23.0/sccache",
        "claude -p --agent builder",
    ] {
        let w = World::new("unwatched-design");
        let held = w.run(10..=20, &[NOBODY], (ORPHAN, cmd), 2.0).is_empty();
        assert!(held, "{cmd}");
    }
    // a script above a session is that session's
    let w = World::new("unwatched-above");
    w.show(
        NOBODY + 1,
        Shown {
            parent: NOBODY,
            ..ORPHAN
        },
        "claude -p x",
    );
    assert!(w
        .run(10..=20, &[NOBODY], (ORPHAN, "bash q.sh"), 2.0)
        .is_empty());
    // the words in another order are another command
    let w = World::new("unwatched-order");
    assert_eq!(
        w.run(10..=20, &[NOBODY], (ORPHAN, "x watchdog lane"), 2.0)
            .len(),
        1
    );
}

// Asserts STALLED_SESSION_MARKED.unwatched_told.
// Would catch a builder's hours of work charged to one minute when it ends and leaves a child, and a dip read as no end of the span.
#[test]
fn a_process_newly_alone_is_charged_from_then_and_a_dip_begins_the_span_anew() {
    let w = World::new("unwatched-new");
    assert!(w.look(9).is_empty());
    let old = Shown {
        used: 9000.0,
        ..ORPHAN
    };
    w.show(NOBODY, old, "x");
    assert!((10..25).all(|m| w.look(m).is_empty()));
    let w = World::new("unwatched-dip");
    assert!(w.run(10..=18, &[NOBODY], (ORPHAN, "x"), 0.9).is_empty());
    assert!(w.look(19).is_empty());
    let said = w.run(21..=31, &[NOBODY], (ORPHAN, "x"), 0.9);
    assert_eq!(said[0].0, 30);
}

// Would catch copies that differ by a number told one by one, and every shell's command as one kind.
// Asserts STALLED_SESSION_MARKED.unwatched_told.
#[test]
fn a_kind_is_its_program_and_what_a_shell_runs() {
    let of = |cmd: &str| {
        let words: Vec<String> = cmd.split(' ').map(|w| w.replace('\u{a0}', " ")).collect();
        kind(&words)
    };
    assert_eq!(of("/usr/bin/tail --pid=77 -f /dev/null"), "tail");
    assert_eq!(of("python3 -I /a/look.py 4"), "python# look.py");
    assert_eq!(of("bash -s"), "bash");
    let call = "/bin/bash -c source\u{a0}/h/a.sh\u{a0}&&\u{a0}eval\u{a0}'until\u{a0}[\u{a0}-f\u{a0}/t/b12\u{a0}];\u{a0}do\u{a0}:;\u{a0}done'";
    assert_eq!(of(call), "bash until [ -f /t/b# ]; do :; done'");
}

// A process that ends as it is read, and a kernel's or a dead one with no command line.
#[test]
fn a_process_without_a_command_line_goes_by_its_name_and_one_that_is_gone_is_none() {
    let w = World::new("unwatched-read");
    w.show(NOBODY, ORPHAN, "x");
    std::fs::write(w.t.join(format!("proc/{NOBODY}/cmdline")), "").unwrap();
    std::fs::create_dir_all(w.t.join(format!("proc/{}", NOBODY + 1))).unwrap();
    let all = processes(&w.t.join("proc"));
    assert_eq!(all.keys().copied().collect::<Vec<_>>(), [1, NOBODY]);
    assert_eq!(all[&NOBODY].words, ["a) b"]);
}

// A test harness is no runner, so the sweep beside a runner's loop in a test reads and signals nothing.
#[test]
fn a_test_harness_looks_at_nothing() {
    let w = World::new("unwatched-harness");
    let common = w.t.join("common");
    sweep(&common, "2026-12-23T00:10:00Z");
    assert!(!Path::new(&common).join("karo-lane").join(STATE).exists());
}

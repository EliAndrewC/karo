// The verbs whose steps are told in the event log, a `Phase` line each (`karo_os::steps`): each step ends where the next begins, so the
// command has no second without a name, from the start of the make that ran it ([`asked_from`]). The verb's own code names a step with
// `karo_os::steps::at`, as `<command>:<step>`. The first, `<command>:start`, is what ran before this program: make's reading of its files
// and the launcher.
//
// EVERY OTHER COMMAND THAT A MAKE ASKED is told by one line, `run`, from its make's start to its end (S3102): with none, `make ttt` gave a
// command of a tenth of a second the minutes of whatever ran in the same call. A command that logs its own steps ([`OWN`]) writes none, nor
// does a program that a test or another program started: the seconds are the starter's.
// PROCESS: GATE_TIME_ATTRIBUTED.parts_with_total

use std::ffi::OsString;
use std::path::Path;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::steps;
use karo_gate_core::Reply;
use karo_os::steps::Ended;
use karo_text::env::Rooted;

// The words a command line opens with, and the command it is.
const WALKED: [(&[&str], &str); 7] = [
    (&["plan", "decide"], "decide"),
    (&["plan", "section"], "plan-section"),
    (&["measure", "task-time"], "task-time"),
    (&["measure", "pace", "starts"], "test-starts"),
    (&["measure", "split"], "split-count"),
    (&["task-add"], "task-add"),
    // a filing's own program asks the lane for it, and waits
    (&["lane-step", "task-add"], "task-add"),
];

// The make targets whose steps are told by their own code, and those that go on for hours beside the work.
const OWN: [&str; 7] = [
    "builder-checks",
    "builder-done",
    "crate-checks",
    "rust-test",
    "land",
    "lane",
    "watchdog",
];

// What stands between a make and the program its recipe asked: a shell, or what a shell runs a command by.
const SHELLS: [&str; 8] = [
    "sh", "bash", "dash", "make", "gmake", "timeout", "nice", "env",
];

fn command(args: &[OsString]) -> Option<&'static str> {
    let opens = |words: &&[&str]| {
        args.len() >= words.len() && words.iter().zip(args).all(|(w, a)| a.as_os_str() == *w)
    };
    let (_, name) = WALKED.iter().find(|(words, _)| opens(words))?;
    Some(name)
}

// `go`, the program's answer to `args`, its steps told where its verb is one of [`WALKED`].
pub(super) fn by_name(args: &[OsString], go: impl FnOnce() -> Reply) -> Reply {
    by_name_at((Path::new("/proc"), std::process::id()), args, go)
}

// [`by_name`] for the process `own` of `proc`.
fn by_name_at((proc, own): (&Path, u32), args: &[OsString], go: impl FnOnce() -> Reply) -> Reply {
    let Some(name) = command(args) else {
        let Some(make) = asked_by(proc, own) else {
            return go();
        };
        let began = karo_base::make::outermost(proc, own);
        let began = began.and_then(|p| steps::began_above(proc, own, p));
        let root = Rooted::process(karo_gate_tree::top());
        return run_of(&root, &make, began.unwrap_or_else(SystemTime::now), go);
    };
    let root = Rooted::process(karo_gate_tree::top());
    under(&root, proc, name, go)
}

// The make target whose recipe asked for the process `own` of `proc` itself, where that logs no steps of its own; none where another
// program stands between them.
fn asked_by(proc: &Path, own: u32) -> Option<String> {
    let make = karo_base::make::outermost(proc, own)?;
    if climbed(proc, own, make, |_| false) != make {
        return None;
    }
    let goal = karo_base::make::outermost_goal(proc, own)?;
    (!OWN.contains(&goal.as_str())).then_some(goal)
}

// The highest process above `own`, `make` at most, with nothing between them but shells and those that `ours` takes.
fn climbed(proc: &Path, own: u32, make: u32, ours: impl Fn(&Path) -> bool) -> u32 {
    let up = |at: u32| -> Option<u32> {
        let up = steps::above(proc, at)?;
        let dir = proc.join(u32::to_string(&up));
        let comm = std::fs::read_to_string(dir.join("comm")).ok()?;
        (SHELLS.contains(&comm.trim()) || ours(&dir)).then_some(up)
    };
    let mut at = own;
    while at != make {
        let Some(next) = up(at) else { break };
        at = next;
    }
    at
}

// The process whose start is the start of the command `name` that `own` answers: the outermost make, or, where another program asked
// for the command, the first process that program started for it. WHY: the coordinator's watchdog runs for hours under one make and
// files tasks meanwhile, and each filing was logged from that make's start, 46 hours in a week (537 T10).
// PROCESS: GATE_TIME_ATTRIBUTED.blocking_told_apart
fn asked_from(proc: &Path, own: u32, name: &str) -> u32 {
    let Some(make) = karo_base::make::outermost(proc, own) else {
        return own;
    };
    climbed(proc, own, make, |dir| {
        let line = std::fs::read(dir.join("cmdline")).unwrap_or_default();
        let words = line.split(|b| *b == 0).skip(1);
        let words: Vec<_> = words
            .map(|w| OsString::from(String::from_utf8_lossy(w).into_owned()))
            .collect();
        command(&words) == Some(name)
    })
}

// `go`, the whole of the command `make`, told by one line. It is held by nothing: one that a signal ends is told by its call alone.
fn run_of(root: &Rooted, make: &str, began: SystemTime, go: impl FnOnce() -> Reply) -> Reply {
    let done = go();
    steps::writer(root, "gate", make, serde_json::Map::new())(&Ended {
        step: "run".to_owned(),
        span: (began, SystemTime::now()),
        code: done.code,
        cut: false,
    });
    done
}

fn under(root: &Rooted, proc: &Path, name: &str, go: impl FnOnce() -> Reply) -> Reply {
    let own = std::process::id();
    let began = steps::began_above(proc, own, asked_from(proc, own, name));
    let began = began.unwrap_or_else(SystemTime::now);
    let make = karo_base::make::outermost_goal(proc, own).unwrap_or_default();
    let write = steps::writer(root, "gate", &make, serde_json::Map::new());
    let first = format!("{name}:start");
    let go = || {
        karo_os::steps::at(&format!("{name}:read"));
        go()
    };
    karo_os::steps::walk((&first, began), write, go, |r| r.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    // Would catch a command of the list told by no step, and another command's steps written.
    #[test]
    fn the_commands_of_the_list_are_told_and_no_other() {
        let of = |l: &str| command(&l.split(' ').map(OsString::from).collect::<Vec<_>>());
        assert_eq!(of("plan decide 477 T01"), Some("decide"));
        assert_eq!(of("measure split"), Some("split-count"));
        assert_eq!(of("task-add 477"), Some("task-add"));
        assert_eq!(of("lane-step task-add /tmp/x"), Some("task-add"));
        assert_eq!(of("measure task-time --root ."), Some("task-time"));
        assert_eq!(of("measure pace starts"), Some("test-starts"));
        assert_eq!(of("measure pace report"), None);
        assert_eq!(of("plan"), None);
        assert_eq!(of("plan section"), Some("plan-section"));
        let done = by_name(&[OsString::from("find")], || Reply {
            stdout: "found".to_owned(),
            stderr: String::new(),
            code: 0,
        });
        assert_eq!(done.stdout, "found");
    }

    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    // Would catch a command whose start, a step of its code or its last step with its code goes unwritten.
    #[test]
    fn a_command_s_steps_are_written_from_its_start_to_its_end() {
        let dir = karo_os::tempdir::TempDir::new("walked");
        let events = dir.join("events");
        std::fs::create_dir_all(&events).unwrap();
        let root = Rooted::with(dir.path(), &[("KARO_EVENTS_DIR", events.to_str().unwrap())]);
        let done = under(&root, Path::new("/proc"), "decide", || {
            karo_os::steps::at("decide:lint");
            Reply {
                stdout: String::new(),
                stderr: String::new(),
                code: 2,
            }
        });
        assert_eq!(done.code, 2);
        let rows = written(&events);
        assert!(rows.iter().all(|r| r["cpu"].is_f64()), "{rows:?}");
        let told: Vec<_> = rows
            .iter()
            .map(|r| (r["step"].as_str().unwrap(), r["code"].as_i64().unwrap()))
            .collect();
        assert_eq!(
            told,
            [("decide:start", 0), ("decide:read", 0), ("decide:lint", 2)]
        );
    }

    fn written(events: &Path) -> Vec<serde_json::Value> {
        let mut files = std::fs::read_dir(events).unwrap().flatten();
        let file = files.find(|e| e.path().is_file()).unwrap();
        let text = std::fs::read_to_string(file.path()).unwrap();
        let rows = text.lines().map(|l| serde_json::from_str(l).unwrap());
        rows.collect()
    }

    // A process of a made-up `/proc`, under the parent `up`.
    fn process(proc: &Path, pid: u32, up: u32, words: &str) {
        let at = proc.join(pid.to_string());
        std::fs::create_dir_all(&at).unwrap();
        let comm = words.split(' ').next().unwrap();
        std::fs::write(at.join("comm"), format!("{comm}\n")).unwrap();
        std::fs::write(at.join("stat"), format!("{pid} ({comm}) S {up} 0 0")).unwrap();
        std::fs::write(at.join("cmdline"), words.replace(' ', "\0") + "\0").unwrap();
    }

    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    // Would catch a command told under a test that started it, one whose own code logs its steps told twice, and one with no make told.
    #[test]
    fn a_command_is_told_by_the_make_that_asked_it_alone() {
        let dir = karo_os::tempdir::TempDir::new("walked-asked");
        let of = |make: &str, between: &str| {
            process(dir.path(), 10, 1, make);
            process(dir.path(), 11, 10, between);
            process(dir.path(), 12, 11, "karo-gate x");
            asked_by(dir.path(), 12)
        };
        assert_eq!(of("make how-sure", "bash -c x").unwrap(), "how-sure");
        assert_eq!(of("make how-sure", "tests-0f3a --exact"), None);
        assert_eq!(of("make rust-test", "bash -c x"), None);
        assert_eq!(of("make watchdog", "bash -c x"), None);
        assert_eq!(of("bash x", "bash -c x"), None);
    }

    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    // Would catch a filing of the watchdog's counted from the watchdog's start, and a command of a make's own, or the task program's
    // question to the lane, counted from later than its first process.
    #[test]
    fn a_command_another_program_asked_begins_where_it_was_asked() {
        let dir = karo_os::tempdir::TempDir::new("walked-from");
        let of = |chain: &[&str]| {
            for (words, pid) in chain.iter().zip(10..) {
                process(dir.path(), pid, if pid == 10 { 1 } else { pid - 1 }, words);
            }
            let own = 9 + u32::try_from(chain.len()).unwrap();
            asked_from(dir.path(), own, "task-add")
        };
        let (task, lane) = (
            "karo-gate-task task-add",
            "karo-gate-lane lane-step task-add /x",
        );
        assert_eq!(of(&["make watchdog", "karo-gate-lane watchdog", task]), 12);
        assert_eq!(
            of(&[
                "make watchdog",
                "karo-gate-lane watchdog",
                "bash x",
                task,
                lane
            ]),
            12
        );
        assert_eq!(of(&["make task-add", "bash x", task, lane]), 10);
        assert_eq!(of(&["bash x", task]), 11);
    }

    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    // Would catch a command with no line, or one that says another command, start or exit.
    #[test]
    fn a_command_with_no_steps_is_told_by_one_line() {
        let dir = karo_os::tempdir::TempDir::new("walked-run");
        let events = dir.join("events");
        std::fs::create_dir_all(&events).unwrap();
        let root = Rooted::with(dir.path(), &[("KARO_EVENTS_DIR", events.to_str().unwrap())]);
        let began = SystemTime::now() - std::time::Duration::from_secs(3);
        let done = run_of(&root, "how-sure", began, || Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 1,
        });
        assert_eq!(done.code, 1);
        let rows = written(&events);
        let [row] = &rows[..] else { panic!("{rows:?}") };
        let told = [&row["make"], &row["step"], &row["code"]].map(ToString::to_string);
        assert_eq!(told, ["\"how-sure\"", "\"run\"", "1"]);
        assert!(row["t1"].as_str() > row["t0"].as_str());
    }

    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    // Would catch a command with no steps of its own, asked by a make, that no line tells.
    #[test]
    fn a_command_not_walked_is_told_by_the_make_above_it() {
        let dir = karo_os::tempdir::TempDir::new("walked-named");
        let events = dir.join("events");
        std::fs::create_dir_all(&events).unwrap();
        karo_text::env::set("KARO_EVENTS_DIR", &events);
        process(dir.path(), 10, 1, "make how-sure");
        process(dir.path(), 11, 10, "bash -c x");
        process(dir.path(), 12, 11, "karo-gate x");
        let done = by_name_at((dir.path(), 12), &[OsString::from("find")], || Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 3,
        });
        assert_eq!(done.code, 3);
        assert_eq!(written(&events)[0]["make"], "how-sure");
    }
}

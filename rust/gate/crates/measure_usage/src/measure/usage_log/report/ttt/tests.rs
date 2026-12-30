// The report of time, turns and tokens, over a made-up task whose every second is placed by hand.

use karo_gate_core::ci::fixtures::{git_at as git, held, put as put_in};
use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::super::read::{Call, Turn};
use super::super::super::tests::{brief_at, put, result, said, turn_at, NOW};
use super::super::super::FILE;
use super::super::tests::line_of;
use super::names::{name, waits};
use super::*;
use crate::measure::shared::samples;
use steps::Step;

// The builder's first second.
const T0: u64 = NOW - 3000;
const HOUR_S: u64 = 3600;

fn bash(id: &str, command: &str) -> (String, String, Value) {
    (
        id.to_owned(),
        "Bash".to_owned(),
        json!({"command": command}),
    )
}

// The turn `id` at `at` with its calls.
fn turn(at: u64, id: &str, calls: &[(String, String, Value)]) -> String {
    let calls: Vec<(&str, &str, Value)> = calls
        .iter()
        .map(|(i, t, v)| (&**i, &**t, v.clone()))
        .collect();
    turn_at((T0 + at, id), (1, 0, 0, 1), &calls)
}

fn got(at: u64, id: &str, text: &str) -> String {
    result(T0 + at, id, text, false)
}

// A `Phase` line of the session `sid`: the step from `t0` to `t1`, what else it holds in `more`.
fn phase(sid: &str, (t0, t1): (u64, u64), (make, step): (&str, &str), more: Value) -> String {
    let mut row = json!({"ev": "Phase", "src": "rust", "sid": sid, "step": step, "make": make, "clone": "/t/b2",
        "t0": utc(T0 + t0), "t1": utc(T0 + t1), "t": utc(T0 + t1), "code": 0});
    for (k, v) in more.as_object().unwrap() {
        row[k] = v.clone();
    }
    row.to_string()
}

fn unit(name: &str) -> Value {
    json!({"crate": name, "kind": "lib", "unit": "u", "content": name})
}

// THE KNOWN CASE, 150 s: what each second was is said beside it.
fn known_case() -> String {
    let edit = json!({"file_path": "/karo/b/rust/gate/src/a.rs"});
    [
        brief_at(T0, "494", "T1"),
        // 0-5 deciding, 5-10 reading
        turn(5, "a", &[bash("c1", "ls docs")]),
        got(10, "c1", "deep/one_file.md\n"),
        // 10-12 deciding, 12-15 reading: a file that the answer before first named
        turn(12, "b", &[bash("c2", "cat deep/one_file.md")]),
        got(15, "c2", "words"),
        // 15-17 deciding, 17-18 reading: nothing of the answer before
        turn(
            17,
            "c",
            &[(
                "c3".to_owned(),
                "Read".to_owned(),
                json!({"file_path": "/b/other.md"}),
            )],
        ),
        got(18, "c3", "words"),
        // 18-40 writing, 40-41 saving
        turn(40, "d", &[("c4".to_owned(), "Edit".to_owned(), edit)]),
        got(41, "c4", "ok"),
        // 41-45 writing, 45-105 an edit and its check in one command
        turn(
            45,
            "e",
            &[bash(
                "c5",
                "cat > src/b.rs <<'E'\nmake static\nE\nmake rust-test CRATE=x",
            )],
        ),
        got(105, "c5", "summary: 12 ran, 3 filtered out"),
        // 105-108 writing the command, 108-128 a red check
        turn(108, "f", &[bash("c6", "make builder-checks CRATE=x")]),
        result(
            T0 + 128,
            "c6",
            "Exit code 2\nbuilding\nFAILED: one test",
            true,
        ),
        // 128-130, 130-132 a check that ran nothing
        turn(130, "g", &[bash("c7", "make builder-checks CRATE=x")]),
        got(132, "c7", "builder-checks: kept output, already green"),
        // 132-134, 134-140 the hand-in, cut off
        turn(
            134,
            "h",
            &[bash(
                "c8",
                "timeout 170 make builder-done T=T1 F=494 MSG=\"x\"",
            )],
        ),
        got(
            140,
            "c8",
            "last-run: this call was stopped, its check goes on",
        ),
        // 140-150 the final message
        turn(150, "i", &[]),
    ]
    .join("\n")
}

fn steps_of_it() -> String {
    let (test, checks, done) = ("rust-test", "builder-checks", "builder-done");
    let one = |span, make: &str, step: &str, run: u64| {
        phase("s1", span, (make, step), json!({"run": run}))
    };
    let build = |span, make: &str, run: u64, compiled: u64, units: &[&str]| {
        let units: Vec<Value> = units.iter().map(|u| unit(u)).collect();
        phase(
            "s1",
            span,
            (make, "build"),
            json!({"run": run, "compiled": compiled, "units": units}),
        )
    };
    [
        // another builder compiled `far` before
        phase(
            "s9",
            (1, 2),
            (test, "build"),
            json!({"run": 90, "compiled": 1, "units": [unit("far")]}),
        ),
        // 45-47 no step, 47-48, 48-50 no step, 50-55 a slot, 55-60 the cache, 60-90 compiling, 90-92 the cache, 92-100 tests, 100-103, 103-105 none
        one((47, 48), test, "run-start", 1),
        one((50, 55), test, "slot-wait", 1),
        phase(
            "s1",
            (55, 100),
            (test, "shared-build"),
            json!({"run": 1, "hits": 1}),
        ),
        build((60, 90), test, 1, 3, &["near", "mid"]),
        one((92, 100), test, "test", 1),
        one((100, 103), test, "run-keep", 1),
        // another run's, beside; its end names no step
        one((60, 62), checks, "format", 2),
        one((40, 100), test, "end", 1),
        // 110-112 formatting, with 111-114 a second step beside it; 115-125 compiling again, and what another had made
        one((110, 112), checks, "format", 3),
        one((111, 114), checks, "unwired", 3),
        build((115, 125), checks, 3, 2, &["near", "far"]),
        // a step no list names
        one((130, 132), checks, "odd:part", 4),
        one((134, 137), done, "base", 5),
        one((137, 140), done, "commit", 5),
        // it went on past its call, beside the last words
        one((148, 150), done, "lane-start", 5),
        "not a line".to_owned(),
    ]
    .join("\n")
}

struct World {
    dir: TempDir,
}

impl World {
    // A repository where `ticked` were ticked off an hour or less before NOW, the usage log's lines and nothing else.
    fn new(ticked: &[&str], log: &[Value]) -> Self {
        let w = Self {
            dir: TempDir::new("ttt"),
        };
        let root = w.dir.join("root");
        std::fs::create_dir_all(&root).unwrap();
        held(&root, &["-b", "develop"]);
        for (at, mark) in [(NOW - 90_000, " "), (NOW - 600, "x")] {
            let boxes: Vec<String> = ticked
                .iter()
                .map(|t| format!("- [{mark}] {t} a task\n"))
                .collect();
            put_in(
                &root,
                "specs/open/features/494-lane/tasks.md",
                &boxes.concat(),
            );
            git(&root, &utc(at), &["add", "-A"]);
            git(&root, &utc(at), &["commit", "-q", "-m", "x"]);
        }
        let log: Vec<String> = log.iter().map(|l| format!("{l}\n")).collect();
        put(&w.common().join(FILE), &log.concat());
        w
    }

    fn common(&self) -> PathBuf {
        self.dir.join("root/.git")
    }

    fn transcript(&self, name: &str, text: &str) {
        put(
            &self.dir.join("home/.claude/projects/-karo-b2").join(name),
            text,
        );
    }

    fn ask(&self, args: &[&str], sizes: Sizes) -> Reply {
        let root = self.dir.join("root").display().to_string();
        let args: Vec<String> = [&["--root", &root], args]
            .concat()
            .iter()
            .map(|a| (*a).to_owned())
            .collect();
        cli(&args, NOW, &self.dir.join("home"), sizes)
    }
}

fn no_sizes(
    _: &Path,
    _: &str,
    tasks: &[(String, Vec<String>)],
) -> Result<Vec<Option<[usize; 4]>>, String> {
    Ok(vec![None; tasks.len()])
}

// The days that tell what a point of the week went with: 3 million weighted tokens.
fn a_day() -> Vec<Value> {
    let read = |ago: u64, percent: u64| {
        json!({"utc": utc(NOW - ago * HOUR_S), "read": utc(NOW - ago * HOUR_S), "percent": percent,
            "resets": utc(NOW + 48 * HOUR_S), "account": {"name": "Eli"}})
    };
    let start = NOW - 38 * HOUR_S;
    let hour = json!({"hour": utc(start), "utc": utc(start + HOUR_S),
        "sources": {"builders": {"claude-opus-5-5": {"turns": 1, "fresh": 60_000_000}}}});
    vec![read(39, 20), hour, read(37, 40)]
}

fn known() -> World {
    let mut log = a_day();
    // 150 s that held it up, and a longer task with no transcript
    log.push(line_of(NOW - 700, "494", &["T1"], 3.5, 1_500_000));
    log.push(line_of(NOW - 700, "494", &["T2"], 10.0, 3_000_000));
    let w = World::new(&["T1", "T2", "T3"], &log);
    w.transcript("s1.jsonl", &known_case());
    // the reviewer it started: from 110 to 120
    let reviewer = [said(T0 + 110, "Judge it."), turn(120, "r", &[])].join("\n");
    w.transcript("s1/subagents/agent-r.jsonl", &reviewer);
    w.transcript(
        "s1/subagents/agent-r.meta.json",
        "{\"agentType\": \"plan-review\"}",
    );
    put(&w.common().join("karo-events/494.jsonl"), &steps_of_it());
    let sample = |at: u64, load: f64| {
        json!({"utc": utc(T0 + at), "load1": load, "cores": 22, "cur": 10e9, "cpu_ghz": 1.5,
            "host": {"cpu_some": [30.0], "io_full": [0.5]}})
    };
    let samples = [
        sample(10, 10.0),
        sample(30, 20.0),
        json!({"utc": utc(T0 + 60)}),
    ]
    .map(|s| format!("{s}\n"));
    // one from long before is in no figure
    let old = json!({"utc": utc(NOW - 200_000), "load1": 900.0});
    put(
        &w.common().join(samples::DIR).join(samples::FILE),
        &format!("no\n{old}\n{}", samples.concat()),
    );
    w
}

fn some_sizes(
    _: &Path,
    _: &str,
    tasks: &[(String, Vec<String>)],
) -> Result<Vec<Option<[usize; 4]>>, String> {
    Ok(tasks
        .iter()
        .map(|t| (t.1 == ["T1"]).then_some([2, 30, 40, 5]))
        .collect())
}

// What a report says of one task: from its heading to the next.
fn section<'a>(text: &'a str, name: &str) -> &'a str {
    let from = text.find(name).unwrap();
    let rest = &text[from..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

// Catches a second told twice or lost, a row called other, a compile taken for reading, a crate fetched told as compiled, a gap with no place,
// a step of another run added to the one it ran beside, and a turn or a step that could go with others not told.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_task_is_told_from_start_to_end_with_every_second_in_its_place() {
    let got = known().ask(&["--full"], &some_sizes);
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    let machine = "processor wait 30%; memory 10.0 GB; disk wait 0.5%; 1.5 GHz";
    let want = format!(
        "\
494 T1 (2 crates changed; 30 lines of code, 40 of tests, 5 other)

5 turns, 3.00 million tokens, 1.00 points; 2 compiles, 4 crates compiled and 1 fetched ready-made from the shared cache, 1 test run.
The machine: load 15 on 22 cores, memory 10.0 GB, something waiting for the processor 30% of the time, everything waiting for the disk 0.5%, clock 1.5 GHz.

* **18.0 s: reading the task and the code** (3 turns; load 15; {machine})
  * 9.0 s: deciding what to read
  * 9.0 s: reading and searching
* **27.0 s: writing the change** (1 turn; load 15; {machine})
  * 22.0 s: writing a.rs
  * 4.0 s: writing the edits
  * 1.0 s: saving the edits
* **1 min 0 s: check run 1** (1 turn; load 20; {machine})
  * 30.0 s: compiling
  * 8.0 s: running the tests
  * 7.0 s: getting the shared cache ready, and its bookkeeping after
  * 5.0 s: waiting for a compile slot
  * 3.0 s: keeping its output for that
  * 2.0 s: not logged: between \"asking whether this very command was already answered on this code\" and \"waiting for a compile slot\"
  * 2.0 s: not logged: the edits saved and `make` starting, before \"asking whether this very command was already answered on this code\"
  * 3.0 s, together: asking whether this very command was already answered on this code; 1 short gap between them that no step logs
  * at the same time, 2.0 s: formatting
  * `make rust-test`: 12 tests ran
* **23.0 s: check run 2** (1 turn)
  * 10.0 s: compiling
  * 3.0 s: not logged: the end, after \"compiling\"
  * 3.0 s: writing the check's command
  * 2.0 s: formatting
  * 2.0 s: looking for files no module names
  * 2.0 s: not logged: `make` starting, before \"formatting\"
  * 1.0 s: 1 short gap between them that no step logs
  * at the same time, 1.0 s: looking for files no module names
  * at the same time, 10.0 s: the agent `plan-review`, 1 turn in all
  * `make builder-checks` came back red after 20.0 s: FAILED: one test
* **4.0 s: check run 3** (1 turn)
  * 2.0 s: `make builder-checks`, its step `part`
  * 2.0 s: writing the check's command
  * `make builder-checks`: no test ran: builder-checks: kept output, already green
* **8.0 s: handing in** (1 turn)
  * 3.0 s: committing
  * 3.0 s: copying the work onto staging's newest code, uncommitted
  * 2.0 s: writing the hand-in's command and its commit message
  * `make builder-done` was cut off at its time limit after 6.0 s; its check went on
* **10.0 s: the report and the final message** (0 turns)
  * 10.0 s: writing the report and the final message
  * at the same time, 2.0 s: starting the lane's runner
* **Turns that could have gone with the one before, in one command** (by rule: they use nothing its answer first showed): 2 of 7: turn 3 \
(`/b/other.md`); turn 5 (`cat > src/b.rs <<'E' make rust-test CRATE=x`). The others waited for: a name that the turn before first showed \
(turn 2); the end of `make builder-checks` (turn 8); the end of `make rust-test` (turn 6); the refusal or red of `make builder-checks` \
(turn 7); what it had read (turn 4).
* **Steps that ran alone and could run beside others**: formatting, 1.0 s, waits for nothing; looking for files no module names, 2.0 s, \
waits for nothing. The others must wait, for a compile slot: compiling; "
    );
    let told = section(&got.stdout, "494 T1 (2");
    assert!(told.starts_with(&want), "{told}");
    assert!(told.ends_with(
        "Not known what they wait for: `make builder-checks`, its step `part`, 2.0 s.\n"
    ));
    assert!(!told.contains("other categor") && !told.contains(": other"));
    // of 150 s, 6 in the first check and 6 in the second
    assert!(got.stdout.ends_with(
        "\nIn no logged step: 8.0% of the told tasks' time, each told above by where it lies.\n"
    ));
}

// Catches a rank taken over other tasks than the report beside it, a needless row lost, and a task with no transcript told as one that
// compiled nothing.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_table_ranks_each_row_by_itself_and_names_what_it_lacks() {
    let w = known();
    let got = w.ask(&[], &some_sizes).stdout;
    for want in [
        "# TTT: the time, turns and tokens of the 3 tasks finished 2026-12-18T14:00:00Z to 2026-12-19T14:00:00Z\n",
        "in no figure below (`make usage-fill`): 494 T3.\n",
        "are of the tasks whose builder's transcript is found, 1 of 2.\n",
        "| time | 2 min 30 s | 2 min 30 s | 9 min 0 s | 9 min 0 s |\n",
        "| tokens, millions | 3.00 | 3.00 | 6.00 | 6.00 |\n| points of the week | 1.00 | 1.00 | 2.00 | 2.00 |\n| compiles | 2 | 2 | 2 | 2 |\n",
        "| crates compiled, a crate twice counted twice | 4 | 4 | 4 | 4 |\n| crates fetched ready-made from the shared cache | 1 | 1 | 1 | 1 |\n",
        "| handing in | 8.0 s | 8.0 s | 8.0 s | 8.0 s |\n| reading and writing code | 45.0 s | 45.0 s | 45.0 s | 45.0 s |\n",
        "| lines of code | 30 | 30 | 30 | 30 |\n| lines of tests | 40 | 40 | 40 | 40 |\n| other lines | 5 | 5 | 5 | 5 |\n",
        "| NEEDLESS: crates compiled again by the same task, unchanged | 1 | 1 | 1 | 1 |\n| NEEDLESS: crates another builder had",
        "## 2 min 30 s: 10th percentile, median, 494 T1",
        "## 9 min 0 s: 90th percentile, and the slowest, 494 T2 (its commits not found)\n\n5 turns, 6.00 million tokens, 2.00 points.\n\n\
         No transcript of its builder is found, so it cannot be told.\n",
    ] {
        assert!(got.contains(want), "{want}\n{got}");
    }
    // no build in the logs: no needless row
    put(&w.common().join("karo-events/494.jsonl"), "");
    let got = w.ask(&[], &some_sizes).stdout;
    assert!(got.contains("| compiles | 0 | 0 | 0 | 0 |\n") && !got.contains("NEEDLESS"));
}

// Two builders of one task, the second 68 s after the first, over commands of every kind.
fn two_builders() -> World {
    let log = [
        line_of(NOW - 700, "494", &["T4"], 60.0, 1_000_000),
        line_of(NOW - 700, "494", &["T5"], 90.0, 1),
    ];
    let w = World::new(&["T4", "T5"], &log);
    let edit = |id: &str, path: &str| {
        (
            id.to_owned(),
            "Write".to_owned(),
            json!({"file_path": path}),
        )
    };
    let first = [
        brief_at(T0, "494", "T4"),
        // two calls of one message, 10-20 and 10-12
        turn(
            10,
            "a",
            &[
                bash("d1", "python3 /tmp/x.py"),
                ("d2".to_owned(), "Agent".to_owned(), json!({})),
            ],
        ),
        got(12, "d2", "sent"),
        got(20, "d1", "done"),
        turn(30, "b", &[bash("d3", "make task-add F=x TITLE=\"t\"")]),
        got(32, "d3", "filed"),
    ];
    w.transcript("s4.jsonl", &first.join("\n"));
    let second = [
        brief_at(T0 + 100, "494", "T4"),
        turn(110, "c", &[edit("e1", "/t/b2/docs/a.md")]),
        got(110, "e1", "ok"),
        // no time between the two: the edit is told inside the stretch before it
        turn(110, "d", &[edit("e2", "/t/b2/src/a.rs")]),
        got(110, "e2", "ok"),
        turn(120, "e", &[bash("e3", "sleep 5")]),
        got(125, "e3", ""),
        turn(130, "f", &[bash("e4", "make wait-reply FORM=plan-review")]),
        got(140, "e4", "CLEAR"),
        // three checks: one with no answer kept, one whose tests are not counted, one that says nothing
        turn(142, "g", &[bash("e5", "make quick")]),
        turn(150, "h", &[bash("e6", "make static")]),
        got(160, "e6", "fine"),
        turn(162, "i", &[bash("e7", "make hooks-test")]),
        got(164, "e7", "fine"),
        turn(166, "j", &[edit("e8", "/karo/.git/karo-reports/x.md")]),
        got(167, "e8", "ok"),
        turn(
            170,
            "k",
            &[bash(
                "e9",
                "cat > /karo/.git/karo-reports/x.md <<'E'\nx\nE\nmake builder-done T=T4 F=494",
            )],
        ),
        got(180, "e9", "builder-done: x"),
    ];
    w.transcript("s5.jsonl", &second.join("\n"));
    let test = phase("s5", (152, 158), ("static", "test"), json!({}));
    put(&w.common().join("karo-events/494.jsonl"), &test);
    w
}

// Catches a task that two builders worked told as one, a clock that does not fit the log's with no word of it, and a check whose tests
// are guessed.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn each_builder_of_a_task_is_told_and_what_is_not_known_is_said() {
    let got = two_builders().ask(&["--full"], &no_sizes).stdout;
    let told = section(&got, "494 T4 (its commits not found)");
    for want in [
        "Its builders' own clocks, told below, come to 1 min 52 s: the usage log leaves out the time it lay idle.\nThe machine: no sample of it was kept.\n",
        "\nBuilder 1, 32.0 s:\n\n* **20.0 s: the plan review** (1 turn)\n  * 10.0 s: running `python3 /tmp/x.py` beside starting the reviewer\n  * 10.0 s: writing to the reviewer, and reading its answer\n",
        "* **12.0 s: filing other tasks** (1 turn)\n  * 10.0 s: writing the titles of the tasks it files\n  * 2.0 s: `make task-add`, which logs no step\n",
        "\nBuilder 2, 1 min 20 s, 1 min 8 s after the one before ended:\n\n* **10.0 s: writing up the change** (0 turns)\n  * 10.0 s: writing a.md\n",
        "* **15.0 s: only waiting** (3 turns)\n  * 10.0 s: deciding to wait\n  * 5.0 s: sleeping till something else ended\n",
        "  * 10.0 s: waiting for the plan review\n",
        "  * `make static`: tests ran; the output does not say how many\n",
        "  * `make hooks-test`: no test ran, and the output does not say why\n",
        "  * 2.0 s: writing the report and the final message\n  * 1.0 s: saving the edits\n",
        "  * 3.0 s: writing the final report and the hand-in's command\n",
        "(by rule: they use nothing its answer first showed): 0 of 1: none. The others waited for: the end of the command before (turn 2).\n",
    ] {
        assert!(told.contains(want), "{want}\n{told}");
    }
    assert!(!told.contains("`make quick`:"), "{told}");
}

// Catches a stretch of time that holds no task, or that runs backward, answered with a table of nothing; and a failure told as a report.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn what_cannot_be_told_is_said_with_its_reason() {
    let w = World::new(&["T1"], &[]);
    let got = w.ask(&[], &no_sizes);
    assert!(
        got.code == 0
            && got
                .stdout
                .ends_with("(`make usage-fill`): 494 T1.\n\nNo task to tell.\n")
    );
    let (now, early) = (utc(NOW), utc(NOW - 9000));
    for (args, code, why) in [
        (&["--nope"][..], 2, "usage: karo-gate measure ttt "),
        (&["--since", "xh"], 1, "<N>h or an ISO time"),
        (&["--since", "soon"], 1, "Invalid isoformat"),
        (&["--until", "soon"], 1, "Invalid isoformat"),
        (
            &["--since", &now, "--until", &early],
            1,
            "is not before its end",
        ),
    ] {
        let got = w.ask(args, &no_sizes);
        assert_eq!((got.code, got.stdout.as_str()), (code, ""), "{args:?}");
        assert!(got.stderr.contains(why), "{}", got.stderr);
    }
    let got = known().ask(&[], &|_, _, _| Err("no git".to_owned()));
    assert_eq!((got.code, got.stderr.as_str()), (1, "ttt: no git\n"));
}

fn call(tool: &str, command: &str) -> Call {
    Call {
        tool: tool.to_owned(),
        command: command.to_owned(),
        ..Call::default()
    }
}

// Catches a command taken for another's work: a target named in a text it hands over, a check taken for a read.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn what_a_call_was_for_is_read_from_its_command() {
    for (tool, command, want) in [
        ("Bash", "timeout 170 make builder-done T=S1", Kind::HandIn),
        ("Bash", "cd /b && make -s rust-test CRATE=x", Kind::Check),
        ("Bash", "make decide T=S1", Kind::Plan),
        ("Bash", "sed -i s/a/b/ src/a.rs", Kind::Write),
        ("Bash", "sed -i s/a/b/ specs/a.md", Kind::Plan),
        (
            "Bash",
            "cat > /karo/.git/karo-reports/a.md <<'E'\nmake builder-done\nE",
            Kind::Report,
        ),
        ("Bash", "tail --pid=3 -f /dev/null", Kind::Wait),
        ("Bash", "timeout 100 tail -f /dev/null; cat a", Kind::Wait),
        ("Bash", "make figures", Kind::Own),
        ("Bash", "grep -n x src/a.rs", Kind::Read),
        ("Bash", "make plan-section T=S1", Kind::Read),
        ("Bash", "cat <<<x", Kind::Read),
        ("Grep", "", Kind::Read),
        ("SendMessage", "", Kind::Review),
    ] {
        assert_eq!(calls::kind(&call(tool, command)), want, "{command}");
    }
    assert_eq!(
        calls::targets("make a; make b; make a && make $(x)"),
        ["a", "b"]
    );
    assert_eq!(
        calls::told(&call("Bash", "make a && make b")),
        "`make a` and `make b`, which logs no step"
    );
    let long = calls::told(&call("Bash", &format!("cd /b\npython3 {}", "x".repeat(80))));
    assert_eq!(long, format!("running `python3 {}...`", "x".repeat(52)));
}

// Catches a wait for a slot told as a compile, the cache's span told over a compile inside it, and a hand-in's step named as a check's.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_step_has_its_own_name_and_an_unknown_one_says_so() {
    assert_eq!(
        name("base", "builder-checks"),
        "finding the commit the change is read from"
    );
    assert_eq!(
        name("base", "builder-done"),
        "copying the work onto staging's newest code, uncommitted"
    );
    assert_eq!(name("tick:root", "builder-done"), "ticking off the task");
    assert_eq!(
        (name("new", "x"), waits("new", "x")),
        ("`make x`, its step `new`".to_owned(), Waits::Unknown)
    );
    assert_eq!(
        steps::step("{\"ev\": \"Stop\", \"step\": \"build\"}").map(|s| s.0),
        None
    );
}

// Catches a builder's stretches that do not come to its clock, over calls that overlap, and an hour told in seconds.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_stretches_add_up_to_the_builder_s_clock() {
    let at = |t0: f64, t1: Option<f64>, command: &str| Call {
        t0,
        t1,
        ..call("Bash", command)
    };
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            from: 0.0,
            at: 1.0,
            to: 95.0,
            ..Turn::default()
        }],
        calls: vec![
            at(9.0, Some(20.0), "make quick"),
            at(3.0, Some(4.5), "ls"),
            at(12.0, Some(31.0), "ls"),
            at(40.0, None, "ls"),
        ],
    };
    let step = |a: f64, b: f64, step: &str| Step {
        span: (a, b),
        step: step.to_owned(),
        make: "quick".to_owned(),
        ..Step::default()
    };
    let steps = [
        step(8.0, 15.0, "build"),
        step(11.0, 13.0, "slot-wait"),
        step(14.0, 33.0, "test"),
    ];
    let told = story::stretches(&agent, &steps.each_ref(), &[]);
    let all: f64 = told.iter().map(Stretch::secs).sum();
    let rows: f64 = told.iter().flat_map(|s| s.rows.values()).sum();
    let whole = (all - 95.0).abs() < 1e-9 && (rows - 95.0).abs() < 1e-9;
    assert!(whole, "{told:?}");
    assert!(steps::of(&steps::Steps::new(), &agent).is_empty());
    assert_eq!([59.96, 3700.0].map(clock), ["1 min 0 s", "1 h 1 min"]);
}

// Catches a short telling whose lines do not come to the builder's clock, a step under 10 s given a line, check runs told one by one, and a
// report that no longer fits a message.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_short_telling_joins_what_is_alike_and_leaves_no_second_out() {
    let got = known().ask(&[], &some_sizes).stdout;
    let told = section(&got, "494 T1 (2");
    let want = "1.5 GHz.\n\n\
* **18.0 s: reading the task and the code**\n\
* **27.0 s: writing the change**: 22.0 s writing a.rs\n\
* **1 min 35 s: check runs 1 to 3**: 40.0 s compiling; 12.0 s in no logged step\n\
* **10.0 s: the report and the final message**: 10.0 s writing the report and the final message\n";
    assert!(told.ends_with(want), "{told}");
    assert!(got.contains("`make ttt FULL=1`"));
    let got = two_builders().ask(&[], &no_sizes).stdout;
    let told = section(&got, "494 T4 (its commits not found)");
    assert!(told.contains("\nBuilder 2, 1 min 20 s, 1 min 8 s after the one before ended:\n\n* **"));
    assert!(told.contains("check runs 2 and 3**"), "{told}");
}

// Catches a first stretch too short for a line lost with its seconds, and a short check run that its neighbor's line does not name.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_short_stretch_is_told_with_its_neighbor() {
    let agent = |calls: &[(f64, f64, &str)], to: f64| Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to,
            ..Turn::default()
        }],
        calls: calls.iter().map(|c| at(c.0, c.1, "Bash", c.2)).collect(),
    };
    let of = |calls, to| short::lines(&story::stretches(&agent(calls, to), &[], &[]));
    let first = of(&[(1.0, 4.0, "ls"), (5.0, 45.0, "python3 /tmp/a.py")], 46.0);
    assert_eq!(
        first,
        "* **46.0 s: commands of its own**: 40.0 s running `python3 /tmp/a.py`\n"
    );
    let calls = [
        (1.0, 41.0, "python3 a.py"),
        (42.0, 44.0, "make quick"),
        (45.0, 85.0, "python3 a.py"),
        (86.0, 88.0, "make quick"),
        (89.0, 90.0, "sleep 1"),
    ];
    let folded = of(&calls, 90.0);
    // reading before a wait is no part of the wait
    let read = of(
        &[
            (1.0, 21.0, "python3 a.py"),
            (22.0, 52.0, "ls"),
            (53.0, 93.0, "sleep 40"),
        ],
        94.0,
    );
    let alone = "\n* **31.0 s: reading the task and the code**: 30.0 s reading and searching\n* **42.0 s: only waiting**: ";
    assert!(read.contains(alone), "{read}");
    let want = "* **1 min 30 s: commands of its own, with check runs 1 and 2**: ";
    assert!(folded.starts_with(want), "{folded}");
}

fn at(t0: f64, t1: f64, tool: &str, command: &str) -> Call {
    Call {
        t0,
        t1: Some(t1),
        ..call(tool, command)
    }
}

// THE FAULT OF 2026-12-29 (S3017): `saving the edits` told of S2715's trial builds for 2 min 8 s and of F532.T48's waits for 4 min 32 s.
// Catches a run or a wait told as the edit that stands before it in the command, and an edit told as a run.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_command_that_writes_and_then_runs_is_told_as_what_ran() {
    let trial = "cat > $K/t.sh <<'E'\nx; y\nE\nps aux | grep \"a; b\"; (cd $K; ./t.sh cold 3 2>&1; echo x) &\ntimeout 110 tail --pid=$! -f /dev/null; cat out";
    let edit = "python3 - <<'E'\nopen(p,'w').write(s)\nE\n";
    let wait = format!("{edit}tail --pid=$(fuser log) -f /dev/null");
    let slept = "sleeping till something else ended";
    for (command, took, kind, told) in [
        (trial, 128.0, Kind::Own, "running `./t.sh cold 3`"),
        (&wait, 153.0, Kind::Wait, slept),
        (
            "sed -i s/a/b/ a.rs; sleep 95; tail -1 log",
            95.0,
            Kind::Wait,
            slept,
        ),
        ("timeout 100 tail -f /dev/null", 100.0, Kind::Wait, slept),
        (
            "sed -i s/a/b/ a.rs; ./trial 'x|y'",
            60.0,
            Kind::Own,
            "running `./trial 'x|y'`",
        ),
        (
            edit,
            21.0,
            Kind::Own,
            "running a program written out in the command",
        ),
        (
            "sed -i s/a/b/ a.rs; git diff",
            9.0,
            Kind::Own,
            "running `sed -i s/a/b/ a.rs; git diff`",
        ),
        (
            "sed -i s/a/b/ a.rs; sleep 1",
            1.0,
            Kind::Write,
            "saving the edits",
        ),
        (edit, 0.2, Kind::Write, "saving the edits"),
    ] {
        let call = at(0.0, took, "Bash", command);
        let got = (calls::kind(&call), calls::told(&call));
        assert_eq!(got, (kind, told.to_owned()), "{command}");
    }
}

// Catches the minutes of a call told as those of the edit made beside it, and an edit alone that lost its name.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_run_beside_an_edit_is_told_as_the_run() {
    let edit = |to: f64| at(10.0, to, "Edit", "src/a.rs");
    let of = |calls: Vec<Call>| {
        let agent = Agent {
            head: Head::Other,
            kind: String::new(),
            sid: String::new(),
            turns: vec![Turn {
                to: 100.0,
                ..Turn::default()
            }],
            calls,
        };
        let told = story::stretches(&agent, &[], &[]);
        let each = told.iter().map(|s| (s.kind, s.rows.clone()));
        each.collect::<Vec<_>>()
    };
    let got = of(vec![edit(100.0), at(10.0, 100.0, "Bash", "python3 a.py")]);
    assert_eq!((got[0].0, got[1].0), (Kind::Write, Kind::Own));
    assert_eq!(got[0].1["writing a.rs"], 10.0);
    assert_eq!(got[1].1["running `python3 a.py`"], 90.0);
    let got = of(vec![edit(100.0), at(10.0, 11.0, "Bash", "ls")]);
    assert_eq!(
        got[0].1["reading and searching beside saving the edits"],
        90.0
    );
}

// THE FAULT OF 2026-12-29 (S3017): the log's line of F532.T48 lacked its first builder, 1 h 6 min, and the report laid that to idle time.
// Catches a task whose line in the log lacks a builder ranked and told with no word of it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn work_that_the_usage_log_lacks_is_said() {
    let w = World::new(&["T1"], &[line_of(NOW - 700, "494", &["T1"], 1.0, 1)]);
    w.transcript("s1.jsonl", &known_case());
    let got = w.ask(&[], &no_sizes).stdout;
    for want in [
        "too low by it: 494 T1 (1 min 30 s).\n",
        "NOT ALL OF IT IS IN THE USAGE LOG: its builders' own clocks, told below, come to 2 min 30 s, 1 min 30 s more than",
    ] {
        assert!(got.contains(want), "{want}\n{got}");
    }
    assert!(!got.contains("lay idle"));
    let whole = known().ask(&[], &no_sizes).stdout;
    assert!(!whole.contains("lacks work") && !whole.contains("NOT ALL"));
}

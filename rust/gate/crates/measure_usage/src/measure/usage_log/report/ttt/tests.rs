// The report of time, turns and tokens, over a made-up task whose every second is placed by hand.

use karo_gate_core::ci::fixtures::{git_at as git, held, put as put_in};
use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::super::read::{Call, Turn};
use super::super::super::tests::{brief_at, put, result, said, turn_at, NOW};
use super::super::super::FILE;
use super::super::tests::line_of;
use super::calls::Scripts;
use super::names::{helps, name, waits, Helps};
use super::*;
use crate::measure::shared::samples;
use steps::{made, Step};

mod form;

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
    let build = |span, make: &str, run: u64, compiled: u64| {
        phase(
            "s1",
            span,
            (make, "build"),
            json!({"run": run, "compiled": compiled}),
        )
    };
    [
        // another builder's build
        phase(
            "s9",
            (1, 2),
            (test, "build"),
            json!({"run": 90, "compiled": 1}),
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
        build((60, 90), test, 1, 3),
        one((92, 100), test, "test", 1),
        one((100, 103), test, "run-keep", 1),
        // another run's, beside; its end names no step
        one((60, 62), checks, "format", 2),
        one((40, 100), test, "end", 1),
        // 110-112 formatting, with 111-114 a second step beside it; 115-125 compiling
        one((110, 112), checks, "format", 3),
        one((111, 114), checks, "unwired", 3),
        // the cache's step begins as the build does, and is no second build
        one((115, 125), checks, "shared-build", 3),
        build((115, 125), checks, 3, 2),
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
        // the first task has a file of its own, whose title the report's heading opens
        let title =
            "---\nid: F494.T1\ntitle: a tool, made faster: and more words\n---\ntitle: no\n";
        put_in(&root, "specs/closed/F494.T1.md", title);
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

    fn ask(&self, args: &[&str], sizes: Sizes<'_>) -> Reply {
        let root = self.dir.join("root").display().to_string();
        let args: Vec<String> = [&["--root", &root], args]
            .concat()
            .iter()
            .map(|a| (*a).to_owned())
            .collect();
        let again = &recompiled;
        cli(&args, NOW, &self.dir.join("home"), Asked { sizes, again })
    }

    // The full report, as the page is made from it.
    fn full(&self, sizes: Sizes<'_>) -> String {
        whole::shown(&self.marked(sizes))
    }

    // The same with what its lines cut.
    fn marked(&self, sizes: Sizes<'_>) -> String {
        let home = self.dir.join("home");
        let homes = (home.join(".claude/projects"), home.as_path());
        let root = self.dir.join("root");
        let again = &recompiled;
        let asked = Asked { sizes, again };
        let got = run(&root, ("24h", ""), (&homes.0, homes.1), asked, NOW).unwrap();
        got.full.unwrap()
    }
}

// What the known case's second build compiled again, of the two days and more before NOW; no other build has any.
fn recompiled(common: &Path, (since, until): (f64, f64)) -> Result<Again, String> {
    assert!(common.join("karo-events").is_dir() && until - since > 200_000.0);
    let one = |sid: &str, at: u64, kinds| ((sid.to_owned(), utc(T0 + at)), kinds);
    let its = [(1, 35.0), (2, 0.5), (3, 9.0)];
    let another = one("s9", 1, [(50, 500.0); 3]);
    Ok(Again::from([one("s1", 115, its), another]))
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
    let got = known().full(&some_sizes);
    let want = "\
2 min 30 s: F494.T1 (2 crates changed; 30 lines of code, 40 of tests, 5 other)

> a tool, made faster: and more words

What it took:

* 10 turns of the model: 9 of the task's builders, told below, and 1 of the reviewers they started
* 3.00 million tokens
* 1.00 points of the week
* 2 compiles
* 4 crates compiled
* 1 crate taken ready-made from the shared cache
* 1 test run
* 15 programs at a time ran or waited to run, on 22 cores
* 10.0 GB of memory was in use
* 30% of the time some program waited for the processor
* 0.5% of the time every program waited for the disk
* the processor ran at 1.5 GHz

What happened, in order:

* **18.0 s: reading the task and the code** (3 turns)
  * 9.0 s: deciding what to read
  * 9.0 s: reading and searching files
* **1 min 27 s: first version of the change, then compiling and running 12 tests** (2 turns, 1 compile, 1 test run)
  * 27.0 s: first version of the change
    * 22.0 s: writing a.rs
    * 4.0 s: writing the edits
    * 1.0 s: saving the edits
  * 1 min 0 s: compiling and running 12 tests
    * 1 min 0 s, side by side:
      * 1 min 0 s: the builder's own work, one thing after another:
        * 30.0 s: compiling
        * 8.0 s: running the tests
        * 7.0 s: starting or stopping the shared compile cache
        * 5.0 s: waiting for a turn to compile (only so many compiles run at once)
        * 3.0 s: saving this command's result, to reuse if it is run again on unchanged code
        * 2.0 s: after \"saving this command's result, to reuse if it is run again on unchanged code\": the command's answer returning to the builder
        * 2.0 s: before \"checking for a saved result of this same command on unchanged code\": the edits saved and starting the `make` command
        * 1.0 s: checking for a saved result of this same command on unchanged code
        * 2.0 s: 1 short gap between them
      * 2.0 s: formatting
    * `make rust-test`: 12 tests ran
* **23.0 s: compiling the code (it found faults)** (1 turn, 1 compile)
  * 20.0 s, side by side:
    * 20.0 s: the builder's own work, one thing after another:
      * 10.0 s: compiling
      * 4.0 s, side by side:
        * 3.0 s: looking for Rust files that nothing uses
        * 2.0 s: formatting
      * 3.0 s: after \"compiling\": the command's answer returning to the builder
      * 2.0 s: before \"formatting\": starting the `make` command
      * 1.0 s: 1 short gap between them
    * 10.0 s: the agent `plan-review`, 1 turn in all
  * 3.0 s: writing the command that starts the tests or checks
  * `make builder-checks` came back red after 20.0 s: FAILED: one test
* **4.0 s: running the project's checks (this code was tested before, so no test ran)** (1 turn)
  * 2.0 s: running `make builder-checks`, its part `part`
  * 2.0 s: writing the command that starts the tests or checks
  * `make builder-checks`: no test ran: builder-checks: kept output, already green
* **8.0 s: handing in** (1 turn)
  * 3.0 s: applying the change to the newest staging code
  * 3.0 s: committing
  * 2.0 s: writing the commit message and the command that hands in
  * `make builder-done` was cut off at its time limit after 6.0 s; its check went on
* **10.0 s: the report and the final message** (1 turn)
  * 10.0 s, side by side:
    * 10.0 s: writing the report and the final message
    * 2.0 s: starting the program that promotes staging to develop

Turns that could have been one with the turn before, in one command: 2 of 7 (by rule: they use nothing that its answer first showed)

* turn 3: reading `other.md`
* turn 5: running tests
* the others had to wait for the turn before:
  * turn 2: reading `one_file.md`; it waited for a name that the turn before first showed
  * turn 4: writing a.rs; it waited for what it had read
  * turn 6: running the checks; it waited for the end of `make rust-test`
  * turn 7: running the checks; it waited for the answer of `make builder-checks`, which had failed
  * turn 8: handing in; it waited for the end of `make builder-checks`

Small steps of a command that ran alone, and could have run beside others:

* 1.0 s: formatting
* 2.0 s: looking for Rust files that nothing uses
* the others had to wait for something:
  * 3.0 s: applying the change to the newest staging code; it waits for the check that the task may be handed in
";
    let told = section(&got, "2 min 30 s: F494.T1");
    assert!(told.starts_with(want), "{told}");
    assert!(told.contains(
        "\n  * 2.0 s: running `make builder-checks`, its part `part`; what it waits for is not known\n"
    ));
    assert!(!told.contains("other categor") && !told.contains(": other"));
    // of 150 s, 6 in the first check and 6 in the second
    assert!(got.ends_with(
        "\nKnown only by what came before and after it: 8.0% of the told tasks' time, 12.0 s.\n"
    ));
}

// Catches one task's figure in another's column, a needless row lost, and a task with no transcript told as one that
// compiled nothing.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_table_has_a_column_for_each_of_few_tasks_and_names_what_it_lacks() {
    let w = known();
    let got = w.full(&some_sizes);
    for want in [
        "# TTT: the time, turns and tokens of the 3 tasks finished 2026-12-18T14:00:00Z to 2026-12-19T14:00:00Z\n",
        "in no figure below (`make usage-fill`): F494.T3.\n",
        "are of the tasks whose builder's transcript is found, 1 of 2.\n",
        "| each task | F494.T1 | F494.T2 |\n|---|---|---|\n| time | 2 min 30 s | 9 min 0 s |\n",
        "| tokens, millions | 3.00 | 6.00 |\n| points of the week | 1.00 | 2.00 |\n| compiles | 2 | - |\n",
        "| crates compiled, a crate twice counted twice | 4 | - |\n| crates taken ready-made from the shared cache | 1 | - |\n",
        "| handing in | 8.0 s | - |\n| reading and writing code | 45.0 s | - |\n",
        "| lines of code | 30 | - |\n| lines of tests | 40 | - |\n| lines not code | 5 | - |\n",
        "| CHANGED UNDER: crates compiled again, a library under them having changed | 3 | - |\n| CHANGED UNDER: time compiling them, each crate's own added up | 9.0 s |",
        "| NEEDLESS: crates compiled again in the same tree, they and every library under them unchanged | 1 | - |\n| NEEDLESS: time compiling them again, each crate's own added up | 35.0 s |",
        "not found in the shared cache (at least) | 2 | - |\n| NEEDLESS: time compiling what another builder had compiled, each crate's own added up | 0.5 s |",
        "## 2 min 30 s: F494.T1 (",
        "## 9 min 0 s: F494.T2 (its commits not found)\n\nWhat it took:\n\n* 5 turns of the model\n* 6.00 million tokens\n* 2.00 points of the week\n\n\
         No transcript of its builder is found, so it cannot be told.\n",
    ] {
        assert!(got.contains(want), "{want}\n{got}");
    }
    // no build in the logs: no needless row
    put(&w.common().join("karo-events/494.jsonl"), "");
    let got = w.full(&some_sizes);
    assert!(
        got.contains("| crates changed | 2 | - |")
            && !got.contains("| compiles |")
            && !got.contains("NEEDLESS")
    );
    assert!(!got.contains("CHANGED UNDER"));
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
        got(
            32,
            "d3",
            "filed; BLOCKED: this builder's context is 302745 tokens",
        ),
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
    let got = two_builders().full(&no_sizes);
    let told = section(&got, "1 min 52 s: F494.T4 (its commits not found)");
    for want in [
        "\n* how busy the machine was: no sample of it was kept\n\nWhat happened",
        "\nBuilder 1, 32.0 s:\n\n* **20.0 s: sending the plan to its review** (1 turn)\n  * 10.0 s: writing to the reviewer, and reading its answer\n  * 10.0 s, side by side:\n    * 10.0 s: working out figures with a script (`x.py`)\n    * 2.0 s: starting the reviewer\n",
        "* **12.0 s: filing tasks for what it found and left** (1 turn)\n  * 10.0 s: writing the titles of the tasks it files\n  * 2.0 s: filing a task (`make task-add`)\n",
        "\nBuilder 2, 1 min 20 s, 1 min 8 s after the one before ended:\n\n* **10.0 s: writing the documents** (2 turns)\n  * 10.0 s: writing a.md\n",
        "* **15.0 s: waiting for a run started earlier to end** (1 turn)\n  * 10.0 s: writing a command that waits for a run to end\n  * 5.0 s: waiting for a run started earlier to end\n",
        "  * 10.0 s: waiting for the plan review\n",
        "  * `make static`: tests ran; what the command showed its builder does not say how many\n",
        "  * `make hooks-test`: no test ran, and what the command showed its builder does not say why\n",
        "  * 2.0 s: writing the report and the final message\n  * 1.0 s: saving the edits\n",
        "  * 3.0 s: writing the final report and the hand-in's command\n",
        "in one command: 0 of 1 (by rule: they use nothing that its answer first showed)\n\n* the others had to wait for the turn before:\n  * turn 2: filing a task; it waited for the end of the command before\n",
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
                .ends_with("(`make usage-fill`): F494.T1.\n\nNo task to tell.\n")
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
    // THE FAULT OF 2026-12-30 (S3108): a check told as `make of`, from the words of a file that its command wrote
    for (command, want) in [
        (
            "printf 'the variables a make of the lane never inherits'; A=1 timeout 170 make x",
            vec!["x"],
        ),
        (
            "MSG=\"make of it\" make y; bash -c 'make z'",
            vec!["y", "z"],
        ),
        (
            "if make c; then time make d; fi; echo \"make no\"",
            vec!["c", "d"],
        ),
    ] {
        assert_eq!(calls::targets(command), want, "{command}");
    }
    assert_eq!(
        calls::runs("(make x; true) > log; r(){ A=1 ./go; }"),
        ["make x", "A=1 ./go"]
    );
    assert_eq!(
        calls::told(&call("Bash", "make a && make b")),
        "running `make a` and running `make b`"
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
        "finding the commit to compare the change against"
    );
    assert_eq!(
        name("base", "builder-done"),
        "applying the change to the newest staging code"
    );
    assert_eq!(name("tick:root", "builder-done"), "ticking off the task");
    assert_eq!(
        (name("new", "x"), waits("new", "x")),
        (
            "running `make x`, its part `new`".to_owned(),
            Waits::Unknown
        )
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
    let told = story::stretches(
        &agent,
        &steps.each_ref(),
        &[],
        (&Scripts::new(), &Helps::new()),
    );
    let all: f64 = told.iter().map(Stretch::secs).sum();
    let rows: f64 = told.iter().flat_map(|s| s.rows.values()).sum();
    let whole = (all - 95.0).abs() < 1e-9 && (rows - 95.0).abs() < 1e-9;
    assert!(whole, "{told:?}");
    assert!(steps::of(&steps::Steps::new(), &agent).is_empty());
    assert_eq!([59.96, 3700.0].map(clock), ["1 min 0 s", "1 h 1 min"]);
}

// Catches a short report in another form than the GM's: kinds added up across the task, a second lost, a command's text, tests not told.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_task_is_told_in_bullets_in_the_order_things_happened() {
    let brief = known().ask(&[], &some_sizes).stdout;
    let lines = "\n- F494.T1 (a tool): 2 min 30 s\n- F494.T2: 9 min 0 s\n\nFor a model, never the page: make ttt TEXT=2026-12-18T140000Z-to-2026-12-19T140000Z\n\nThe report, every step told: file:///";
    let held = brief.contains(&lines.replace("- ", "* ")) && !brief.contains("What it took");
    assert!(held, "{brief}");
    let got = known().ask(&["--lists"], &some_sizes);
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    let want = "\
## 2m 30s: F494.T1 (2 crates changed; 30 lines of code, 40 of tests, 5 other)

> a tool, made faster: and more words

What it took:

- 10 turns of the model: 9 of the task's builders, told below, and 1 of the reviewers they started
- 3.00 million tokens
- 1.00 points of the week
- 2 compiles
- 4 crates compiled
- 1 crate taken ready-made from the shared cache
- 1 test run
- 15 programs at a time ran or waited to run, on 22 cores
- 10.0 GB of memory was in use
- 30% of the time some program waited for the processor
- 0.5% of the time every program waited for the disk
- the processor ran at 1.5 GHz

What happened, in order:

- **18s, 3 turns: reading the task and the code**
- **1m 27s, 2 turns, 1 compile, 1 test run: first version of the change, then compiling and running 12 tests**
  - 27s: first version of the change
  - 1m: compiling and running 12 tests
    - 30s: compiling
    - 7s: starting or stopping the shared compile cache
    - 5s: waiting for a turn to compile
- **23s, 1 turn, 1 compile: compiling the code (it found faults)**
  - 10s: compiling
  - 23s, side by side:
    - 23s: compiling the code (it found faults)
    - 10s: the plan review
- **4s, 1 turn: running the project's checks (this code was tested before, so no test ran)**
- **8s, 1 turn: handing in**
- **10s, 1 turn: the report and the final message**

## 9m: F494.T2 (its commits not found)

What it took:

- 5 turns of the model
- 6.00 million tokens
- 2.00 points of the week

No transcript of its builder is found, so its steps cannot be told.

What stood out: the longest step told is 1m of F494.T1: compiling and running 12 tests.

Known only by what came before and after it: 8.0% of the told tasks' time, 12.0 s.

For a model, never the page: make ttt TEXT=2026-12-18T140000Z-to-2026-12-19T140000Z

The report, every step told: ";
    let told = section(&got.stdout, "2m 30s: F494.T1");
    let from = got.stdout.find("## 2m").unwrap();
    assert!(got.stdout[from..].starts_with(want), "{}", got.stdout);
    assert!(!told.contains(": other"));
    let two = two_builders().ask(&["--lists"], &no_sizes).stdout;
    let told = section(&two, "1m 52s: F494.T4 (its commits not found)\n");
    let told = told.split_once("What happened, in order:\n\n").unwrap().1;
    let want = "\
- **20s, 1 turn: sending the plan to its review**
- **12s, 1 turn: filing tasks for what it found and left**

Second builder takes over, 1m 8s later: the first had filled its context.

- **10s, 2 turns: writing the documents**
- **15s, 1 turn: waiting for a run started earlier to end**
- **15s, 1 turn: waiting for the plan review**
";
    assert!(told.starts_with(want), "{told}");
    let seventh = short::handover(6, 0.0, false);
    assert_eq!(seventh, "\n7th builder takes over, 0s later.\n\n");
}

// THE GM ON THE REPORT BEFORE THIS ONE, 2026-12-30 (S3083): "It puts too much on each individual bullet point" and "I actually do want to see
// steps under 10 seconds!" Catches a short step dropped or laid into its neighbor, two different ones in one bullet, a run asked for again
// after it was cut off told as two, and a wait given the words of a sentence beside it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn each_step_is_a_bullet_however_short() {
    let calls = [
        at(0.0, 0.4, "Edit", "src/a.rs"),
        at(0.4, 100.0, "Bash", "make quick"),
        at(100.0, 103.0, "Bash", "make quick"),
        at(103.0, 104.0, "Bash", "make guard-messages"),
        at(104.0, 106.0, "Bash", "make guard-messages"),
        at(106.0, 109.0, "Bash", "cargo build"),
        at(106.5, 108.5, "Bash", "python3 /tmp/z.py"),
        at(109.0, 111.0, "Edit", "/tmp/x"),
        at(111.0, 113.0, "Edit", "docs/process/A/b.md"),
        at(113.0, 115.0, "Bash", "P=$(pgrep -f '[c]allgrind-out'); [ -n \"$P\" ] && timeout 9 tail --pid=$P; for i in 1; do ls; done"),
        at(115.0, 116.0, "Bash", "bash /tmp/other.sh"),
        at(116.0, 119.0, "Bash", "bash /tmp/go.sh"),
        at(119.0, 121.0, "Bash", "tail --pid=$(pgrep -f '[g]o.sh') -f /dev/null"),
        at(121.0, 123.0, "Bash", "tail --pid=$(pgrep -f '[n]one.sh') -f /dev/null"),
    ];
    let calls: Vec<Call> = (0..)
        .zip(calls)
        .map(|(n, c)| Call {
            id: format!("c{n}"),
            said: "Restoring them comes first.".to_owned(),
            ..c
        })
        .collect();
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 125.0,
            ..Turn::default()
        }],
        calls,
    };
    let answers = Answers::from([
        (
            "c1".to_owned(),
            ("it was stopped, its check goes on".to_owned(), true),
        ),
        ("c2".to_owned(), ("9 passed".to_owned(), false)),
    ]);
    let told = |handed: bool| {
        let mut teller = parts::Teller::new(true, &answers);
        teller.next(handed);
        let mut out = Vec::new();
        for s in story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new())) {
            for step in teller.steps(&s) {
                parts::Part::add(&mut out, step);
            }
        }
        out
    };
    let all = told(false);
    let said: Vec<String> = all
        .iter()
        .map(|p| format!("{} {}", fixed(p.secs, 1), p.words()))
        .collect();
    let want = [
        "0.4 first version of the change",
        "102.6 running 9 tests",
        "3.0 looking which of the guards' messages need a review",
        "3.0 compiling a trial copy of the code",
        "2.0 writing a script of its own",
        "2.0 updating the process records",
        "2.0 waiting for its profiler to end",
        "1.0 running a program; its builder did not say why",
        "5.0 running a program; its builder did not say why",
        "2.0 waiting for a run started earlier to end",
        "2.0 the report and the final message",
    ];
    assert_eq!(said, want);
    assert_eq!(all[3].beside["working out figures with a script"], 2.0);
    let last = told(true).last().unwrap().words();
    assert_eq!(last, "its last words before the handover");
}

// THE FAULT OF 2026-12-30 (S3083): S3017's second bullet said "the report and the final message" before its first version.
// Catches work before the change told as the final message, and an agent beside a step told by its turns.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_report_opened_before_the_change_is_no_final_message() {
    let agent = |kind: &str, calls: Vec<Call>| Agent {
        head: Head::Other,
        kind: kind.to_owned(),
        sid: String::new(),
        turns: vec![Turn {
            to: 50.0,
            ..Turn::default()
        }],
        calls,
    };
    let builder = agent(
        "",
        vec![
            at(10.0, 20.0, "Write", "/karo/.git/karo-reports/x.md"),
            at(30.0, 40.0, "Edit", "src/a.rs"),
        ],
    );
    let helper = agent("helper", Vec::new());
    let answers = Answers::new();
    let mut teller = parts::Teller::new(true, &answers);
    let words = (&Scripts::new(), &Helps::new());
    let told = story::stretches(&builder, &[], &[&helper], words);
    let told: Vec<parts::Part> = told.iter().flat_map(|s| teller.steps(s)).collect();
    let said: Vec<String> = told.iter().map(parts::Part::words).collect();
    let want = [
        "reading more of the code",
        "first version of the change",
        "the report and the final message",
    ];
    assert_eq!(said, want);
    let under = short::parts(&told[0], "20s");
    assert_eq!(
        under,
        [
            "- 20s, side by side:",
            "  - 20s: reading more of the code",
            "  - 20s: another agent, helper"
        ]
    );
}

// The whole seconds of a duration as the short report says it.
fn whole_seconds(said: &str) -> u64 {
    let each = said.split(' ').map(|p| {
        let (n, unit) = p.split_at(p.len() - 1);
        n.parse::<u64>().unwrap()
            * [("s", 1), ("m", 60), ("h", 3600)]
                .iter()
                .find(|u| u.0 == unit)
                .unwrap()
                .1
    });
    each.sum()
}

// A task of `n` stretches of each of five kinds in turn, each command's own text too long for any line.
fn a_long_task(n: u32) -> Vec<Call> {
    let mut calls = Vec::new();
    for i in 0..n {
        let from = f64::from(i) * 100.0;
        let script = format!("python3 /tmp/{}.py", "a_long_name".repeat(20));
        calls.push(at(from + 1.0, from + 21.4, "Bash", &script));
        calls.push(at(
            from + 30.0,
            from + 31.0,
            "Edit",
            &format!("src/{}.rs", "b".repeat(200)),
        ));
        calls.push(at(
            from + 32.0,
            from + 60.0 + f64::from(i % 7),
            "Bash",
            "make quick",
        ));
        calls.push(at(from + 68.0, from + 80.0, "Bash", "sleep 12"));
        calls.push(at(from + 81.0, from + 99.0, "Bash", "make odd-tool"));
    }
    calls
}

// Catches a step left out of a long task, bullets that do not come to the task's time, and a command's
// text on the screen.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn however_long_the_tasks_every_step_is_told_and_they_add_up() {
    let ids = [
        "T1", "T2", "T3", "T4", "T5", "T6", "T7", "T8", "T9", "T10", "T11",
    ];
    let line =
        |(n, id): (u32, &&str)| line_of(NOW - 700, "494", &[id], 50.0 + f64::from(n), 1_000_000);
    let log: Vec<Value> = (0..).zip(&ids).map(line).collect();
    let w = World::new(&ids, &log);
    for (n, id) in ids.iter().enumerate() {
        let mut rows = vec![brief_at(T0, "494", id)];
        for (i, c) in a_long_task(25).iter().enumerate() {
            let key = if c.tool == "Bash" {
                "command"
            } else {
                "file_path"
            };
            let input = json!({key: c.command});
            let one = (format!("c{i}"), c.tool.clone(), input);
            rows.push(turn(
                fixed(c.t0, 0).parse().unwrap(),
                &format!("m{i}"),
                &[one],
            ));
            rows.push(got(
                fixed(c.t1.unwrap(), 0).parse().unwrap(),
                &format!("c{i}"),
                "4 passed",
            ));
        }
        w.transcript(&format!("s{n}.jsonl"), &rows.join("\n"));
    }
    let said = w.ask(&["--lists"], &some_sizes).stdout;
    assert!(!said.contains("a_long_name"), "{said}");
    let mut told = 0;
    for task in said.split("\n## ").skip(1) {
        let bullets: Vec<&str> = task
            .lines()
            .filter_map(|l| l.strip_prefix("- **"))
            .collect();
        let sum: u64 = bullets
            .iter()
            .map(|b| b.split_once(", ").unwrap().0.trim_start_matches("under "))
            .map(whole_seconds)
            .sum();
        let head = task.lines().next().unwrap().split(", ").next().unwrap();
        let head = head.split(": ").next().unwrap();
        assert_eq!(sum, whole_seconds(head), "{task}");
        // each command of it was a turn of its own, and each bullet says the one it took
        let one = |b: &&&str| b.contains(", 1 turn: ");
        assert_eq!(bullets.iter().filter(one).count(), 25 * 5, "{task}");
        // each of the 25 rounds has its script, its edit, its check, its wait and its odd tool
        assert_eq!(bullets.len(), 25 * 5, "{task}");
        assert!(!task.lines().any(|l| l.contains(" other ")), "{task}");
        told += 1;
    }
    assert_eq!(told, 4, "{said}");
}

// Catches a short stretch lost with its seconds, one joined over the order, and a name that holds a command.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_row_is_said_in_plain_words() {
    for (row, want) in [
        (
            "our own tool run by hand, its part `ties`",
            "running the project's tool by hand",
        ),
        ("compiling", "compiling"),
    ] {
        assert_eq!(short::plain(row), want, "{row}");
    }
    assert_eq!(
        name("ties", ""),
        "our own tool run by hand, its part `ties`"
    );
    assert_eq!(
        [0.4, 120.0, 115.0, 3700.0].map(short::brief),
        ["0s", "2m", "1m 55s", "1h 1m"]
    );
    let many = ["a", "b", "c", "d"].map(str::to_owned);
    assert_eq!(
        [short::named(&many), short::named(&many[..2])],
        ["a; b; c and 1 more", "a; b"]
    );
}

// THE FAULT OF 2026-12-30 (S3059): 6 min of S2749 told as "running a script of its own", and "running the project's owed".
// Catches a command told by a name that does not say what it was for, a script's own text not looked at, and a comment read as a `make`.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_command_is_told_by_what_it_was_for() {
    let wrote = [
        "cat > /tmp/b.sh <<'E'\nvalgrind $S/x\nE\nls",
        "cd /tmp; cat > c.py <<E; ls\nfor l in open(f): '\"tool_use\"' in l\nE\n",
        "cat > /tmp/cut.txt",
        "cat > /tmp/d.py <<'E'\nnever ended",
    ];
    let wrote = wrote.map(|c| call("Bash", c));
    let scripts = calls::scripts(&wrote);
    let root = TempDir::new("ttt-helps");
    let text = "# a: ## [x] no\nA = b:c\nodd-tool: dep ## [project] {internal} THE odd thing, told (S1)   [A=1]\n\t@x: ## [y] z\nplain: ## [tests] all\n";
    put(&root.join("scripts/make/a.mk"), text);
    let helps = helps(&root);
    assert_eq!(helps.len(), 2);
    assert_eq!(helps["plain"], "all");
    for (command, want) in [
        ("cargo build -p x", "compiling a trial copy of the code"),
        ("timeout 170 bash tests/hooks/x", "running tests by hand"),
        (
            "timeout 9 scripts/gates/karo-gate.sh x",
            "running the project's tool by hand",
        ),
        ("bash /tmp/b.sh", "profiling to find what is slow"),
        (
            "python3 -I /tmp/c.py",
            "counting in the logs and the builders' transcripts",
        ),
        ("python3 /tmp/d.py", "working out figures with a script"),
        (
            "python3 - <<'E'\nprint(open(p).read())\nE",
            "reading figures out of files with a script",
        ),
        ("make help; ./x", "looking up what a project command does"),
        (
            "make owed",
            "looking up which reviews and checks are still to be done",
        ),
        (
            "make odd-tool && make help",
            "'make odd-tool' (the odd thing)",
        ),
        (
            "bash /tmp/b.sh # which no make target builds\n# make help",
            "profiling to find what is slow",
        ),
        ("make unknown", "'make unknown'"),
        (
            "A=1 timeout 9 bash /x/go.sh",
            "running a program; its builder did not say why",
        ),
        ("timeout 9 patch -p1", "changing files by a command"),
        ("timeout 9 ./trial.sh cold", "trying its own change"),
        ("ls a", "reading and searching files"),
        (
            "bash /tmp/b.sh; python3 -c \"open(p)\"",
            "profiling to find what is slow",
        ),
    ] {
        assert_eq!(
            short::called(&call("Bash", command), (&scripts, &helps)),
            want
        );
    }
    let named = "B=$(ls -t x | head -1); for k in a b; do $B split; done";
    assert_eq!(calls::beside_make(named).unwrap(), "$B split");
    assert_eq!(calls::beside_make("ls; timeout 9 make x | tail -1"), None);
}

// THE FAULT OF 2026-12-30 (S3059): 2 min 22 s of S2749 told as "in steps that no log names", its own timing before and after a `make`.
// Catches what a command ran beside its `make` laid to no step, and the `make`'s own seconds laid to that run.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn what_ran_beside_a_make_is_told_as_that_run() {
    let agent = |command: &str| Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 100.0,
            ..Turn::default()
        }],
        calls: vec![at(0.0, 100.0, "Bash", command)],
    };
    let step = |a: f64, b: f64| Step {
        span: (a, b),
        step: "test".to_owned(),
        make: "rust-test".to_owned(),
        ..Step::default()
    };
    let steps = [step(70.0, 80.0), step(85.0, 90.0)];
    let told = story::stretches(
        &agent("perf stat x; make rust-test"),
        &steps.each_ref(),
        &[],
        (&Scripts::new(), &Helps::new()),
    );
    let of = |row: &str| (told[0].rows[row], told[0].plain[row].as_str());
    let between = "between \"running the tests\" and \"running the tests\"";
    assert_eq!(
        of("timing how long the program takes (`perf`)"),
        (80.0, "timing how long the program takes")
    );
    assert_eq!(of(between), (5.0, "running tests"));
    assert_eq!(told[0].unnamed, 5.0);
    // a step's own row is told by its `make`
    let odd = Step {
        step: "odd".to_owned(),
        ..step(0.0, 100.0)
    };
    let told = story::stretches(
        &agent("make rust-test"),
        &[&odd],
        &[],
        (&Scripts::new(), &Helps::new()),
    );
    assert_eq!(
        told[0].plain["running `make rust-test`, its part `odd`"],
        "running tests"
    );
    let told = story::stretches(
        &agent("make rust-test"),
        &steps.each_ref(),
        &[],
        (&Scripts::new(), &Helps::new()),
    );
    assert_eq!(told[0].unnamed, 85.0);
}

// Catches a page that loses a line of the report, shows its marks, or runs what a command's text holds; an old page kept; and a page that
// cannot be written told as one that was.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_full_report_is_a_page_the_short_one_names() {
    let text = "# A `b`\n\nwords & <c>\n\n| x | y |\n|---|---|\n| 1 | 2 |\n\n## T\n* **1 s: d** e\n  * f\n    * h\n* g\n";
    let page = page::html(text, &look::Look::default());
    let want = "</p>\n<h1>A <code>b</code></h1>\n<p>words &amp; &lt;c&gt;</p>\n<table>\n<tr><th>x</th><th>y</th></tr>\n<tr><td>1</td><td>2</td></tr>\n</table>\n\
        <h2>T</h2>\n<ul>\n<li><b><span class=\"t t2\">1 s</span>: d</b> e</li>\n<ul>\n<li>f</li>\n<ul>\n<li>h</li>\n</ul>\n</ul>\n<li>g</li>\n</ul>\n</body>\n</html>\n";
    assert!(page.ends_with(want), "{page}");
    let w = known();
    let old = w.common().join("karo-ttt-pages/old.html");
    put(&old, "x");
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 86_400);
    let file = std::fs::File::options().write(true).open(&old).unwrap();
    file.set_modified(long_ago).unwrap();
    let said = w.ask(&[], &some_sizes).stdout;
    let at = said.trim_end().rsplit("file://").next().unwrap();
    let page = std::fs::read_to_string(at).unwrap();
    assert!(page.contains("<h2><span class=\"t t4\">2 min 30 s</span>: F494.T1") && !old.exists());
    std::fs::remove_dir_all(w.common().join("karo-ttt-pages")).unwrap();
    put(&w.common().join("karo-ttt-pages"), "a file");
    let said = w.ask(&[], &some_sizes).stdout;
    assert!(said.contains("every step told: not written, "), "{said}");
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
    let slept = "waiting for a run started earlier to end";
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
        ("$K/trial.sh 3", 128.0, Kind::Own, "running `$K/trial.sh 3`"),
        ("cat a | wc", 9.0, Kind::Read, "reading and searching files"),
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
        let told = story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new()));
        let each = told.iter().map(|s| (s.kind, s.rows.clone()));
        each.collect::<Vec<_>>()
    };
    let got = of(vec![edit(100.0), at(10.0, 100.0, "Bash", "python3 a.py")]);
    assert_eq!((got[0].0, got[1].0), (Kind::Write, Kind::Own));
    assert_eq!(got[0].1["writing a.rs"], 10.0);
    assert_eq!(got[1].1["working out figures with a script (`a.py`)"], 90.0);
    let got = of(vec![edit(100.0), at(10.0, 11.0, "Bash", "ls")]);
    assert_eq!(
        got[0].1["reading and searching files beside saving the edits"],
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
    let got = w.full(&no_sizes);
    for want in [
        "too low by it: F494.T1 (1 min 30 s).\n",
        "| time | 2 min 30 s |",
        "## 2 min 30 s: F494.T1 (",
        "NOT ALL OF IT IS IN THE USAGE LOG: its builders' own clocks, told below, come to 2 min 30 s, 1 min 30 s more than",
    ] {
        assert!(got.contains(want), "{want}\n{got}");
    }
    assert!(!got.contains("lay idle"));
    let whole = known().full(&no_sizes);
    assert!(!whole.contains("lacks work") && !whole.contains("NOT ALL"));
}

// THE GM'S SEVEN POINTS OF 2026-12-30 (S3061): "six whole minutes just described as running a script of its own is not helpful, and is in
// fact deeply confusing". Catches a command whose purpose stands beside it told by its program, and words no reader could follow alone.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_command_s_purpose_is_read_from_the_nearest_words() {
    let wrote = [
        "cat > /tmp/pull.py <<'E'\n# every `make decide` call, its output\nopen('/tmp/calls.json', 'w')\nE",
        "cat > /tmp/old.sh <<'E'\ntime $S/t-old/x; time $S/t-new/x\nE",
    ];
    let wrote = wrote.map(|c| call("Bash", c));
    let (scripts, helps) = (calls::scripts(&wrote), Helps::new());
    let of = |description: &str, said: &str, command: &str| {
        let one = Call {
            description: description.to_owned(),
            said: said.to_owned(),
            ..call("Bash", command)
        };
        why::why(&one, (&scripts, &helps))
    };
    assert_eq!(
        of("Timing the old tool.", "I'm lost in it", "x"),
        "timing the old tool"
    );
    let unsaid = "running a program; its builder did not say why";
    for (said, want) in [
        (
            "It is faster. I\u{2019}m profiling again to see what remains.",
            "profiling again to see what remains",
        ),
        (
            "I'll split each pattern at its `*` once, when read.",
            unsaid,
        ),
        ("Now I'll time the old one, then more", "timing the old one"),
        ("Next I will read the log; see", "reading the log"),
        // THE FAULT OF 2026-12-30 (S3083): this sentence named a wait of 229 s
        ("Restoring them comes first", unsaid),
        (
            "I will now set out every last one of the many old figures there are here",
            unsaid,
        ),
        // none a reader could follow alone, or that names no work
        ("I'm fixing both and rerunning", unsaid),
        ("Calling the logger on that copy", unsaid),
        (
            "Nothing is red. Done. I'm waiting for a build. 7 of 9 ran",
            unsaid,
        ),
    ] {
        assert_eq!(of("", said, "x"), want, "{said}");
    }
    for (command, want) in [
        ("# old and new sides, on this tree\n./x", unsaid),
        (
            "# S1: timing the two sides. More\n./x",
            "timing the two sides",
        ),
        (
            "# time both sides by turns, the old one first and then the new one after it\n./x",
            "timing both sides by turns, the old one first",
        ),
        (
            "python3 - <<'E'\n# count the refusals by cause\nE",
            "counting the refusals by cause",
        ),
        (
            "python3 /tmp/pull.py",
            "reading figures out of files with a script",
        ),
        (
            "sed s/a/b/ /tmp/old.sh > /tmp/o2.sh; bash /tmp/o2.sh",
            "timing the old version against the new",
        ),
        (
            "python3 - <<'E'\nimport time\ntime = 3\nE",
            "working out figures with a script",
        ),
        (
            "bash /tmp/a-mut.sh",
            "putting faults in, to see the tests catch them",
        ),
        (
            "time ./x.sh; make how-sure",
            "timing how long the program takes",
        ),
        ("time make how-sure", "timing 'make how-sure'"),
        (
            "python3 - <<'E'\nresource.getrusage(before, after)\nE",
            "timing the old version against the new",
        ),
        (
            "make settled; make crate-users",
            "looking things up in the project's records",
        ),
        ("bash /tmp/old.sh", "timing the old version against the new"),
        ("cargo test -p x", "running tests by hand"),
        // a guard's escape is no purpose, in either form (the plan review of S3061)
        (
            "# NO_BRANCH_OK=\"a scratch clone's own develop\"\ncargo test",
            "running tests by hand",
        ),
        (
            "# SHELL_CHECK_OK: a scratch clone of mine\ncargo test",
            "running tests by hand",
        ),
        (
            "cargo build; time ./x",
            "compiling a trial copy of the code",
        ),
        ("(time timeout 170 make ttt)", "timing 'make ttt'"),
        (
            "OWN_BUILD=1 make ttt",
            "trying its changed 'make ttt' on the real project",
        ),
        (
            "./x > a; cmp old.txt new.txt",
            "comparing the old version's output with the new one's",
        ),
        ("find . -name x", "searching the files"),
        ("((n+1))", unsaid),
    ] {
        assert_eq!(of("", "", command), want, "{command}");
    }
    assert_eq!(why::cut("one two three", 9), "one two...");
    assert!(
        !calls::writes("cd /tmp; cat > a.py <<'E'\nE")
            && calls::writes("cd /k; cat > a.py <<'E'\nE")
    );
    assert_eq!(
        ["standalone S1", "532 T48,T49", "odd"].map(called),
        ["S1", "F532.T48,T49", "odd"]
    );
}

// Tells `each`, a command with its answer, as one builder's steps, a minute each.
fn steps_of(each: &[(&str, &str, bool)], logged: &[(usize, &str, i64)]) -> Vec<String> {
    let mut answers = Answers::new();
    let mut calls = Vec::new();
    for (n, (command, answer, red)) in each.iter().enumerate() {
        let from = f64::from(u32::try_from(n).unwrap()) * 60.0;
        let (tool, command) = command.split_once('|').unwrap_or(("Bash", command));
        let mut one = at(
            from + 1.0,
            from + if tool == "Edit" { 2.0 } else { 60.0 },
            tool,
            command,
        );
        one.id = format!("c{n}");
        answers.insert(one.id.clone(), ((*answer).to_owned(), *red));
        calls.push(one);
    }
    let steps: Vec<Step> = logged
        .iter()
        .map(|(n, step, code)| {
            let from = f64::from(u32::try_from(*n).unwrap()) * 60.0;
            Step {
                span: (from + 2.0, from + 50.0),
                step: (*step).to_owned(),
                make: "rust-test".to_owned(),
                compiled: 2,
                hits: 1,
                code: *code,
                crates: vec!["rust/gate/crates/plan".to_owned()],
                ..Step::default()
            }
        })
        .collect();
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn::default()],
        calls,
    };
    let steps: Vec<&Step> = steps.iter().collect();
    let told = story::stretches(&agent, &steps, &[], (&Scripts::new(), &Helps::new()));
    let code = told.iter().any(|s| s.kind == Kind::Write);
    let mut teller = parts::Teller::new(code, &answers);
    let all = told.iter().flat_map(|s| teller.steps(s));
    all.map(|p| p.words()).collect()
}

// Catches a check told by a number, an edit told by the bare words for any edit, tests told as code, and a wait told as only waiting.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn each_step_says_what_it_did_or_why_it_was_made() {
    let (test, wait) = (
        "make rust-test CRATE=\"rust/a rust/b rust/c\"",
        "make wait-reply FORM=plan-review",
    );
    let got = steps_of(
        &[
            ("Edit|src/a.rs", "", false),
            (test, "x: 18 ran", false),
            ("Edit|src/a/tests.rs", "", false),
            (test, "error: could not compile `x`", true),
            ("Edit|src/a.rs", "", false),
            (test, "rust-checks: test FAILED on rust/a", true),
            ("Edit|src/a/tests.rs", "", false),
            (
                test,
                "builder-checks: stopped before compiling - no test has run",
                true,
            ),
            ("Edit|src/a.rs", "", false),
            (test, "no test picked, and nothing built", false),
            ("Edit|src/a.rs", "", false),
            (
                "python3 - <<'E'\nopen('src/b.rs','w'); open('src/c.rs').write(x); d.mk\nE\ngo",
                "",
                false,
            ),
            (test, "kept output", false),
            ("Edit|docs/a.md", "", false),
            (wait, "BLOCKED", false),
            ("Edit|src/a.rs", "", false),
            ("make guard-messages", "fine", false),
            ("make guard-messages; ./go.sh", "", false),
            ("make rust-test; ./go.sh", "said nothing", false),
        ],
        &[
            (18, "test", 0),
            (3, "build", 101),
            (5, "test", 101),
            (9, "check:md-size", 0),
        ],
    );
    let want = [
        "first version of the change",
        "running 18 tests",
        "adding tests",
        "compiling the code (it did not compile)",
        "fixing what did not compile",
        "compiling and running the tests (some failed)",
        "fixing what the tests found",
        "running the project's checks; stopped before compiling, by what is not shown",
        "fixing what the checks found",
        "compiling the code (no test covers the change, so none ran)",
        "more of the change",
        "changing files by a script",
        "running the project's checks (this code was tested before, so no test ran)",
        "writing up the change",
        "waiting for the plan review",
        "changes after the plan review",
        "looking which of the guards' messages need a review",
        "looking which of the guards' messages need a review",
        "running a program; its builder did not say why",
        "compiling and running the tests",
        "running a program; its builder did not say why",
    ];
    assert_eq!(got, want);
}

// THE FAULT OF 2026-12-30 (S3061): "waiting for a run to end", 50 s of S2749, with no word of which run.
// Catches a wait told by itself, or laid to another run than the one whose output it names.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_wait_is_told_as_the_run_that_it_was_for() {
    let slept = "until grep -q x log; do sleep 3; done";
    let named = "timeout 100 bash -c 'until grep -q x /t/tasks/b1x.output; do sleep 3; done'";
    let runs = [
        (
            "cargo build",
            "Command running in background with ID: b1x.",
            false,
        ),
        ("find . -name x", "moved to the background (ID: b2y)", false),
        (named, "", false),
        (slept, "", false),
        (
            "tail --pid=$(pgrep -f \"[w]ait-reply FORM=plan-review\") -f /dev/null",
            "",
            false,
        ),
        ("Edit|src/a.rs", "", false),
        ("Edit|docs/a.md", "", false),
        ("make quick", "", false),
        ("tail --pid=3 -f /dev/null", "", false),
    ];
    let build = "compiling a trial copy of the code";
    let search = "searching the files";
    let want = [build, search, build, search, "waiting for the plan review"];
    let got = steps_of(&runs[..5], &[]);
    assert_eq!(got, want);
    let got = steps_of(&runs[5..], &[]);
    assert_eq!(
        got.last().unwrap(),
        "waiting for a run started earlier to end"
    );
    let alone = "waiting for a run started earlier to end";
    assert_eq!(steps_of(&[(slept, "", false)], &[]), [alone]);
    // a task of documents alone, and one read, checked and read again
    let got = steps_of(&[("Edit|docs/a.md", "", false), ("ls", "", false)], &[]);
    assert_eq!(got[0], "writing the documents");
}

// THE FAULT OF 2026-12-30 (S3101): "checking the form of the documents and comments; stopped by a fault before compiling", five bullets of S2431 and S2457 of
// 07:20Z to 07:50Z, each with the check that stopped it named in its answer.
// Catches a stopped check told without what stopped it, a green line of a check read as its red, a guard's refusal told as a check's finding,
// and the edits after that refusal told as mending what the checks found.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_stopped_check_says_what_stopped_it() {
    let test = "make builder-checks CRATE=rust/a";
    let end = "builder-checks: stopped before compiling - no test has run";
    let ended = |answer: &str| {
        let got = steps_of(&[(test, answer, true)], &[]);
        let said = got[0].strip_prefix("running the project's checks; ");
        said.unwrap_or_else(|| panic!("{got:?}")).to_owned()
    };
    let idents = "check-process-idents: 1 problem(s) in the delta's 30 file(s)";
    let size = "md-size: docs/a.md is 9,001 bytes, over the 9,000-byte bar";
    let form = "check-comment-form: 2 line(s) this change wrote open with `///`";
    let green = "check-process-idents: no problem in the delta's 3 file(s)\ncheck-make-lists: 1 make file(s) changed, each target added stands in its list";
    for (lines, want) in [
        (vec![idents], "stopped: a comment or a test names a process rule wrongly, or not at all"),
        (
            vec![size, idents],
            "stopped: a comment or a test names a process rule wrongly, or not at all and a page is too long",
        ),
        (
            vec![size, idents, form],
            "stopped: a comment or a test names a process rule wrongly, or not at all and 2 more faults",
        ),
        (
            vec![green],
            "stopped before compiling, by what is not shown",
        ),
    ] {
        assert_eq!(ended(&format!("{}\n{end}", lines.join("\n"))), want);
    }
    for (answer, want) in [
        (
            "Exit code 143\nTerminated",
            "stopped: it ran past its time limit",
        ),
        (
            "PreToolUse:Bash hook error: [x]: BLOCKED (discard): no",
            "stopped: a guard refused the command",
        ),
        ("Traceback", "its command ended in an error"),
        (
            "meets-staging: refused before compiling - this work conflicts with staging's tip 1a",
            "stopped: it conflicts with others' changes",
        ),
    ] {
        assert_eq!(ended(answer), want);
    }
    let after = |answer: &str| {
        let edit = ("Edit|src/a.rs", "", false);
        steps_of(&[edit, (test, answer, true), edit], &[])[2].clone()
    };
    assert_eq!(after(idents), "fixing what the checks found");
    assert_eq!(after("Exit code 143"), "more of the change");
}

// THE USER, 2026-12-30: "the whole point is to be able to see where the time goes", of a run of 5-second steps whose turns no bullet told (S3101).
// Catches a turn told on no step or on two, and a step of a turn already told given one of its own.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn every_turn_is_told_on_one_step() {
    let turn = |from: f64, at: f64| Turn {
        from,
        at,
        to: at,
        ..Turn::default()
    };
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        // a read and an edit, a script and a check in one command, and the last words
        turns: vec![
            turn(0.0, 4.0),
            turn(5.0, 9.0),
            turn(10.0, 14.0),
            turn(40.0, 45.0),
        ],
        calls: vec![
            at(4.0, 5.0, "Read", "src/a.rs"),
            at(9.0, 10.0, "Edit", "src/a.rs"),
            at(14.0, 40.0, "Bash", "./go.sh; make rust-test"),
        ],
    };
    let step = Step {
        span: (24.0, 39.9),
        step: "test".to_owned(),
        make: "rust-test".to_owned(),
        ..Step::default()
    };
    let told = story::stretches(&agent, &[&step], &[], (&Scripts::new(), &Helps::new()));
    let answers = Answers::new();
    let mut teller = parts::Teller::new(true, &answers);
    let all = told.iter().flat_map(|s| teller.steps(s));
    let got: Vec<(usize, String)> = all.map(|p| (p.turns, p.words())).collect();
    let want = [
        (1, "reading the task and the code"),
        (1, "first version of the change"),
        (1, "running a program; its builder did not say why"),
        (0, "running the project's checks"),
        (1, "the report and the final message"),
    ];
    assert_eq!(got, want.map(|w| (w.0, w.1.to_owned())));
}

// Catches a command given the seconds of what ran in its call, one told as failing to log, and a gap whose make ran something beside it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_call_of_several_parts_is_told_by_the_part_that_ran() {
    let agent = |command: &str| Agent {
        kind: "karo-builder".to_owned(),
        head: Head::Other,
        sid: String::new(),
        turns: vec![Turn {
            to: 100.0,
            ..Turn::default()
        }],
        calls: vec![at(0.0, 100.0, "Bash", command)],
    };
    let step = |a: f64, b: f64, make: &str| Step {
        span: (a, b),
        step: "run".to_owned(),
        make: make.to_owned(),
        ..Step::default()
    };
    let told = |command: &str, steps: &[Step]| {
        let steps: Vec<&Step> = steps.iter().collect();
        let words = (&Scripts::new(), &Helps::new());
        let mut told = story::stretches(&agent(command), &steps, &[], words);
        let one = told.remove(0);
        let rows: Vec<_> = one.rows.into_iter().filter(|r| r.1 > 0.0).collect();
        (rows, one.unnamed)
    };
    let row = |name: &str, secs: f64| (name.to_owned(), secs);
    let script = "working out figures with a script (`t.py`)";
    let waited = "waiting for something else to end";
    // no line of any: the program or the wait beside the make, and else the make itself, none of it unknown
    let quiet = |command: &str| told(command, &[]);
    assert_eq!(
        quiet("make how-sure; python3 t.py"),
        (vec![row(script, 100.0)], 0.0)
    );
    assert_eq!(
        quiet("make how-sure; wait 7"),
        (vec![row(waited, 100.0)], 0.0)
    );
    assert_eq!(
        quiet("make how-sure"),
        (
            vec![row(
                "asking how sure the comparison of two measurements is (`make how-sure`)",
                100.0
            )],
            0.0
        )
    );
    // each by its own line, and between two commands what ran there
    let two = [step(0.0, 10.0, "settled"), step(90.0, 100.0, "how-sure")];
    let made = [
        row(
            "asking how sure the comparison of two measurements is (`make how-sure`)",
            10.0,
        ),
        row("looking up what was decided before (`make settled`)", 10.0),
    ];
    let got = told("make settled; python3 t.py; make how-sure", &two);
    assert_eq!(got, ([&made[..], &[row(script, 80.0)]].concat(), 0.0));
    let got = told("make settled; make how-sure", &two);
    let gap = row("between \"looking up what was decided before (`make settled`)\" and \"asking how sure the comparison of two measurements is (`make how-sure`)\"", 80.0);
    assert_eq!(got, (vec![made[0].clone(), gap, made[1].clone()], 80.0));
}

// THE GM, 2026-12-30: "in cases where we have fewer than 4 things, the TTT report shouldn't list both e.g. `10th percentile, median` in the header
// and shouldn't show the same data in multiple columns".
// Catches a rank or a repeated figure among 1, 2 or 3 tasks, one of them not told, and the ranks lost from 4 on.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn fewer_than_four_tasks_are_told_by_number_and_not_by_rank() {
    let ids = ["T1", "T2", "T3", "T4"];
    let of = |n: usize| {
        // the later the task, the shorter
        let line = |(i, id): (usize, &&str)| {
            line_of(
                NOW - 700,
                "494",
                &[id],
                [40.0, 30.0, 20.0, 10.0][i],
                1_000_000,
            )
        };
        let log: Vec<Value> = ids[..n].iter().enumerate().map(line).collect();
        let w = World::new(&ids[..n], &log);
        (w.ask(&["--lists"], &no_sizes).stdout, w.full(&no_sizes))
    };
    let heads = |text: &str| -> Vec<String> {
        let of = text.lines().filter_map(|l| l.strip_prefix("## "));
        of.map(str::to_owned).collect()
    };
    for (n, finished, columns, first) in [
        (
            1,
            "the 1 task finished",
            "| each task | F494.T1 |",
            "39m: F494.T1 (",
        ),
        (
            2,
            "the 2 tasks finished",
            "| each task | F494.T2 | F494.T1 |",
            "29m: F494.T2 (",
        ),
        (
            3,
            "the 3 tasks finished",
            "| each task | F494.T3 | F494.T2 | F494.T1 |",
            "19m: F494.T3 (",
        ),
    ] {
        let (short, full) = of(n);
        for text in [&short, &full] {
            let headed = text.contains(&format!("\n\n{columns}\n"));
            assert!(text.contains(finished) && headed, "{text}");
            assert_eq!(heads(text).len(), n, "{text}");
            for rank in [
                "percentile",
                "median",
                "middle",
                "slowest",
                "greatest",
                "ranked",
            ] {
                assert!(!text.contains(rank), "{rank}\n{text}");
            }
        }
        assert!(heads(&short)[0].starts_with(first), "{short}");
        // nothing of steps none of whose transcripts is found
        assert!(!short.contains("What stood out"), "{short}");
    }
    let (short, full) = of(4);
    for text in [&short, &full] {
        assert!(text
            .contains("| each task | 10th percentile | middle | 90th percentile | greatest |\n"));
        assert!(text.contains("Each row is ranked by itself, so a column is not one task."));
    }
    let held = short.contains("| time | 9m | 19m | 39m | 39m |\n");
    assert!(held, "{short}");
    let ranks = [
        "9m: F494.T4, 10th percentile (",
        "19m: F494.T3, median (",
        "39m: F494.T1, 90th percentile, and the slowest (",
    ];
    for (head, rank) in heads(&short).iter().zip(ranks) {
        assert!(head.starts_with(rank), "{head}");
    }
    let first = "\n## 9 min 0 s: F494.T4, 10th percentile (";
    assert!(full.contains(first), "{full}");
    let stood_out = "\nWhat stood out: the slowest task took 2.1 times the median.\n\nKnown only";
    assert!(short.contains(stood_out), "{short}");
}

// THE GM, 2026-12-30: "I'd like to see parallel items show up as subbullets" and of a line of several small steps "Similarly, these should be
// subbullets".
// Catches steps that overlapped told as if one came after the other, a second of theirs told in the group and again beside it, a step that
// ran alone laid to the group, two runs of one name at once told as one, a run told as a part of
// another because it lies wholly inside its time, a part of a step told as if beside it, two steps in
// a row told as side by side, two groups of the same steps told as two, and a short step with no bullet.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_together_stands_together.
#[test]
fn what_ran_side_by_side_is_one_group_and_each_short_step_a_bullet() {
    let step = |a: f64, b: f64, step: &str| Step {
        span: (a, b),
        step: step.to_owned(),
        make: "quick".to_owned(),
        ..Step::default()
    };
    let tested = |a: f64, b: f64, of: &str| Step {
        crates: vec![of.to_owned()],
        ..step(a, b, "test")
    };
    let steps = [
        step(0.0, 0.03, "base"),
        step(0.03, 0.5, "run-start"),
        // three that overlap in a chain, then two of them again
        step(1.0, 3.0, "format"),
        step(2.0, 5.0, "reach-pick"),
        step(4.0, 6.0, "unwired"),
        step(6.0, 7.0, "format"),
        step(8.0, 10.0, "format"),
        step(9.0, 12.0, "reach-pick"),
        step(13.0, 14.0, "format"),
        step(13.5, 15.0, "reach-pick"),
        // two of one name, and two of one name and one crate
        tested(16.0, 18.0, "rust/lane"),
        tested(17.0, 19.0, "rust/plan"),
        tested(19.0, 20.0, "rust/lane"),
        tested(19.5, 22.0, "rust/lane"),
        step(22.0, 40.0, "build"),
        // one whole inside another's time: of one name, and of two
        tested(40.0, 50.0, "rust/lane"),
        tested(42.0, 44.0, "rust/plan"),
        step(46.0, 47.0, "green-tree"),
        // a part of a step, by its name or by what it waits for
        step(50.0, 59.0, "check"),
        step(51.0, 52.0, "slot-wait"),
        step(53.0, 54.0, "check:md-size"),
        // one after another, the second's start written a thousandth early
        step(58.999, 60.0, "unwired"),
    ];
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 60.0,
            ..Turn::default()
        }],
        calls: vec![at(0.0, 60.0, "Bash", "make quick")],
    };
    let steps: Vec<&Step> = steps.iter().collect();
    let told = story::stretches(&agent, &steps, &[], (&Scripts::new(), &Helps::new()));
    assert_eq!(told.len(), 1);
    let mut out = String::new();
    rows(
        &mut out,
        1,
        (&told[0].rows, &told[0].sides),
        (told[0].secs(), &told[0]),
    );
    let want = "  * 18.0 s: compiling
  * 10.0 s, side by side:
    * 10.0 s: running the tests of lane
    * 2.0 s: running the tests of plan
    * 1.0 s: recording which version of the files is being checked
  * 7.0 s: compiling the crates that use the changed code
  * 6.0 s, side by side:
    * 4.5 s: working out which tests the change affects
    * 3.0 s: formatting
  * 5.0 s, side by side:
    * 3.0 s: working out which tests the change affects
    * 2.0 s: formatting
    * 2.0 s: looking for Rust files that nothing uses
  * 3.0 s, side by side:
    * 2.0 s: running the tests of lane
    * 2.0 s: running the tests of plan
  * 3.0 s, side by side:
    * 2.5 s: running the tests of lane (2 of 2)
    * 1.0 s: running the tests of lane (1 of 2)
  * 1.0 s: looking for Rust files that nothing uses
  * 1.0 s: between \"formatting\" and \"formatting\"
  * 1.0 s: between \"working out which tests the change affects\" and \"formatting\"
  * 1.0 s: between \"working out which tests the change affects\" and \"running the tests\"
  * 1.0 s: checking that no document is too long
  * 1.0 s: formatting
  * 1.0 s: waiting for a turn to compile (only so many compiles run at once)
  * 0.5 s: checking for a saved result of this same command on unchanged code
  * under 0.1 s: finding the commit to compare the change against
  * 0.5 s: 1 short gap between them
";
    assert_eq!(out, want);
}

// Catches a group whose own part is one row told a level too deep, one whose own part is itself a group with a member lost, and a run beside
// two steps in a row told twice.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_run_beside_a_step_stands_at_its_level() {
    let agent = |kind: &str, calls: Vec<Call>| Agent {
        head: Head::Other,
        kind: kind.to_owned(),
        sid: String::new(),
        turns: vec![Turn {
            to: 50.0,
            ..Turn::default()
        }],
        calls,
    };
    let builder = agent(
        "",
        vec![
            at(0.0, 50.0, "Bash", "python3 /tmp/x.py"),
            at(0.0, 9.0, "Agent", ""),
        ],
    );
    let of = |others: &[&Agent]| {
        let told = story::stretches(&builder, &[], others, (&Scripts::new(), &Helps::new()));
        let mut out = String::new();
        for s in &told {
            rows(&mut out, 0, (&s.rows, &s.sides), (s.secs(), s));
        }
        whole::shown(&out)
    };
    let head = "* 50.0 s, side by side:\n";
    let own = "  * 50.0 s: working out figures with a script (`x.py`)\n";
    let sent = "  * 9.0 s: starting the reviewer\n";
    assert_eq!(of(&[]), format!("{head}{own}{sent}"));
    let helper = agent("helper", Vec::new());
    let beside = "  * 50.0 s: the agent `helper`, 1 turn in all\n";
    assert_eq!(of(&[&helper]), format!("{head}{beside}{own}{sent}"));
}

// THE GM, 2026-12-30, of "40.1 s: only waiting" and "sleeping till something else ended": "I have no idea what any of this means, but it sounds bad".
// Catches a wait on the page that does not say what it waited for, and the machine's figures of one builder given as the task's.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_wait_on_the_page_names_its_run_and_the_machine_is_told_by_builder() {
    let answers = Answers::from([("c0".to_owned(), ("running in background".to_owned(), false))]);
    let one = Call {
        id: "c0".to_owned(),
        ..at(0.0, 5.0, "Bash", "cargo build")
    };
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 20.0,
            ..Turn::default()
        }],
        calls: vec![one, at(10.0, 20.0, "Bash", "tail --pid=3 -f /dev/null")],
    };
    let mut teller = parts::Teller::new(true, &answers);
    let told = story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new()));
    let said: Vec<String> = told.iter().map(|s| heading(s, &teller.steps(s))).collect();
    let waited = "waiting for a run started earlier to end: compiling a trial copy of the code";
    assert_eq!(said, ["compiling a trial copy of the code", waited]);
    let w = known();
    let machine = machine::Machine::read(&w.common(), 0.0);
    let from = secs(T0);
    let (first, second) = ((from - 15.0, from + 5.0), (from + 35.0, from + 45.0));
    let got = machine.told((first.0, second.1), &[first, second]);
    let want =
        "15 programs at a time ran or waited to run, on 22 cores (builder 1: 10, builder 2: 20)";
    assert_eq!(got[0], want);
}

// THE GM, 2026-12-30 (S3108), of `2.1 s: check run (0 turns)`: "how would it be 0 turns?" and of the page: "lines like `keeping its output for that` are
// confusing even when reading the bulleted items above and below".
// Catches a step of no turn on either report, turns that do not come to the total, a make's step whose name nobody wrote, and a title cut.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn each_step_has_a_turn_a_name_and_the_turns_add_up() {
    let known = known();
    let (page, lists) = (
        known.full(&some_sizes),
        known.ask(&["--lists"], &some_sizes).stdout,
    );
    let all = |text: &str, from: &str, what: &str| -> usize {
        let one = section(text, from).lines().filter(|l| l.contains("**"));
        let said = one.map(|l| {
            assert!(!l.contains(" 0 turns") && !l.contains("same turn"), "{l}");
            let words: Vec<&str> = l.split([' ', '(']).collect();
            assert!(words.iter().any(|w| w.starts_with("turn")), "{l}");
            let at = words
                .iter()
                .position(|w| w.trim_matches(|c| "s,):".contains(c)) == what);
            at.map_or(0, |at| {
                words[..at]
                    .iter()
                    .rev()
                    .find_map(|w| w.parse::<usize>().ok())
                    .unwrap()
            })
        });
        said.sum()
    };
    let (on_page, listed) = ("2 min 30 s: F494", "2m 30s: F494");
    // `compile` alone: `compiling` is a title's word
    for (what, n) in [("turn", 9), ("compile", 2), ("run", 1)] {
        let got = (all(&page, on_page, what), all(&lists, listed, what));
        assert_eq!(got, (n, n), "{what}");
    }
    for whole in ["2 compiles", "1 test run"] {
        let held = section(&lists, listed).contains(&format!("\n- {whole}\n"));
        assert!(held, "{whole}");
    }
    let titles = "\n> a tool, made faster: and more words\n";
    assert!(page.contains(titles) && lists.contains(titles));
    assert_eq!(ids_of("F532.T48,T49"), ["F532.T48", "F532.T49"]);
    assert_eq!(ids_of("S1,S2"), ["S1", "S2"]);
    let whole = page::link(Path::new("/karo/.git/a.html"));
    assert_eq!(whole, "file:///home/eli/l7r/karo/.git/a.html");
    // the first step stands with the next where no turn began in it
    assert_eq!(by_turn(vec![0, 2, 0, 1], |n| *n), [vec![0, 2, 0], vec![1]]);
    // every step that a make's own code names
    let gate = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let named = [
        "crates/measure_time",
        "crates/plan",
        "crates/split",
        "crates/task_add",
        "programs/common",
    ];
    let mut dirs: Vec<PathBuf> = named.iter().map(|d| gate.join(d).join("src")).collect();
    let mut found = 0;
    while let Some(dir) = dirs.pop() {
        for at in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if at.is_dir() {
                dirs.push(at);
                continue;
            }
            let text = std::fs::read_to_string(at).unwrap_or_default();
            for step in text.split("steps::at(\"").skip(1) {
                let step = step.split('"').next().unwrap();
                let said = name(step, step.split(':').next().unwrap());
                assert!(!said.contains("its part"), "{step}: {said}");
                found += 1;
            }
        }
    }
    assert!(found > 20, "{found}");
}

// Catches a run of two crates' tests counted as two, a compile whose every crate the shared cache had ready counted as one, and two runs that
// carry no number taken for the same.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_compile_and_a_test_run_are_each_counted_once_where_they_began() {
    let step = |at: f64, step: &str, run: Option<u64>, compiled: u64, hits: u64| Step {
        span: (at, at + 1.0),
        step: step.to_owned(),
        run,
        compiled,
        hits,
        ..Step::default()
    };
    let steps = [
        step(1.0, "build", Some(1), 3, 0),
        step(1.0, "shared-build", Some(1), 0, 2),
        step(2.0, "test", Some(1), 0, 0),
        step(3.0, "test", Some(1), 0, 0),
        step(4.0, "build", Some(2), 2, 0),
        step(4.0, "shared-build", Some(2), 0, 2),
        step(5.0, "test", None, 0, 0),
        step(6.0, "test", None, 0, 0),
    ];
    let mut told: Vec<(f64, u64, u64)> = made(&steps.iter().collect::<Vec<_>>())
        .into_iter()
        .map(|(at, m)| (at, m.compiles, m.tests))
        .collect();
    told.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(told, [(1.0, 1, 0), (2.0, 0, 1), (5.0, 0, 1), (6.0, 0, 1)]);
}

// THE GM, 2026-12-30 (S3108): "would the meaning of this item be clear to someone" who does not know our processes.
// Catches a row of the page that shows a command's own line and no purpose, and a make's own words lost to it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_command_on_the_page_says_its_purpose_and_then_what_ran() {
    let page = |command: &str| calls::on_page(&call("Bash", command), "timing it");
    assert_eq!(
        page("timeout 170 python3 -I /tmp/a-turns2.py x > /tmp/o.txt"),
        "timing it (`a-turns2.py`)"
    );
    assert_eq!(
        page("timeout 60 /usr/bin/valgrind --tool=callgrind x"),
        "timing it (`valgrind`)"
    );
    assert_eq!(
        page("python3 - <<'E'\nprint(1)\nE"),
        "timing it (`python3`)"
    );
    assert_eq!(
        page("timeout 9 which valgrind perf"),
        "looking which programs are installed (`which`)"
    );
    assert_eq!(
        page("which valgrind; python3 -c x"),
        "timing it (`python3`)"
    );
    assert_eq!(page("bash -c $B"), "timing it");
    // the words that an edit puts in are not what it is for
    let edits = [
        "perl -0pi -e 's/a/cargo test/' x.rs",
        "timeout 9 perl /tmp/more.pl",
        "sed -i 's/a/b/' x",
        "python3 -I /tmp/s1-edit3.py",
    ];
    assert!(edits.iter().all(|e| calls::changes_files(e)));
    assert!(!calls::changes_files("sed -n 1,9p x") && !calls::changes_files("'"));
    assert_eq!(
        page("make rust-test CRATE=a"),
        "running tests (`make rust-test`)"
    );
}

// S3108's plan review: S2457's hand-in, asked by the builder's own script, was told as "going through the history", and the task as handed in in 0 s.
// Catches a script told by a word of its text and not by the makes that it asks for; its hand-in told as other work; and a later command
// told as a hand-in that began before it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_hand_in_by_a_script_is_told_as_one() {
    let wrote = "cat > /tmp/handin.sh <<'E'\nset -e\nmake builder-checks\nmake builder-done T=S1 GUARD='git grep says so'\nE\nbash /tmp/handin.sh";
    let calls = vec![
        at(10.0, 20.0, "Bash", wrote),
        at(30.0, 40.0, "Bash", "python3 /tmp/x.py"),
    ];
    let scripts = calls::scripts(&calls);
    assert_eq!(
        why::why(&calls[0], (&scripts, &Helps::new())),
        "running the checks and handing in"
    );
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 50.0,
            ..Turn::default()
        }],
        calls: calls.clone(),
    };
    let step = |a: f64, b: f64| Step {
        span: (a, b),
        step: "commit".to_owned(),
        make: "builder-done".to_owned(),
        run: Some(7),
        ..Step::default()
    };
    // it goes on past its call
    let steps = [step(12.0, 19.0), step(19.0, 33.0)];
    let told = story::stretches(&agent, &steps.each_ref(), &[], (&scripts, &Helps::new()));
    let kinds: Vec<(Kind, f64)> = told.iter().map(|s| (s.kind, s.secs())).collect();
    assert_eq!(
        kinds,
        [
            (Kind::HandIn, 20.0),
            (Kind::Own, 20.0),
            (Kind::Report, 10.0)
        ]
    );
}

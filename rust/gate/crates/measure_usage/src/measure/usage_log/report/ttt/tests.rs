// The report of time, turns and tokens, over a made-up task whose every second is placed by hand.

use karo_gate_core::ci::fixtures::held;
pub(super) use karo_gate_core::ci::fixtures::{git_at as git, put as put_in};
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

// The tests by what they ask, each kind in a file of its own.
// PROCESS: FILE_LINE_CAP.over_bar_refused
mod bullets;
mod coverage;
mod early;
mod form;
mod given;
mod onto;
mod past;
mod purpose;
mod repairs;
mod reworded;
mod scripts;
mod short_form;
mod tasks;
mod what_ran;

// The builder's first second.
pub(super) const T0: u64 = NOW - 3000;
const HOUR_S: u64 = 3600;

pub(super) fn bash(id: &str, command: &str) -> (String, String, Value) {
    (
        id.to_owned(),
        "Bash".to_owned(),
        json!({"command": command}),
    )
}

// The turn `id` at `at` with its calls.
pub(super) fn turn(at: u64, id: &str, calls: &[(String, String, Value)]) -> String {
    let calls: Vec<(&str, &str, Value)> = calls
        .iter()
        .map(|(i, t, v)| (&**i, &**t, v.clone()))
        .collect();
    turn_at((T0 + at, id), (1, 0, 0, 1), &calls)
}

pub(super) fn got(at: u64, id: &str, text: &str) -> String {
    result(T0 + at, id, text, false)
}

// A `Phase` line of the session `sid`: the step from `t0` to `t1`, what else it holds in `more`.
pub(super) fn phase(
    sid: &str,
    (t0, t1): (u64, u64),
    (make, step): (&str, &str),
    more: Value,
) -> String {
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

pub(super) struct World {
    pub(super) dir: TempDir,
}

impl World {
    // A repository where `ticked` were ticked off an hour or less before NOW, the usage log's lines and nothing else.
    pub(super) fn new(ticked: &[&str], log: &[Value]) -> Self {
        let w = Self {
            dir: TempDir::new("ttt"),
        };
        let root = w.dir.join("root");
        std::fs::create_dir_all(&root).unwrap();
        held(&root, &["-b", "develop"]);
        // the first task has a file of its own, whose title the report's heading opens
        let title =
            "---\nid: F494.T1\ntitle: 'a tool, made faster: and more words'\n---\ntitle: no\n";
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

    pub(super) fn common(&self) -> PathBuf {
        self.dir.join("root/.git")
    }

    pub(super) fn transcript(&self, name: &str, text: &str) {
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
        self.made(sizes).full.unwrap()
    }

    fn made(&self, sizes: Sizes<'_>) -> Report {
        let home = self.dir.join("home");
        let homes = (home.join(".claude/projects"), home.as_path());
        let root = self.dir.join("root");
        let again = &recompiled;
        let asked = Asked { sizes, again };
        run(&root, ("24h", ""), (&homes.0, homes.1), asked, NOW).unwrap()
    }
}

// What the known case's second build compiled again, of the two days and more before NOW; no other build has any.
#[expect(clippy::unnecessary_wraps, reason = "the signature its caller takes")]
fn recompiled(
    common: &Path,
    own: Option<&Path>,
    (since, until): (f64, f64),
) -> Result<Again, String> {
    assert!(own.is_none() && common.join("karo-events").is_dir() && until - since > 200_000.0);
    let one = |sid: &str, at: u64, kinds| ((sid.to_owned(), utc(T0 + at)), kinds);
    let its = [(1, 35.0), (2, 0.5), (3, 9.0)];
    let another = one("s9", 1, [(50, 500.0); 3]);
    Ok(Again::from([one("s1", 115, its), another]))
}

#[expect(clippy::unnecessary_wraps, reason = "the signature its caller takes")]
fn no_sizes(
    _: &Path,
    _: &str,
    tasks: &[(String, Vec<String>)],
) -> Result<Vec<Option<[usize; 6]>>, String> {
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

// Catches a task repaired in the stretch whose commits from before it are not asked for.
#[expect(clippy::unnecessary_wraps, reason = "the signature its caller takes")]
fn some_sizes(
    _: &Path,
    since: &str,
    tasks: &[(String, Vec<String>)],
) -> Result<Vec<Option<[usize; 6]>>, String> {
    assert!(ts(since).unwrap() <= secs(NOW) - sized::BACK_S, "{since}");
    Ok(tasks
        .iter()
        .map(|t| (t.1 == ["T1"]).then_some([2, 30, 40, 5, 3, 4]))
        .collect())
}

// What a report says of one task: from its heading to the next.
fn section<'a>(text: &'a str, name: &str) -> &'a str {
    let from = text.find(name).unwrap();
    let rest = &text[from..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

fn call(tool: &str, command: &str) -> Call {
    Call {
        tool: tool.to_owned(),
        command: command.to_owned(),
        ..Call::default()
    }
}

fn at(t0: f64, t1: f64, tool: &str, command: &str) -> Call {
    Call {
        t0,
        t1: Some(t1),
        ..call(tool, command)
    }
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

// `ttt` asked with no task's log and nothing found by its askers.
fn cli_of(words: &[&str]) -> Reply {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let (sizes, again) = (&no_sizes, &recompiled);
    cli(&args, NOW, Path::new("/no/home"), Asked { sizes, again })
}

// Catches a hook's line with no time at its head read for nothing, and a call's beginning, which the logs hold, lost.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_call_s_beginning_is_read_from_the_logs() {
    assert_eq!(super::held("{\"ev\":\"Phase\"}", "\"ev\":"), Some("Phase"));
    let dir = TempDir::new("ttt-logged");
    let line = format!(
        "{{\"t\":\"{}\",\"sid\":\"abc\",\"ev\":\"PreToolUse\",\"id\":\"c1\"}}\n",
        utc(T0)
    );
    put(&dir.join("karo-events/494.jsonl"), &line);
    let found = [PathBuf::from("/gone/abc.jsonl")];
    let ((_, calls), _) = super::logged(dir.path(), 0.0, found.iter(), &[]);
    assert!(calls.starts.contains_key("c1"));
}

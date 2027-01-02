// A look over a scratch clone: two crates, one on the other, a guard crate and a shared one, with the logs that builds and hand-ins leave. The
// night of 2026-12-26 is the case: a guard crate compiled with optimization and a library compiled again because the base had moved.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::held;
use karo_lane_facts::watch_filing;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::answers::is_id;
use super::figures::{
    AFTER_RED, COMPILED, IDLE, KNOWN, MOVED, NEW_TEXT, OPTIMIZED, PAPER, REDS, TOOLS, TURNS, TWICE,
    WAIT,
};
use super::minutes::{AT_WORK, BETWEEN, CHECKS_REST, CHECK_RUNS, REFUSED, REVIEW};
use super::promotion::{BOTH, COMPILE, COMPILE_PASSED, COMPILE_PROBLEM, PASSED, PROBLEM};
use super::settings::Settings;
use super::{
    cli, finished, git, keep, limits, line, lines, look, page_of, refusals, refused, rows, run,
    slower, turns, Place,
};

mod before_tests;
mod busy_tests;
mod causes_tests;
mod changed_tests;
mod costly_tests;
mod costs_tests;
mod held_off_tests;
mod judge_tests;
mod judged_tests;
mod minutes_tests;
mod needless_tests;
mod promotion_tests;
mod recompiled_tests;
mod refused_tests;
mod slower_tests;
mod small_tests;
mod standing_tests;
mod starts_tests;
mod stood_tests;
mod trials_tests;
mod waited_tests;
use slower_tests::{attempt, tested};

struct World {
    t: TempDir,
    place: Place,
}

const T0: &str = "2026-12-26T08:00:00Z";
const LIMITS: &[(&str, f64)] = &[
    (MOVED, 60.0),
    (KNOWN, 60.0),
    (OPTIMIZED, 30.0),
    (TWICE, 0.0),
    (IDLE, 0.0),
    (TOOLS, 0.0),
    (REDS, 0.0),
    (AFTER_RED, 10.0),
    (WAIT, 300.0),
    (TURNS, 40.0),
    (PAPER, 12.0),
    (AT_WORK[0].0, 6.0),
    (AT_WORK[1].0, 10.0),
    (AT_WORK[2].0, 16.0),
    (AT_WORK[3].0, 30.0),
    (CHECKS_REST, 1.0),
    (CHECK_RUNS, 4.0),
    (REFUSED, 1.0),
    (REVIEW, 4.0),
    (BETWEEN, 10.0),
    (turns::NAME, 2.0),
    (refusals::NAME, 1.0),
    (refusals::REPEATS, 9.0),
    (COMPILE_PASSED, 1.4),
    (COMPILE_PROBLEM, 2.0),
    (PASSED, 15.0),
    (PROBLEM, 30.0),
    (slower::NAME, 0.0),
    (slower::SUITES, 0.0),
    (refused::NAME, 0.0),
];

fn time(utc: &str) -> f64 {
    karo_os::iso::parse(utc).unwrap()
}

impl World {
    // Its repository is held in memory, so that no look starts a `git`: a new test's question that the git in memory does not know stops
    // that test with its words. Made by the real one, the worlds of these tests took 1,115 starts a run (2026-12-28).
    fn new(tag: &str) -> Self {
        let t = TempDir::new(tag);
        let tree = t.path().join("repo");
        std::fs::create_dir_all(&tree).unwrap();
        let common = tree.join(".git");
        let make = t.path().join("make");
        let place = Place { common, tree, make };
        let w = Self { t, place };
        held(&w.place.tree, &["-b", "develop"]);
        for words in [
            vec!["config", "user.name", "t"],
            vec!["config", "user.email", "t@t"],
        ] {
            git(&w.place.tree, &words).unwrap();
        }
        for d in ["karo-events/usage", "karo-lane"] {
            std::fs::create_dir_all(w.place.common.join(d)).unwrap();
        }
        for f in ["standalone-tasks.jsonl", "usage/usage.jsonl"] {
            std::fs::write(w.place.common.join("karo-events").join(f), "").unwrap();
        }
        std::fs::write(w.place.common.join("karo-lane/lane.jsonl"), "").unwrap();
        w.says("HELD 0 OF_GM 0\nNUMBER 0.0 WORK 3");
        let all: Vec<Value> = LIMITS
            .iter()
            .map(|(n, l)| json!({"name": n, "judge": "pace-look", "says": "What it is", "needs": "none", "limit": l, "reason": "a test's"}))
            .collect();
        w.file(".settings/pace.json", &json!(all).to_string());
        let steps = "rust/gate/crates/checks/builder-steps.json";
        w.file(steps, "{\"steps\": []}");
        for (dir, name, on) in [
            ("shared/text", "karo_text", ""),
            (
                "guard",
                "karo_guard",
                "karo_text = { path = \"../shared/text\" }\n",
            ),
            (
                "gate/low",
                "karo_low",
                "karo_text.workspace = true\nserde = \"1\"\n",
            ),
            ("gate/top", "karo_top", "karo_low = { path = \"../low\" }\n"),
        ] {
            let text = format!(
                "[package]\nname = \"{name}\"\n\n[dependencies]\n{on}\n[lints]\nworkspace = true\n"
            );
            w.file(&format!("rust/{dir}/Cargo.toml"), &text);
        }
        w.commit("the crates");
        w
    }

    // What `make` prints from here on, told in its place.
    fn says(&self, text: &str) {
        let (make, text) = (self.place.make.clone(), text.to_owned());
        let answers = move |cmd: &Command, _: &str| {
            (cmd.get_program() == make.as_os_str()).then(|| Output {
                status: ExitStatus::default(),
                stdout: text.clone().into_bytes(),
                stderr: Vec::new(),
            })
        };
        karo_os::spawn::answering(Some(Rc::new(answers)));
    }

    fn file(&self, path: &str, text: &str) {
        let at = self.place.tree.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn commit(&self, what: &str) -> String {
        git(&self.place.tree, &["add", "."]).unwrap();
        git(&self.place.tree, &["commit", "-q", "-m", what]).unwrap();
        let said = git(&self.place.tree, &["rev-parse", "--short", "HEAD"]).unwrap();
        said.trim().to_owned()
    }

    fn add(&self, log: &str, v: &Value) {
        keep_at(&self.place.common.join("karo-events").join(log), v);
    }

    // The task `id` finished at `utc` with `turns` turns.
    fn finished(&self, feature: &str, id: &str, utc: &str, turns: u32) {
        let activity = json!({"review": 3, "filing": 1, "after a refusal or a red": 2});
        // the reviewer's turns are of no builder's paperwork
        let parts = json!([{"type": "builder", "activity": activity}, {"type": "spec-fidelity", "activity": {"review": 90, "after a refusal or a red": 90}}]);
        let v =
            json!({"utc": utc, "feature": feature, "tasks": [id], "turns": turns, "parts": parts});
        self.add("usage/usage.jsonl", &v);
    }

    // A line of the step `step` in the tree `tree` from the minute `at` after seven, a minute long.
    fn line(&self, (task, tree): (&str, &str), step: &str, at: u32, more: &Value) {
        let mut v = json!({"src": "rust", "step": step, "code": 0, "task": task, "clone": format!("/x/.worktrees/{tree}"),
            "t0": format!("2026-12-26T07:{at:02}:00.000Z"), "t1": format!("2026-12-26T07:{:02}:00.000Z", at + 1)});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        self.add("standalone-tasks.jsonl", &v);
    }

    // A commit on the branch checked out, landed there at `utc`; its full hash.
    fn lands(&self, path: &str, what: &str, utc: &str) -> String {
        self.file(path, &format!("// {what}\n"));
        git(&self.place.tree, &["add", "."]).unwrap();
        let mut c = Command::new("git");
        c.arg("-C").arg(&self.place.tree);
        c.args(["commit", "-q", "-m", what])
            .env("GIT_COMMITTER_DATE", utc);
        assert!(karo_os::spawn::output(&mut c).unwrap().status.success());
        self.tip()
    }

    fn tip(&self) -> String {
        let said = git(&self.place.tree, &["rev-parse", "HEAD"]).unwrap();
        said.trim().to_owned()
    }

    // A line of the lane's log.
    fn lane(&self, utc: &str, event: &str, more: &Value) {
        let mut v = json!({"utc": utc, "event": event, "tier": "check"});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        keep_at(&self.place.common.join("karo-lane/lane.jsonl"), &v);
    }

    // The snapshot `to` moved to `develop`, which stood at `from`.
    fn moves(&self, utc: &str, from: &str, to: &str) {
        self.lane(utc, "moved", &json!({"from": from, "snapshot": to}));
    }

    // A build of promotion's from the minute `at` after seven, `mins` long.
    fn promotes(&self, at: u32, mins: u32, units: &Value) {
        let end = format!("2026-12-26T07:{:02}:00.000Z", at + mins);
        let more = json!({"units": units, "t1": end, "make": "check-tier", "run": at});
        self.line(("", "check"), "build", at, &more);
    }

    fn look(&self, utc: &str) -> Value {
        run(&self.place, time(utc)).unwrap();
        rows(&self.place.common).pop().unwrap()
    }

    fn page(&self, utc: &str) -> String {
        std::fs::read_to_string(page_of(&self.place.common, utc)).unwrap()
    }

    fn cli(&self, words: &[&str]) -> (String, i32) {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        let r = cli(&words, &self.place);
        (r.stdout + &r.stderr, r.code)
    }
}

fn keep_at(at: &PathBuf, v: &Value) {
    let had = std::fs::read_to_string(at).unwrap_or_default();
    std::fs::write(at, format!("{had}{v}\n")).unwrap();
}

fn unit(name: &str, text: &str, profile: &str, secs: f64, why: &str) -> Value {
    json!({"crate": name, "kind": format!("lib-{name}"), "profile": profile, "features": [], "content": text, "secs": secs, "why": why})
}

// Three builds of `units` by another task, the first at the minute 1.
fn others(w: &World, units: &[Value]) {
    for at in 1..4 {
        w.line(("S9", "b1"), "build", at, &json!({"units": units}));
    }
}

// The night: S1 changed `low`, and paid for a moved `text` and an optimized guard crate too.
fn night(w: &World) -> String {
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.file("specs/open/S1.md", "its section\n");
    let commit = w.commit("S1: low does more");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let old = unit("karo_text", "a", "opt 0", 70.0, "none");
    w.line(("S9", "b1"), "build", 0, &json!({"units": [old]}));
    // the guard crate usually takes a third of what S1 paid; no other crate was built often enough to say
    others(w, &[unit("karo_guard", "f", "opt 2", 30.0, "none")]);
    let units = json!([
        unit("karo_text", "a", "opt 0", 70.0, "DeclaredFeaturesChanged"),
        unit("karo_guard", "g", "opt 2", 90.0, "none: same"),
        unit(
            "karo_low",
            "1",
            "opt 0",
            10.0,
            "file /x/.worktrees/b2/rust/gate/low/src/lib.rs"
        ),
        unit("karo_top", "t", "opt 0", 10.0, "dep karo_low"),
        unit("serde", "s", "opt 0", 10.0, "none"),
        json!({"crate": "cut_off"}),
    ]);
    w.line(("S1", "b2"), "build", 10, &json!({"units": units}));
    commit
}

fn figures(look: &Value) -> &Value {
    &look["tasks"][0]["figures"]
}

// Catches a hand-in whose subject names no task read as no change, a filing that names it taken in its place, and the close of its feature
// taken for its own commit.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_s_commit_is_told_by_the_file_it_closed() {
    let w = World::new("pace-closed");
    let tree = &w.place.tree;
    let (open, shut) = (
        "specs/open/standalone-tasks",
        "specs/closed/standalone-tasks",
    );
    let feature = "specs/open/features/529-learn/tasks";
    w.file(&format!("{open}/S1.md"), "its section\n");
    w.file(&format!("{feature}/F529.T6.md"), "its section\n");
    w.commit("498 T45 is S1: filed");
    for (from, to) in [
        (format!("{open}/S1.md"), shut.to_owned()),
        (format!("{feature}/F529.T6.md"), format!("{feature}/closed")),
    ] {
        std::fs::create_dir_all(tree.join(&to)).unwrap();
        let name = from.rsplit('/').next().unwrap();
        std::fs::rename(tree.join(&from), tree.join(&to).join(name)).unwrap();
    }
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    let own = w.commit("the parts are gone");
    std::fs::create_dir_all(tree.join("specs/closed/features")).unwrap();
    let [open, shut] = ["open", "closed"].map(|s| format!("specs/{s}/features/529-learn"));
    std::fs::rename(tree.join(open), tree.join(shut)).unwrap();
    w.commit("the feature closes");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    w.finished("529-learn", "T6", "2026-12-26T07:50:00Z", 20);
    let look = w.look(T0);
    for task in look["tasks"].as_array().unwrap() {
        assert_eq!(
            (&task["commit"], &task["files"], &task["crates"]),
            (&json!(own), &json!(1), &json!(1))
        );
    }
}

// Catches a task lost between two looks: finished just before the first, its line made whole after it, on the next day too.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_is_counted_in_the_look_its_line_was_made_whole_in() {
    let w = World::new("pace-whole");
    let short = json!({"utc": "2026-12-25T23:55:00Z", "feature": "standalone", "tasks": ["S1"]});
    w.add("usage/usage.jsonl", &short);
    let mut whole = short;
    whole["whole"] = "2026-12-26T00:07:00Z".into();
    whole["turns"] = 20.into();
    whole["parts"] = json!([{"type": "builder", "activity": {}}]);
    w.add("usage/usage.jsonl", &whole);
    let between = |from, to| finished::between(&w.place.common, (from, to));
    assert!(between("2026-12-25T20:00:00Z", "2026-12-26T00:00:00Z").is_empty());
    let next = between("2026-12-26T00:00:00Z", "2026-12-26T04:00:00Z");
    let said: Vec<_> = next.iter().map(|d| (d.name(), &*d.utc)).collect();
    let want = ("standalone S1".to_owned(), "2026-12-25T23:55:00Z");
    assert_eq!(said, [want]);
}

// Catches a task reopened days later told with the work of its first hand-in, which an earlier look counted: turns, paperwork and minutes.
// One that an eject took off `staging` stood for nothing, so its work stays.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_handed_in_again_days_later_is_told_by_what_came_since() {
    let w = World::new("pace-reopened");
    let row = |utc: &str, after: Value, turns: u32, paper: u32, wall: f64| {
        let parts = json!([{"type": "builder", "activity": {"filing": paper}}]);
        let minutes = json!({"wall": wall, "by": {"compile": wall}, "unattributed": 0.0});
        json!({"utc": utc, "after": after, "feature": "standalone", "tasks": ["S1"], "turns": turns, "parts": parts, "minutes": minutes})
    };
    let first = "2026-12-22T05:00:00Z";
    w.add("usage/usage.jsonl", &row(first, Value::Null, 84, 18, 36.0));
    let report = row("2026-12-22T05:15:00Z", json!(first), 6, 1, 1.0);
    w.add("usage/usage.jsonl", &report);
    let again = row("2026-12-26T07:50:00Z", Value::Null, 117, 22, 44.0);
    w.add("usage/usage.jsonl", &again);
    let of = || {
        let hours = ("2026-12-26T07:00:00Z", T0);
        let done = finished::between(&w.place.common, hours).pop().unwrap();
        let clock = done.clock.unwrap();
        (done.turns, done.of_builders.unwrap().0, clock.work)
    };
    assert_eq!(of(), (27.0, 3.0, 7.0));
    w.lands(
        "a",
        "eject: revert standalone-tasks S1 (abc) of snapshot abc - red",
        "2026-12-22T06:00:00Z",
    );
    assert_eq!(of(), (117.0, 22.0, 44.0));
}

// Catches a count made up for a row that does not tell a builder's turns from a reviewer's, and one row of two taken for the whole.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn paperwork_is_the_builders_own_and_untold_where_a_row_does_not_say() {
    let w = World::new("pace-paper");
    let hours = ("2026-12-26T07:00:00Z", T0);
    let of = || {
        finished::between(&w.place.common, hours)
            .pop()
            .unwrap()
            .of_builders
    };
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let later = json!({"after": T0, "utc": "2026-12-26T07:52:00Z", "feature": "standalone", "tasks": ["S1"], "turns": 3, "parts": [{"type": "builder", "activity": {"filing": 2, "after a refusal or a red": 1}}]});
    w.add("usage/usage.jsonl", &later);
    assert_eq!(of(), Some((6.0, 3.0)));
    let old = json!({"utc": "2026-12-26T07:55:00Z", "after": T0, "feature": "standalone", "tasks": ["S1"], "turns": 9, "parts": [{"type": "builder"}], "activity": {"review": {"turns": 9}}});
    w.add("usage/usage.jsonl", &old);
    assert_eq!(of(), None);
    assert!(figures(&w.look(T0))[PAPER].is_null());
}

// Catches the needless wakes and the right ones counted as one, their limit read for each alone, and a count that failed passed over in silence.
// Asserts TARGET_TIME_RATCHETED.turns_counted_in_two.
#[test]
fn the_session_s_turns_are_counted_in_two_and_held_to_one_limit() {
    let w = World::new("pace-turns");
    w.says("2026-12-26T05:00:00Z watchdog: 1 texts shown, 0 tool calls, NEEDED: a tree filled\n2026-12-26T05:10:00Z hook: 1 texts shown, 0 tool calls, NOT NEEDED: said before\n2026-12-26T05:20:00Z agent: 0 texts shown, 2 tool calls\n3 of the 3\nHELD 0 OF_GM 3\nNUMBER 2.5 WORK 5\n");
    let look = w.look(T0);
    let t = &look["turns"];
    assert_eq!(
        (&t["right"], &t["needless"], &t["unsaid"]),
        (&json!(1), &json!(1), &json!(1))
    );
    assert_eq!(look["past"], json!({turns::NAME: 0}));
    let page = w.page(T0);
    assert!(page.contains("1 wakes were right and 1 needless; it said nothing of 1"));
    assert!(page.contains("An hour: 2.5 now") && page.contains("a tree filled"));
}

// Catches an input that is gone for good passed over in silence because no figure is past its limit, and one filed at each look.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn an_input_gone_for_three_looks_is_filed_though_nothing_is_past() {
    let w = World::new("pace-lacks");
    w.says("");
    let filed = |utc: &str| {
        let look = w.look(utc);
        assert_eq!(look["past"], json!({}));
        let all = watch_filing::waiting(&w.place.common);
        (look["lacks"].as_array().unwrap().len(), all.len())
    };
    assert_eq!(filed("2026-12-25T20:00:00Z"), (2, 0));
    assert_eq!(filed("2026-12-26T00:00:00Z"), (2, 0));
    // builders at work and none in the log of finished tasks
    w.line(("S1", "b2"), "test", 1, &json!({}));
    assert_eq!(filed(T0), (3, 2));
    let title = watch_filing::waiting(&w.place.common)[1].title.clone();
    assert!(title.ends_with(", 3 times in a row") && title.contains("screen-turns"));
    assert!(line(rows(&w.place.common).last().unwrap()).contains("without the session's turns"));
    // a finished task with no commit, and the log of builds empty when it should not be
    std::fs::write(
        w.place.common.join("karo-events/standalone-tasks.jsonl"),
        "",
    )
    .unwrap();
    w.finished("standalone", "S7", "2026-12-26T09:00:00Z", 9);
    assert_eq!(filed("2026-12-26T12:00:00Z"), (4, 2));
}

// Catches a log that cannot be read taken for a quiet night, and a quiet night for a log that is gone.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_quiet_night_files_nothing_and_a_log_gone_in_one_is_filed() {
    let w = World::new("pace-quiet");
    let looks = |day: u32| {
        let row = |h| w.look(&format!("2026-12-{day}T{h}:00:00Z"))["lacks"].clone();
        ["04", "08", "12"].map(row)
    };
    let filed = || watch_filing::waiting(&w.place.common).len();
    let quiet = looks(26);
    assert!(quiet.iter().all(|l| *l == json!([])) && filed() == 0);
    std::fs::remove_dir_all(w.place.common.join("karo-events")).unwrap();
    let gone = looks(27);
    assert!(gone.iter().all(|l| l.as_array().unwrap().len() == 2) && filed() == 2);
}

// Catches an answer that names no task taken for one, a figure left unanswered passed over, and a mend that did not work passed as one that did.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_answers_are_kept_and_a_figure_without_one_is_asked_of_again() {
    let w = World::new("pace-answers");
    night(&w);
    w.look(T0);
    let log = w.t.path().join("reader.log");
    std::fs::write(&log, "Read.\n- moved-s: NOTE S1516 the base moved\n`compiled-before-s: TASK F529.T02, one cause`\noptimized-s: OUT of order\n").unwrap();
    let (said, code) = w.cli(&["answered", T0, log.to_str().unwrap()]);
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("moved-s: NOTE S1516 the base moved"));
    // the open task that a note names goes first and on the GM's list, once; a feature's is left to its feature
    // Asserts TARGET_TIME_RATCHETED.past_figure_worked.
    let raised = watch_filing::waiting(&w.place.common);
    let of = |f: &watch_filing::Filing| (f.into.clone(), f.first, f.listed);
    let raised: Vec<_> = raised.iter().map(of).collect();
    assert_eq!(raised, [("S1516".to_owned(), true, true)]);
    std::fs::remove_dir_all(w.place.common.join("karo-lane/to-file")).unwrap();
    assert_eq!(w.cli(&["answered", T0, log.to_str().unwrap()]).1, 0);
    assert!(watch_filing::waiting(&w.place.common).is_empty());
    let (report, _) = w.cli(&["report"]);
    assert!(report.contains("optimized-s: no answer, asked again at the next look"));
    assert!(report.contains("a change needs none, its limit is 60"));
    // the next page says what was answered, and that its task is closed and the figure no lower
    w.file("specs/closed/standalone-tasks/S1516.md", "done\n");
    w.commit("S1516 closed");
    let v = json!({"units": [unit("karo_text", "a", "opt 0", 99.0, "none")], "t0": "2026-12-26T10:00:00.000Z", "t1": "2026-12-26T10:02:00.000Z"});
    w.line(("S3", "light2"), "build", 1, &v);
    w.finished("standalone", "S3", "2026-12-26T11:00:00Z", 9);
    w.look("2026-12-26T12:00:00Z");
    let page = w.page("2026-12-26T12:00:00Z");
    let was = "NOTE S1516 the base moved (that task is closed since";
    assert!(page.contains(was) && page.contains("the oldest first: 70.0"));
    assert_eq!(w.cli(&["answered", "2026-12-25T00:00:00Z", ""]).1, 1);
    assert!(is_id("S1") && !is_id("S") && !is_id("T1") && !is_id("F1.S2"));
}

// Catches a limit that no longer grows with the change, and a settings file with a row cut short read as if it were whole.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_limits_are_the_settings_and_a_row_cut_short_is_refused() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let all = limits::read(Settings::Tree(&root)).unwrap();
    // each figure has its limit
    for &(name, _) in LIMITS {
        assert!(all.iter().any(|l| l.name == name), "{name}");
    }
    let turns = all.iter().find(|l| l.name == TURNS).unwrap();
    assert!(turns.at(10) > turns.at(0) && turns.words().contains("a file changed"));
    let w = World::new("pace-limits");
    for (text, why) in [
        ("[{\"name\":\"x\"}]", "lacks a field"),
        ("{}", "no list"),
        ("[", "EOF"),
    ] {
        w.file(".settings/pace.json", text);
        let (said, code) = w.cli(&["report"]);
        assert!(code == 1 && said.contains(why), "{said}");
    }
    std::fs::remove_file(w.place.tree.join(".settings/pace.json")).unwrap();
    assert_eq!(w.cli(&["look"]).1, 1);
    // `develop` has the whole file still, until it is gone there too
    assert_eq!(w.cli(&["keep"]).1, 0);
    w.commit("the limits are gone");
    let (said, code) = w.cli(&["keep"]);
    assert!(code == 1 && said.contains("pace.json"), "{said}");
}

// Catches a figure's sum printed where its mean a task is meant.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_report_says_the_last_looks_and_an_unknown_word_the_usage() {
    let w = World::new("pace-report");
    let look = |n: u32| json!({"utc": format!("2026-12-{n:02}T00:00:00Z"), "since": "x", "tasks": [{"figures": {MOVED: 61.0, WAIT: 4.0}}, {"figures": {WAIT: 4.0}}], "totals": {MOVED: 61.0, WAIT: 8.0}, "past": {MOVED: 1}, "turns": {"rate": 1.0}});
    for n in 1..=13 {
        keep(&w.place.common, &look(n)).unwrap();
    }
    let (said, _) = w.cli(&["report"]);
    assert!(said.starts_with("x to 2026-12-02"), "{said}");
    assert_eq!(
        line(&look(3)),
        "x to 2026-12-03T00:00:00Z: 2 tasks; a task, moved-s 30.5 ± 30.50 (past its limit in 1)  wait-s 4.0 ± 0.00  turns-an-hour 1.0"
    );
    let (said, code) = w.cli(&["look"]);
    assert!(code == 0 && said.contains("0 tasks"), "{said}");
    assert_eq!(w.cli(&["measured"]).1, 2);
    // hours gone by are read and nothing is kept
    let before = rows(&w.place.common).len();
    let (said, code) = w.cli(&["look", "2026-12-26T04:00:00Z", T0]);
    assert!(code == 0 && said.contains("# The look of 2026-12-26T08:00:00Z"));
    // the page says how busy the machine was before it lays a time to a task
    let load = "Before a time here is laid to a task: The machine before: not on record";
    assert!(said.contains(load), "{said}");
    assert_eq!(
        (rows(&w.place.common).len(), w.cli(&["look", "x", T0]).1),
        (before, 1)
    );
    std::fs::remove_dir_all(w.place.common.join("karo-lane")).unwrap();
    assert!(keep(&w.place.common, &look(1)).is_err());
    assert!(git(&w.t.path().join("none"), &["log"]).is_err());
}

// Catches tasks built at half the processor's speed set among the others with no word, a task that no sample covers put on a side, and a split told
// where all were built alike.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn the_figures_are_split_by_the_power_cap_the_tasks_were_built_under() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = root.ancestors().nth(4).unwrap().to_path_buf();
    let limits = limits::read(Settings::Tree(&root)).unwrap();
    let task = |cap: Value, moved: f64| json!({"cap_w": cap, "figures": {MOVED: moved}});
    let tasks = [
        task(json!(17.5), 60.0),
        task(json!(18.0), 30.0),
        task(json!(25.0), 9.0),
        task(Value::Null, 900.0),
    ];
    let mut row = json!({"tasks": tasks});
    row["by_cap"] = super::by_cap::read(&row, &limits);
    assert_eq!(
        row["by_cap"],
        json!({"low": 2, "high": 1, "figures": {MOVED: [45.0, 9.0]}})
    );
    let said = super::by_cap::part(&row);
    let held = said.contains("2 tasks were built at 20 W or less and 1 above it");
    assert!(held, "{said}");
    let held_2 = said.ends_with(&format!("| {MOVED} | 45.0 | 9.0 |\n"));
    assert!(held_2, "{said}");
    let alike = json!({"tasks": tasks[..2]});
    assert_eq!(super::by_cap::read(&alike, &limits), Value::Null);
    assert_eq!(super::by_cap::part(&alike), "");
}

// Catches a crate that stands on the one asked for only through another, or only by its tests, left out of its count, and a word that names no
// crate answered with a count of none.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered.
#[test]
fn the_crates_built_on_one_are_counted_through_others_and_by_their_tests_too() {
    let w = World::new("pace-users");
    let tests = "[package]\nname = \"karo_tests\"\n\n[dev-dependencies]\nkaro_top = \"1\"\n";
    w.file("rust/gate/tests/Cargo.toml", tests);
    w.commit("a crate whose tests alone stand on another");
    let (said, code) = w.cli(&["crate-users", "rust/shared/text/", "karo_top", "karo_guard"]);
    let text = "karo_text: 4 of 5 crates are built on it\n";
    let rest =
        "karo_top: 1 of 5 crates are built on it\nkaro_guard: 0 of 5 crates are built on it\n";
    assert_eq!((said, code), (format!("{text}{rest}"), 0));
    let (said, code) = w.cli(&["crate-users", "serde"]);
    assert_eq!(code, 1);
    assert!(said.contains("serde is no crate of rust/"), "{said}");
    assert!(w.cli(&["crate-users"]).0.contains("name one crate or more"));
}

// A log of nine thousand lines of days before the window, `last`, and then a build within it: the log's path, and where `last` stands.
fn long_log(w: &World, last: &[&str]) -> (PathBuf, u64) {
    let at = w.place.common.join("karo-events/standalone-tasks.jsonl");
    let line = |t: &str| {
        let more = "x".repeat(1000);
        format!("{{\"src\":\"rust\",\"step\":\"test\",\"t0\":\"{t}\",\"t1\":\"{t}\",\"t\":\"{t}\",\"only\":\"{more}\"}}\n")
    };
    let mut text = line("2026-12-20T00:00:00.000Z").repeat(9000);
    let before = text.len() as u64;
    for t in last {
        text += &line(t);
    }
    std::fs::write(&at, text).unwrap();
    w.line(("S1", "b2"), "build", 10, &json!({"units": []}));
    (at, before)
}

// Catches a log read from its beginning for the lines at its end, and a line of the window missed.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_long_log_is_read_from_where_its_lines_are_old() {
    let w = World::new("pace-long");
    let day = "2026-12-25T08:00:00Z";
    let (at, before) = long_log(&w, &[]);
    let from =
        karo_lane_facts::machine_load::ran::start(&mut std::fs::File::open(&at).unwrap(), day)
            .unwrap();
    assert!(from > 1 << 20 && from < before, "{from} of {before}");
    let window = (time(day), time(T0));
    let read = lines::read(&w.place.common, window);
    assert!(read.len() == 1 && read[0].is("build"));
    // an old line put in late, or a stretch whose first whole line is one, is no reason to stop there
    let late = ["2026-12-26T06:00:00.000Z", "2026-12-20T00:00:00.000Z"].repeat(4500);
    let (at, before) = long_log(&w, &late);
    let from =
        karo_lane_facts::machine_load::ran::start(&mut std::fs::File::open(&at).unwrap(), day)
            .unwrap();
    assert!(from < before, "{from} of {before}");
    assert_eq!(lines::read(&w.place.common, window).len(), 4501);
}

// Catches git asked for the files of commits that are none of the finished tasks'.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn only_the_finished_tasks_commits_are_read() {
    let w = World::new("pace-commits");
    w.file("a", "1");
    w.commit("S2: another's");
    w.file("b", "1");
    let own = w.commit("S1: its own");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let done = finished::between(&w.place.common, ("2026-12-26T07:00:00Z", T0));
    let on = ("develop", "2000-01-01T00:00:00Z");
    let none = finished::Closings::new();
    let of = |done| finished::commits(&w.place.common, on, (done, &none));
    let subject = "S1: its own".to_owned();
    assert_eq!(of(&done), Ok(vec![(own, subject, vec!["b".to_owned()])]));
    assert_eq!(of(&[]), Ok(vec![]));
}

// Would catch a commit that is a task's own passed over by the short way to it: named after another task, by the last of several ids, or closed under
// a subject that names none; and one of another feature's task of the same id, or that names but one of two, taken for its own.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_commit_is_found_to_be_each_task_s_that_owns_it() {
    let task = |feature: &str, ids: &[&str]| finished::Done {
        feature: feature.to_owned(),
        tasks: ids.iter().map(|id| (*id).to_owned()).collect(),
        utc: String::new(),
        turns: 0.0,
        tokens: None,
        of_builders: None,
        clock: None,
    };
    let done = [
        task("standalone", &["S1"]),
        task("534-validation", &["T1", "T2"]),
        task("535", &["T1"]),
    ];
    let files = ["S1.md", "F535.T1.md", "F534.T1.md"].map(str::to_owned);
    let closings = finished::Closings::from([("abcdef0".to_owned(), files.to_vec())]);
    let owners = finished::Owners::of(&done);
    let of = |hash, subject| Vec::<usize>::from_iter(owners.owning((hash, subject), &closings));
    assert_eq!(of("1", "S9, S1: two"), [0]);
    assert_eq!(of("1", "534 T2,T1 and S1: a mend"), [0, 1]);
    assert_eq!(of("1", "534 T1: one of two"), [0; 0]);
    assert_eq!(of("1", "a word on S1: and 535 T1"), [0]);
    assert_eq!(of("abcd", "words alone"), [0, 2]);
    assert_eq!(of("abce", "words alone"), [0; 0]);
}

// Would catch a commit that names its task as `F535.T1:` and leaves the task's file open passed over, and a subject with no colon that only
// files a task taken for its work.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_subject_s_f_number_names_the_feature() {
    let task = finished::Done {
        feature: "535-lanes".to_owned(),
        tasks: vec!["T1".to_owned()],
        utc: String::new(),
        turns: 0.0,
        tokens: None,
        of_builders: None,
        clock: None,
    };
    let done = [task];
    let none = finished::Closings::new();
    let owners = finished::Owners::of(&done);
    let of = |subject| Vec::<usize>::from_iter(owners.owning(("1", subject), &none));
    assert_eq!(of("F535.T1: its work"), [0]);
    assert_eq!(of("F534.T1: another feature's"), [0; 0]);
    assert_eq!(of("F535.T1 filed by a builder"), [0; 0]);
}

// Would catch a failure told without what failed, and a page that cannot be written passed over.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_failure_says_what_it_was() {
    let why = || std::io::Error::other("no room");
    assert_eq!(super::unstarted(why()), "git: no room");
    assert_eq!(
        super::unfiled(why()),
        "a filing could not be written: no room"
    );
    let dir = TempDir::new("pace-page");
    let said = super::write_page(dir.path(), String::new()).unwrap_err();
    assert!(said.contains("pace-page"), "{said}");
}

// Would catch the answers of a look that has scrolled off printed under no look.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_report_leaves_out_the_answers_of_the_looks_it_leaves_out() {
    let w = World::new("pace-report-old");
    let file = karo_text::names::lane_dir(&w.place.common).join(super::ROWS);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let old = json!({"answers": {"turns": "NOTE an old word"}});
    let rows: String = [json!({"utc": T0}), old]
        .into_iter()
        .chain(std::iter::repeat_n(json!({"utc": T0}), super::SHOWN + 1))
        .map(|r| format!("{r}\n"))
        .collect();
    std::fs::write(file, rows).unwrap();
    assert!(!super::report(&w.place).unwrap().contains("an old word"));
}

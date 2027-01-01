// The daily review is begun after about a day's worth of finished tasks, each agent its rows ask for is started and followed, and its answers are taken.

use karo_lane::tiers::{set, RUN_DISPATCH};
use karo_lane_facts::watch_filing::waiting;
use serde_json::{json, Value};

use super::super::restart::At;
use super::super::review::{in_flight, sweep, ASKED, BEGUN, CLOSED};
use super::super::ENDED;
use super::{repo, stand, Stand, BY};
use crate::dispatch::builder::SHELL;
use crate::dispatch::reap::REAP;
use crate::dispatch::PROGRAM;
use crate::{log, moves};

struct World {
    t: Stand,
    common: std::path::PathBuf,
}

impl World {
    fn new(tag: &str, script: &str) -> Self {
        let (t, common) = repo(tag);
        stand::script(&t.path().join("stub"), script);
        let shell = format!(
            "#!/bin/sh\necho \"$2\" >> '{}'\n",
            t.path().join("ran").display()
        );
        stand::script(&t.path().join("shell"), &shell);
        let w = Self { t, common };
        set(w.t.path(), RUN_DISPATCH, "runner", BY).unwrap();
        w.on(true);
        w
    }

    fn write(at: &std::path::Path, text: &str) {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn on(&self, on: bool) {
        let tree = karo_text::layout::Layout::from_common(&self.common).coordinator();
        let set = json!({"on": on, "least-hours": 12, "most-hours": 48, "days": 3});
        Self::write(
            &tree.join(".settings/process-review.json"),
            &set.to_string(),
        );
    }

    // `n` tasks finished at `utc`.
    fn finished(&self, utc: &str, n: usize) {
        for i in 0..n {
            let mv = json!({"move": ENDED, "task": format!("standalone {utc} {i}"), "owes": false});
            log::append(&self.common, utc, moves::MOVE, &mv).unwrap();
        }
    }

    fn row(&self, row: &Value) {
        Self::write(
            &self.common.join("karo-lane/process-review.jsonl"),
            &format!("{row}\n"),
        );
    }

    fn at(&self, now: &str) -> Vec<Value> {
        let of = |name: &str| Some(self.t.path().join(name).to_string_lossy().into_owned());
        let env = |k: &str| match k {
            PROGRAM => of("stub"),
            SHELL => of("shell"),
            "HOME" => of("home"),
            _ => None,
        };
        sweep(
            At {
                common: &self.common,
                env: &env,
                now,
            },
            &self.t.proc(),
        )
    }

    fn ran(&self) -> String {
        std::fs::read_to_string(self.t.path().join("ran")).unwrap_or_default()
    }

    // What a wake of the session would take now, each line once.
    fn woken(&self) -> Vec<String> {
        karo_lane::lane_wake::take_unread(&self.common)
    }

    fn living(&self) -> bool {
        in_flight(&log::read(&self.common), &self.t.proc())
    }

    // The transcript of the agent started by `mv`, which has used `used` tokens.
    fn used(&self, mv: &Value, used: u64) {
        let session = mv["session"].as_str().unwrap();
        let line = json!({"requestId": "r", "message": {"usage": {"input_tokens": 0, "output_tokens": 1, "cache_read_input_tokens": used - 1, "cache_creation_input_tokens": 0}}});
        let at = self
            .t
            .path()
            .join(format!("home/.claude/projects/a/{session}.jsonl"));
        Self::write(&at, &format!("{line}\n"));
    }
}

const ASKS: &str = "2030-12-26T12:00:00Z";

fn asks(share: Option<u64>) -> Value {
    json!({"run": ASKS, "n": 0, "ask": {"agent": "process-review", "say": "Read it.", "share": share}})
}

// Catches a run begun while it is off, for no finished task, within its hours, or before a day's worth is done; and one never begun on slow days.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_run_begins_after_a_days_worth_of_tasks() {
    let w = World::new("review-due", "#!/bin/sh\n");
    assert!(w.at("2030-12-24T00:00:00Z").is_empty());
    for day in ["22", "23", "24"] {
        w.finished(&format!("2030-12-{day}T12:00:00Z"), 4);
    }
    w.on(false);
    assert!(w.at("2030-12-25T00:00:00Z").is_empty());
    w.on(true);
    assert_eq!(w.at("2030-12-25T00:00:00Z")[0]["move"], BEGUN);
    assert!(w
        .ran()
        .starts_with("setsid -f nice -n 10 make -s process-review KEEP=1 > "));
    w.row(&json!({"run": "2030-12-25T00:00:01Z", "closed": true}));
    w.finished("2030-12-25T01:00:00Z", 3);
    assert!(w.at("2030-12-25T11:59:00Z").is_empty());
    assert!(w.at("2030-12-25T13:00:00Z").is_empty());
    w.finished("2030-12-25T13:30:00Z", 1);
    assert_eq!(w.at("2030-12-25T14:00:00Z")[0]["move"], BEGUN);
    w.row(&json!({"run": "2030-12-25T14:00:01Z", "closed": true}));
    w.finished("2030-12-25T15:00:00Z", 1);
    assert!(w.at("2030-12-26T10:00:00Z").is_empty());
    assert_eq!(w.at("2030-12-27T14:00:00Z")[0]["move"], BEGUN);
    assert!(waiting(&w.common).is_empty());
}

// Catches a run that stops halfway with nobody told.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_run_that_never_closed_is_filed_at_the_next_start() {
    let w = World::new("review-late", "#!/bin/sh\n");
    w.finished("2030-12-24T12:00:00Z", 1);
    w.at("2030-12-24T13:00:00Z");
    w.row(&json!({"run": "2030-12-24T13:00:01Z", "n": 0}));
    w.finished("2030-12-26T12:00:00Z", 1);
    assert_eq!(w.at("2030-12-26T13:00:00Z")[0]["move"], BEGUN);
    assert_eq!(waiting(&w.common)[0].mark, "the daily review does not end");
}

// Catches an agent started twice for one row, and answers handed on without the tokens they took.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks, POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_agent_a_row_asks_for_is_started_once_and_its_answers_taken() {
    let w = World::new("review-ask", "#!/bin/sh\necho 'T1: FINE no'\n");
    w.row(&asks(None));
    let asked = w.at("2030-12-26T12:01:00Z").remove(0);
    assert_eq!((&asked["move"], &asked["n"]), (&json!(ASKED), &json!(0)));
    w.used(&asked, 70);
    while w.living() {
        std::thread::yield_now();
    }
    let closed = w.at("2030-12-26T12:02:00Z").remove(0);
    assert_eq!(
        (&closed["move"], &closed["tokens"]),
        (&json!(CLOSED), &json!(70))
    );
    let log = asked["agent_log"].as_str().unwrap();
    assert!(w.ran().ends_with(&format!(
        "make process-review-answered RUN='{ASKS}' N=0 LOG='{log}' TOKENS=70 CAPPED=0\n"
    )));
    assert!(w.at("2030-12-26T12:03:00Z").is_empty());
}

// Catches a cheap agent left to spend what the others need, and one with no bound of tokens ended for them.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn an_agent_is_ended_at_its_share_and_one_without_by_its_time() {
    for (share, tag) in [(Some(100), "review-share"), (None, "review-time")] {
        let w = World::new(tag, "#!/bin/sh\nsleep 300\n");
        w.row(&asks(share));
        let asked = w.at("2030-12-26T12:01:00Z").remove(0);
        w.used(&asked, 99);
        assert!(w.living() && w.at("2030-12-26T12:02:00Z").is_empty());
        w.used(&asked, 100);
        if share.is_none() {
            assert!(w.at("2030-12-26T12:03:00Z").is_empty());
        }
        assert_eq!(w.at("2030-12-26T12:32:00Z")[0]["move"], REAP);
        assert!(!w.living());
    }
}

// Catches a run whose end nobody is told of, and one told again at the next sweep or by a runner started again.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks, COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_run_at_its_end_wakes_the_session_once_though_the_review_is_off() {
    let w = World::new("review-told", "#!/bin/sh\n");
    w.on(false);
    w.row(&json!({"run": ASKS, "n": 3}));
    w.at("2030-12-26T12:01:00Z");
    assert!(w.woken().is_empty());
    w.row(
        &json!({"run": ASKS, "n": 4, "closed": true, "tell": "RUN a: 2 findings; its page: /p.md"}),
    );
    w.at("2030-12-26T12:02:00Z");
    w.at("2030-12-26T12:03:00Z");
    assert_eq!(w.woken(), ["lane: the daily process review ended - tell the GM in a line of plain words: RUN a: 2 findings; its page: /p.md"]);
    w.row(&json!({"run": "2030-12-27T12:00:00Z", "closed": true, "tell": "RUN b"}));
    w.at("2030-12-27T12:02:00Z");
    assert!(w.woken()[0].ends_with("RUN b"));
}

// Catches a run that broke off, at its start or after an agent's answers, told of only when the next begins; and one still at work called broken off.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_run_that_broke_off_wakes_the_session_once() {
    let w = World::new("review-broke", "#!/bin/sh\n");
    let mv = |utc: &str, mv: &Value| log::append(&w.common, utc, moves::MOVE, mv).unwrap();
    mv("2030-12-25T12:00:00Z", &json!({"move": BEGUN}));
    w.at("2030-12-25T12:29:00Z");
    assert!(w.woken().is_empty());
    w.at("2030-12-25T12:31:00Z");
    w.at("2030-12-25T12:32:00Z");
    let said = w.woken();
    assert!(said.len() == 1 && said[0].contains("RUN 2030-12-25T12:00:00Z: it broke off"));
    mv("2030-12-26T11:59:59Z", &json!({"move": BEGUN}));
    w.row(&json!({"run": ASKS, "n": 1}));
    mv(
        "2030-12-26T12:10:00Z",
        &json!({"move": CLOSED, "run": ASKS, "n": 0}),
    );
    w.at("2030-12-26T13:00:00Z");
    assert!(w.woken().is_empty());
    mv(
        "2030-12-26T13:10:00Z",
        &json!({"move": CLOSED, "run": ASKS, "n": 1}),
    );
    w.at("2030-12-26T13:41:00Z");
    assert!(w.woken()[0].contains("process-review-2030-12-26T120000Z.md"));
}

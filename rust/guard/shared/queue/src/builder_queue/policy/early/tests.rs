// What a `run-early` move holds off, and till when.

use serde_json::json;

use super::*;

const AT: &str = "2026-12-21T02:12:00Z";

fn at(utc: &str) -> f64 {
    karo_os::iso::parse(utc).unwrap()
}

// No task landed.
fn none_landed(_: &str) -> bool {
    false
}

// A named time holds the task till it passes, said with the report's reason.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_named_time_holds_the_task_till_it_passes() {
    let m = json!({"utc": AT, "task": "499 T63", "why": "too early", "until": "2026-12-22T01:00Z"});
    let (e, lapses) = held(&m, at("2026-12-21T03:00:00Z"), &none_landed).unwrap();
    assert_eq!(lapses, Some(at("2026-12-22T01:00:00Z")));
    assert_eq!(
        (e.name.as_str(), e.why.as_str()),
        (
            "499 T63",
            "its run-list builder stopped before building (too early): held off not before 2026-12-22T01:00Z"
        )
    );
    assert!(held(&m, at("2026-12-22T01:00:01Z"), &none_landed).is_none());
}

// A named task holds it till that task is ticked; with a time too, till both have come.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_named_task_holds_it_till_that_task_lands() {
    let m = json!({"utc": AT, "task": "499 T62", "why": "waits", "after": "499 T56"});
    let now = at("2026-12-21T03:00:00Z");
    assert_eq!(held(&m, now, &none_landed).map(|(_, t)| t), Some(None));
    assert!(held(&m, now, &|t| t == "499 T56").is_none());
    let both = json!({"utc": AT, "task": "499 T65", "why": "a day", "until": "2026-12-22T01:08Z", "after": "499 T56"});
    let (e, _) = held(&both, now, &|_| true).unwrap();
    assert!(e
        .why
        .ends_with("not before 2026-12-22T01:08Z and until 499 T56 lands"));
    assert!(held(&both, at("2026-12-23T00:00:00Z"), &|_| true).is_none());
}

// A move that names no time and no task to wait for holds its task for [`EARLY_S`]; a move missing its own task or its own `utc`
// holds nothing.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn naming_neither_it_is_held_for_the_bound() {
    let m = json!({"utc": AT, "task": "499 T63"});
    let (e, lapses) = held(&m, at(AT) + EARLY_S - 1.0, &none_landed).unwrap();
    assert_eq!(lapses, Some(at(AT) + EARLY_S));
    assert!(e.why.contains(
        "(no reason given): held off not before 2026-12-21T06:12:00Z (no time or task named"
    ));
    assert!(held(&m, at(AT) + EARLY_S, &none_landed).is_none());
    assert!(held(&json!({"utc": AT}), at(AT), &none_landed).is_none());
    assert!(held(&json!({"task": "499 T63"}), at(AT), &none_landed).is_none());
}

// Several named hold it till the last of them lands, and a task built already is said as such.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn several_named_tasks_hold_it_till_the_last_lands() {
    let m = json!({"utc": AT, "task": "499 T62", "why": "waits", "built": true, "after": "499 T56, r7"});
    let (e, _) = held(&m, at(AT), &|t| t == "r7").unwrap();
    assert_eq!(
        e.why,
        "its run-list builder stopped with it built (waits): held off until 499 T56, r7 land"
    );
    assert!(held(&m, at(AT), &|t| t == "r7" || t == "499 T56").is_none());
}

// Would catch: S2648 of 2026-12-29, each held task's read asking git where `staging` stands again, 11 s of a runner's pass before it could
// fill a free place. The repository is asked no more for eight held tasks than for two, and each is held still.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn many_held_tasks_ask_git_no_more_than_a_few() {
    let clone = karo_os::testkit::clone_at("early-asks");
    let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
    let home = clone.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    for n in 1..=8 {
        let text = format!("---\nid: S{n}\ntitle: task {n}\ntype: Lane\ntouches: none\n---\n");
        std::fs::write(home.join(format!("S{n}.md")), text).unwrap();
    }
    git(&["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&[&who[..], &["commit", "-q", "-m", "tasks"]].concat());
    git(&["update-ref", *karo_text::names::STAGING, "HEAD"]);
    let lines: Vec<Value> = (1..=8)
        .map(|n| {
            let name = format!("standalone S{n}");
            let read = reads(&clone, &name);
            assert!(read.is_some());
            json!({"event": "move", "move": EARLY, "utc": AT, "task": name, "reads": read})
        })
        .collect();
    let asked = |lines: &[Value]| {
        let before = karo_os::spawn::SPAWNED.get();
        assert_eq!(standing_in(lines, &clone, at(AT)).len(), lines.len());
        karo_os::spawn::SPAWNED.get() - before
    };
    assert_eq!(asked(&lines[..2]), asked(&lines));
}

// Would catch: the holds read again by each asker of one status line, or kept over a hold written since within that line.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn the_holds_are_read_once_a_scope_until_the_log_grows() {
    let clone = karo_os::testkit::clone_at("early-kept");
    let common = clone.join(".git");
    let log = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let line = |task: &str| {
        let m = json!({"event": "move", "move": EARLY, "utc": AT, "task": task, "until": "2099-01-01T00:00Z"});
        format!("{m}\n")
    };
    std::fs::write(&log, line("499 T1")).unwrap();
    let held = || standing(&common, &clone, at(AT)).len();
    let _scope = crate::builder_queue::memo::Scope::begin();
    assert_eq!(held(), 1);
    let before = karo_os::spawn::SPAWNED.get();
    assert_eq!((held(), karo_os::spawn::SPAWNED.get()), (1, before));
    std::fs::write(&log, line("499 T1") + &line("499 T2")).unwrap();
    assert_eq!(held(), 2);
}

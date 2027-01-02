// What a `run-early` move holds off, and till when.

use serde_json::json;

use super::*;

const AT: &str = "2026-12-21T02:12:00Z";

fn at(utc: &str) -> f64 {
    karo_os::iso::parse(utc).unwrap()
}

// [`super::held`] of a move that waits for no estimate.
fn held(m: &Value, now: f64, landed: &dyn Fn(&str) -> bool) -> Option<Lapsing> {
    super::held(m, now, landed, &|_| true)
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
// fill a free place. The repository is asked no more for three held tasks than for one, and each is held still.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn many_held_tasks_ask_git_no_more_than_a_few() {
    if crate::testkit::ran_alone() {
        return;
    }
    let clone = karo_os::testkit::clone_at("early-asks");
    let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
    let home = clone.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    for n in 1..=3 {
        let text = format!("---\nid: S{n}\ntitle: task {n}\ntype: Lane\ntouches: none\n---\n");
        std::fs::write(home.join(format!("S{n}.md")), text).unwrap();
    }
    git(&["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&[&who[..], &["commit", "-q", "-m", "tasks"]].concat());
    git(&["update-ref", *karo_text::names::STAGING, "HEAD"]);
    let lines: Vec<Value> = (1..=3)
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
    asked(&lines); // the first reading of a commit lists its tasks, which the process keeps
    assert_eq!(asked(&lines[..1]), asked(&lines));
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

// Would catch: the runner asking git of every hold at each pick, or a hold kept past a new line, a branch that moved or its own end.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn the_runner_keeps_the_holds_until_the_log_a_branch_or_the_time_moves() {
    lasting::RUNNER.set(true);
    let clone = karo_os::testkit::clone_at("early-runner");
    let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let home = clone.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let file = |title: &str| {
        let text = format!("---\nid: S1\ntitle: {title}\ntype: Lane\ntouches: none\n---\n");
        std::fs::write(home.join("S1.md"), text).unwrap();
        git(&["add", "-A"]);
        git(&[&who[..], &["commit", "-q", "-m", "task"]].concat());
        git(&["update-ref", *karo_text::names::STAGING, "HEAD"]);
    };
    file("a task");
    git(&["update-ref", *DEVELOP, "HEAD"]);
    let common = clone.join(".git");
    let log = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let mv = |task: &str, more: Value| {
        let mut m = json!({"event": "move", "move": EARLY, "utc": AT, "task": task});
        let more = more.as_object().unwrap().clone();
        m.as_object_mut().unwrap().extend(more);
        let was = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{was}{m}\n")).unwrap();
    };
    let held = |now: f64| -> Vec<String> {
        let held = standing(&common, &clone, now).into_iter();
        held.map(|e| e.name).collect()
    };
    // one that names nothing, off when its task is edited, and one until a time
    mv(
        "standalone S1",
        json!({"reads": reads(&clone, "standalone S1")}),
    );
    assert_eq!(held(at(AT)), ["standalone S1"]);
    let before = karo_os::spawn::SPAWNED.get();
    assert_eq!(held(at(AT)), ["standalone S1"]);
    assert_eq!(karo_os::spawn::SPAWNED.get(), before);
    mv("499 T2", json!({"until": "2026-12-21T02:15:00Z"}));
    assert_eq!(held(at(AT)).len(), 2);
    assert_eq!(held(at("2026-12-21T02:15:00Z")), ["standalone S1"]);
    file("another task");
    assert_eq!(held(at(AT)), ["499 T2"]);
    // the bound's own second, within a minute already kept
    let end = at(AT) + EARLY_S;
    mv("499 T3", json!({"utc": "2026-12-21T02:12:30Z"}));
    assert_eq!(held(end + 10.0), ["499 T3"]);
    assert!(held(end + 30.0).is_empty());
}

// Would catch: the runner reading every list of a feature a hold waits for again after a move of `staging` that touched none of them, or a
// hold kept past its task's landing because the lists, or what `develop` ticks, were kept over their own move.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_hold_on_a_feature_s_task_ends_once_develop_ticks_it() {
    lasting::RUNNER.set(true);
    let clone = karo_os::testkit::clone_at("early-feature");
    let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let put = |feature: &str, text: &str, branches: &[&str]| {
        let dir = clone.join("specs/open/features").join(feature);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("tasks.md"), text).unwrap();
        git(&["add", "-A"]);
        git(&[&who[..], &["commit", "-q", "-m", "tasks"]].concat());
        for b in branches {
            git(&["update-ref", *b, "HEAD"]);
        }
    };
    let (staging, develop) = (*karo_text::names::STAGING, *DEVELOP);
    let m = json!({"event": "move", "move": EARLY, "utc": AT, "task": "462 T9", "after": "461 T1"});
    let held = || standing_in(std::slice::from_ref(&m), &clone, at(AT)).len();
    put("461-lane", "- [ ] T1 one\n", &[staging, develop]);
    assert_eq!(held(), 1);
    put("463-other", "- [ ] T1 other\n", &[staging]);
    assert_eq!(held(), 1);
    put("461-lane", "- [x] T1 one\n", &[staging]);
    assert_eq!((held(), held()), (1, 1));
    git(&["update-ref", develop, "HEAD"]);
    assert_eq!((held(), held()), (0, 0));
    lasting::RUNNER.set(false);
}

// Would catch: S2561's hold ended by the task it also named and S2588's by its bound, the GM having said nothing (2026-12-28), and the hold
// standing on past the line that lets the task start, or past its lift.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_wait_for_the_gm_s_word_ends_only_once_the_text_lets_the_task_start() {
    let title = "once the GM says so, and not before: x";
    let read = |text: &'static str| move |_: &str| Some((title.to_owned(), text.to_owned()));
    let m = json!({"utc": AT, "task": "standalone S1", "why": "waits", "after": "standalone S2", "reads": "a"});
    let e = gm_held(&m, &read("reworded")).unwrap();
    let held_2 = e.named && e.why.contains("held off for the GM's word");
    assert!(held_2, "{e:?}");
    assert!(gm_held(&m, &read("MAY START, by the GM")).is_none());
    let lift = json!({"utc": AT, "task": "standalone S1", "why": LIFTED, "until": AT});
    assert!(gm_held(&lift, &read("reworded")).is_none());
    assert!(gm_held(&json!({"utc": AT}), &read("")).is_none());
    assert!(gm_held(&json!({"utc": AT, "task": "standalone S1"}), &read("")).is_none());
}

// Catches a move whose reason says it waits for the GM's word dropped from the holds, or held only for the bound.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_move_that_waits_for_the_gm_is_among_the_holds() {
    let dir = karo_os::tempdir::TempDir::new("early-gm");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let m = json!({"utc": AT, "event": "move", "move": EARLY, "task": "standalone S1", "why": "it needs the GM's yes"});
    let held = standing_in(std::slice::from_ref(&m), &dir, at("2027-06-01T00:00:00Z"));
    assert!(held.len() == 1 && held[0].0.gm);
}

use serde_json::{json, Value};

use super::super::super::{enable, rows};
use karo_os::tempdir::TempDir;

// What a runner keeps of `log` beside the lane's log `lane`, each a list of lines given a time a minute after the line before: the
// first `old` of them in November, the rest in December.
fn kept(name: &str, (old, log): (usize, &[Value]), lane: &[Value]) -> Vec<Value> {
    let t = TempDir::new("tail-settled");
    let dir = karo_text::names::lane_dir(t.path());
    std::fs::create_dir_all(&dir).unwrap();
    let timed = |lines: &[Value], old: usize| -> String {
        let one = |(i, l): (usize, &Value)| {
            let mut l = l.clone();
            let month = if i < old { 11 } else { 12 };
            l["utc"] = json!(format!("2026-{month}-20T00:{i:02}:00Z"));
            format!("{l}\n")
        };
        lines.iter().enumerate().map(one).collect()
    };
    std::fs::write(dir.join("lane.jsonl"), timed(lane, lane.len())).unwrap();
    let file = if name == "lane.jsonl" {
        dir.join(name)
    } else {
        t.path().join(name)
    };
    std::fs::write(&file, timed(log, old)).unwrap();
    enable();
    let mut out = rows(&file).to_vec();
    for v in &mut out {
        v.as_object_mut().unwrap().shift_remove("utc");
    }
    out
}

// What is kept of the lane's `old` lines, those of today after them left off the answer.
fn lane(old: &[Value], today: &[Value]) -> Vec<Value> {
    let mut log = old.to_vec();
    log.extend_from_slice(today);
    // the cut asks promotion's last snapshot and move
    log.push(json!({"event": "snapshot", "tier": "check"}));
    log.push(json!({"event": "moved", "tier": "check"}));
    let mut out = kept("lane.jsonl", (old.len(), &log), &[]);
    out.truncate(out.len() - today.len() - 2);
    out
}

// What is kept of the pool's `old` lines, those of today after them left off the answer, beside the lane's log `lane`.
fn pool(old: &[Value], today: &[Value], lane: &[Value]) -> Vec<Value> {
    let log = [old, today].concat();
    let mut out = kept("builder-pool.log", (old.len(), &log), lane);
    out.truncate(out.len() - today.len());
    out
}

fn mv(mv: &str, task: &str) -> Value {
    json!({"event": "move", "move": mv, "task": task})
}

fn ended(task: &str, owes: bool) -> Value {
    json!({"event": "move", "move": "run-ended", "task": task, "owes": owes})
}

fn started() -> Value {
    mv("run-dispatch", "1 T99")
}

// Would catch: the moves of a task that ended owing nothing kept for good, or its end gone, which the daily review counts; and those gone of a task still owed, at work, held off,
// or moved since.
#[test]
fn a_finished_tasks_moves_go() {
    let told = |task: &str| json!({"event": "owed", "why": "run", "task": task});
    let of = |task: &str, owes| {
        vec![
            mv("run-refused", task),
            mv("run-dispatch", task),
            told(task),
            ended(task, owes),
        ]
    };
    let end = ended("1 T1", false);
    assert_eq!(lane(&of("1 T1", false), &[started()]), [end.clone()]);
    let named = [
        mv("run-built", "1 T1"),
        json!({"event": "owed", "why": "heartbeat"}),
    ];
    let all = [&named[..], &of("1 T1", false)].concat();
    assert_eq!(lane(&all, &[started()]), [&named[..], &[end]].concat());

    let stays = |old: &[Value], today: &[Value]| assert_eq!(lane(old, today), old);
    stays(&of("1 T1", true), &[started()]);
    stays(&of("1 T1", false), &[started(), mv("run-refused", "1 T1")]);
    stays(
        &[&[mv("run-early", "1 T2")], &of("1 T1,T2", false)[..]].concat(),
        &[started()],
    );
    let two = [&[mv("run-early", "1 T1,T2")], &of("1 T2", false)[..]].concat();
    stays(&two, &[started()]);
    // the newest start of any task is asked for
    stays(&of("1 T1", false), &[]);
}

// Would catch: a builder started again after a restart's review keeping its task's lines for good; or the review kept without the start that
// carried it out, which the runner would then carry out once more, or gone while its task is still owed.
#[test]
fn a_restart_review_goes_with_its_starts() {
    let verdict = json!({"event": "move", "move": "restart-verdict", "task": "1 T1", "of": "out", "verdict": "CONTINUE"});
    let mut again = mv("run-dispatch", "1 T1");
    again["resumes"] = json!("out");
    let of = |owes| {
        vec![
            mv("run-dispatch", "1 T1"),
            ended("1 T1", true),
            mv("restart-review", "1 T1"),
            verdict.clone(),
            mv("restart-override", "1 T1"),
            again.clone(),
            mv("restart-brief", "1 T1"),
            ended("1 T1", owes),
        ]
    };
    assert_eq!(lane(&of(false), &[started()]), [ended("1 T1", false)]);
    assert_eq!(lane(&of(true), &[started()]), of(true));
}

// What is kept of a task `task` started, ended owing something and named since by the newest start, beside the pool's hand-in of `detail`,
// given the time of the lane's line numbered `at`.
fn owing(task: &str, (at, detail): (usize, &str)) -> Vec<Value> {
    let t = TempDir::new("tail-settled-owing");
    let dir = karo_text::names::lane_dir(t.path());
    std::fs::create_dir_all(&dir).unwrap();
    let time = |month: u32, i: usize| json!(format!("2026-{month}-20T00:{i:02}:00Z"));
    let log = [
        (11, mv("run-dispatch", task)),
        (11, ended(task, true)),
        (11, mv("run-dispatch", task)),
        (11, ended(task, true)),
        (12, started()),
        (12, json!({"event": "snapshot", "tier": "check"})),
        (12, json!({"event": "moved", "tier": "check"})),
    ];
    let line = |(i, (month, l)): (usize, &(u32, Value))| {
        let mut l = l.clone();
        l["utc"] = time(*month, i);
        format!("{l}\n")
    };
    let text: String = log.iter().enumerate().map(line).collect();
    std::fs::write(dir.join("lane.jsonl"), text).unwrap();
    let done = json!({"event": "done", "detail": detail, "utc": time(11, at)});
    let brief = json!({"event": "brief", "detail": task, "kind": "\"done\"", "utc": time(11, 9)});
    std::fs::write(
        t.path().join("builder-pool.log"),
        format!("{done}\n{brief}\n"),
    )
    .unwrap();
    enable();
    let rows = rows(&dir.join("lane.jsonl"));
    rows[..rows.len() - 3].to_vec()
}

// Would catch: the moves of a task handed in by a builder that ended owing the session something kept for good, or its last end gone; and
// those gone of a task whose last builder handed nothing in, another task's hand-in or an earlier builder's taken for its own.
#[test]
fn a_task_handed_in_goes_though_its_end_owed_something() {
    for (task, detail) in [("1 T1,T2", "1 T1,T2"), ("main r9 (repair r9)", "main r9")] {
        let kept = owing(task, (2, detail));
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0]["utc"], "2026-11-20T00:03:00Z");
    }
    assert_eq!(owing("1 T1", (1, "1 T1")).len(), 4);
    assert_eq!(owing("1 T1", (3, "1 T10")).len(), 4);
}

// Would catch: a repair's last owed line gone, or the one that stands behind a line put off or waiting for its start.
#[test]
fn a_repairs_last_owed_line_stays() {
    let owed = |n: u32, more: &Value| {
        let mut v = json!({"event": "owed", "batch": "b1", "repair": "r1", "n": n});
        v.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        v
    };
    let plain = |n| owed(n, &json!({}));
    let unbuilt = owed(2, &json!({"why": "fixup-unbuilt"}));
    let waits = owed(4, &json!({"starting": true}));
    let put_off = owed(5, &json!({"deferred": true}));
    let old = [
        plain(1),
        unbuilt.clone(),
        plain(3),
        waits.clone(),
        put_off.clone(),
    ];
    assert_eq!(lane(&old, &[]), [unbuilt, plain(3), waits, put_off]);
}

// Would catch: an open batch's owed line gone, or that of one still named since the cut.
#[test]
fn an_ended_batchs_owed_lines_go() {
    let owed = json!({"event": "owed", "batch": "b1", "line": "x"});
    let end = |event: &str| json!({"event": event, "batch": "b1"});
    let open = json!({"event": "stop", "batch": "b1", "open": true});
    for event in ["landed", "stop"] {
        assert_eq!(lane(&[owed.clone(), end(event)], &[]), [end(event)]);
        let old = [owed.clone(), end(event)];
        assert_eq!(lane(&old, &[end("eject")]), old);
    }
    assert_eq!(lane(&[owed.clone(), open.clone()], &[]), [owed, open]);
}

fn of(event: &str, detail: &str) -> Value {
    json!({"event": event, "tree": "/w/b1", "detail": detail})
}

// Would catch: a hold's lines kept after its tree is taken again, its last hold's lines gone, a repair's take for a new hold, and a hand-in
// gone or an unread event kept.
#[test]
fn a_hold_goes_once_its_tree_is_taken_again() {
    let hold = |t: &str| {
        [
            of("take", t),
            of("brief", t),
            of("done", t),
            of("release", t),
        ]
    };
    let prewarm = json!({"event": "prewarm", "tree": "/w/b1"});
    let old = [&hold("1 T1")[..], &[prewarm], &hold("1 T2")[..]].concat();
    let done = of("done", "1 T1");
    assert_eq!(
        pool(&old, &[json!({"event": "pin"})], &[]),
        [&[done.clone()], &hold("1 T2")[..]].concat()
    );
    assert_eq!(
        pool(&old, &[of("take", "1 T3")], &[]),
        [done, of("done", "1 T2")]
    );
    let mut grown = of("take", "1 T2");
    grown["grown"] = json!(true);
    assert_eq!(pool(&hold("1 T2"), &[grown], &[]), hold("1 T2"));
}

// Would catch: the end of a hold's builder or its release by hand kept after the tree is taken again, or gone while the hold or a repair's stands.
#[test]
fn a_builders_end_goes_with_its_hold() {
    let hold = [
        of("take", "1 T1"),
        of("brief", "1 T1"),
        of("builder-ended", "1 T1"),
        of("hand-release", "1 T1"),
    ];
    assert_eq!(pool(&hold, &[of("take", "1 T2")], &[]), [Value::Null; 0]);
    assert_eq!(pool(&hold, &[json!({"event": "pin"})], &[]), hold);
    let mut repair = hold.clone();
    repair[1]["repair"] = json!("r1");
    assert_eq!(pool(&repair, &[of("take", "1 T2")], &[]), repair[1..]);
}

// Would catch: every promotion and every word of empty places kept for good, or the last of either gone, which a runner asks for.
#[test]
fn the_last_of_a_kind_stays() {
    let promoted = |id: &str| json!({"event": "promoted", "tier": "check", "id": id});
    let places = |n: u32| json!({"event": "move", "move": "run-places", "empty": n});
    let old = [
        promoted("check-1"),
        places(1),
        places(2),
        promoted("check-2"),
    ];
    assert_eq!(lane(&old, &[]), old[2..]);
    assert_eq!(lane(&old, &[places(3)]), old[3..]);
}

// Would catch: the events that only reports count kept in a runner's rows.
#[test]
fn what_only_reports_read_goes() {
    let old = ["hand-in-conflict", "priority", "memory-refused"].map(|e| of(e, "1 T1"));
    assert_eq!(pool(&old, &[of("pin", "")], &[]), [Value::Null; 0]);
}

// Would catch: a repair's or a build half's brief gone, or the lines that end its hold, so that a later hand-in reads as its; and a brief gone
// of a task held off.
#[test]
fn a_repairs_hold_stays_to_the_next_brief() {
    for more in [json!({"repair": "r1"}), json!({"kind": "build-half"})] {
        let mut brief = of("brief", "1 T1");
        brief
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        let stays = [
            brief,
            of("release", "1 T1"),
            of("take", "1 T2"),
            of("brief", "1 T2"),
        ];
        let old = [&[of("take", "1 T1")], &stays[..], &[of("release", "1 T2")]].concat();
        assert_eq!(pool(&old, &[of("take", "1 T3")], &[]), stays);
    }
    let brief = of("brief", "1 T1,T2");
    let held = [mv("run-early", "1 T2")];
    assert_eq!(
        pool(&[brief.clone()], &[of("take", "1 T3")], &held),
        [brief]
    );
}

// Would catch: a log that is not there, or a cut asked of another kept log, taken for one with lines to leave out.
#[test]
fn another_log_is_cut_by_nothing() {
    use super::super::Cut;
    let t = TempDir::new("tail-settled-none");
    assert!(Cut::of(&t.path().join("builder-pool-built.jsonl")).is_none());
    assert!(Cut::of(&t.path().join("builder-pool.log")).is_none());
}

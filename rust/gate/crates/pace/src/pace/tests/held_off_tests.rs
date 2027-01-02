// A task rightly put aside, whose minutes are no time lost between two builders.

use serde_json::{json, Value};

use super::super::git;
use super::super::held_off::UNNAMED_S;
use super::super::minutes::{BETWEEN, HELD_OFF};
use super::{keep_at, line, World, T0};

fn at(clock: &str) -> String {
    format!("2026-12-26T{clock}:00Z")
}

// A world on `staging`, beside a `develop`, where the task `id` of `feature` finished with `between` minutes between its builders.
fn world(tag: &str, tasks: &[(&str, &str, f64)]) -> World {
    let w = World::new(tag);
    git(&w.place.tree, &["checkout", "-q", "-b", "staging"]).unwrap();
    for (feature, id, between) in tasks {
        let by = json!({"compile": 5.0, "idle: between two builders": between});
        w.add("usage/usage.jsonl", &json!({"utc": at("07:50"), "feature": feature, "tasks": [id], "turns": 9,
            "parts": [{"type": "builder", "activity": {}}], "minutes": {"wall": between + 5.0, "by": by, "unattributed": 0.0}}));
    }
    w
}

fn early(w: &World, clock: &str, task: &str, more: &Value) {
    let mut v = json!({"move": "run-early", "task": task});
    for (k, x) in more.as_object().unwrap() {
        v[k] = x.clone();
    }
    w.lane(&at(clock), "move", &v);
}

fn brief(w: &World, clock: &str, detail: &str, repair: &Value) {
    let v = json!({"utc": at(clock), "event": "brief", "detail": detail, "repair": repair});
    keep_at(&w.place.common.join("builder-pool.log"), &v);
}

// The minutes lost and those held off of each task of the look `row`.
fn split(row: &Value) -> Vec<(f64, f64)> {
    let of = |t: &Value, k: &str| t["figures"][k].as_f64().unwrap().round();
    let all = row["tasks"].as_array().unwrap();
    all.iter()
        .map(|t| (of(t, BETWEEN), of(t, HELD_OFF)))
        .collect()
}

// Catches S1092's three days told as lost, S2465's real wait hidden or taken for a hold, the wait for a builder after the time a hold names
// left out too, a hold that goes on past the brief or the lift that ended it, and a repair's brief taken for the task's own.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_held_off_is_not_lost_between_two_builders() {
    let all = ["S1", "S2", "S3", "S4", "S5", "S6"].map(|id| ("standalone", id, 300.0));
    let w = world("pace-held-off", &all);
    let until = |clock: &str| json!({"until": at(clock)});
    early(&w, "01:00", "standalone S1", &until("05:00"));
    brief(&w, "02:00", "standalone S1", &json!("r7"));
    brief(&w, "06:00", "standalone S1", &Value::Null);
    // S2 was never held; S3 was briefed while its hold stood
    early(&w, "01:00", "standalone S3", &until("23:00"));
    brief(&w, "02:00", "standalone S3,S9", &Value::Null);
    // one that names nothing stands for its bound
    early(&w, "01:00", "standalone S4", &json!({}));
    early(
        &w,
        "01:00",
        "standalone S5",
        &json!({"after": "standalone S99"}),
    );
    early(&w, "01:30", "standalone S5", &until("01:30"));
    // no more than lay between its builders, and none after its hand-in
    early(&w, "01:00", "standalone S6", &until("23:00"));
    let look = w.look(T0);
    let bound = UNNAMED_S / 60.0;
    let held = [240.0, 0.0, 60.0, bound, 30.0, 300.0];
    assert_eq!(split(&look), held.map(|h| (300.0 - h, h)));
    assert!(
        line(&look).contains("held-off-min 145.0"),
        "{}",
        line(&look)
    );
    let page = w.page(T0);
    let has = "- left out of it: standalone S1 was held off for 240.0\n";
    assert!(page.contains(has), "{page}");
    assert!(!page.contains("standalone S2 was held off"), "{page}");
}

// Catches a hold ended as its task is closed on `staging`, before a builder can use it, one that names two ended by the first, and a wait
// written by a hand-in left unseen.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_hold_for_a_task_ends_once_develop_holds_it() {
    let w = world(
        "pace-held-for",
        &[("standalone", "S1", 400.0), ("523-x", "T45", 400.0)],
    );
    let base = w.lands(
        "specs/open/standalone-tasks/S7.md",
        "S7 filed",
        &at("00:10"),
    );
    w.lands(
        "specs/open/features/523-x/tasks/F523.T20.md",
        "T20 filed",
        &at("00:20"),
    );
    early(
        &w,
        "01:00",
        "standalone S1",
        &json!({"after": "standalone S7, 523 T20"}),
    );
    w.lands(
        "a.md",
        "waits: 523 T45 on T20, its tree freed",
        &at("01:30"),
    );
    let closes = |path: &str, clock: &str| {
        std::fs::remove_file(w.place.tree.join(path)).unwrap();
        w.lands(&format!("{clock}.md"), "closed", &at(clock))
    };
    let one = closes("specs/open/standalone-tasks/S7.md", "02:00");
    let two = closes("specs/open/features/523-x/tasks/F523.T20.md", "03:00");
    w.moves(&at("00:15"), &base, &base);
    w.moves(&at("02:30"), &base, &one);
    w.moves(&at("04:00"), &one, &two);
    git(&w.place.tree, &["branch", "-f", "develop", &two]).unwrap();
    assert_eq!(split(&w.look(T0)), [(220.0, 180.0), (250.0, 150.0)]);
}

// SLOW: each way onto `develop` is told by the shape of git's history alone, so the test needs the merges of a real one
// Catches a hold told on till the next move though the task it waits for was on `develop` before: laid there by a commit of the lane's own or by a
// `laid` line, put there as a mend, or moved there by hand; and one ended by a closing that was taken out again, or by what a mend left behind.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_hold_for_a_task_ends_when_its_closing_is_laid_onto_develop() {
    let tasks = ["S1", "S2", "S3", "S4", "S5", "S6"].map(|id| ("standalone", id, 400.0));
    let w = world("pace-held-laid", &tasks);
    let tree = &w.place.tree;
    let own = |n: usize| format!("specs/open/standalone-tasks/S{n}.md");
    for n in 11..=16 {
        w.file(&own(n), &format!("// S{n}\n"));
    }
    let base = w.lands("a.md", "filed", &at("00:10"));
    for n in 1..=6 {
        let on = json!({"after": format!("standalone S{}", n + 10)});
        early(&w, "01:00", &format!("standalone S{n}"), &on);
    }
    let closes = |n: usize, what: &str, clock: &str| {
        std::fs::remove_file(tree.join(own(n))).unwrap();
        w.lands(&format!("{}.md", clock.replace(':', "-")), what, &at(clock))
    };
    let on = |branch: &str| git(tree, &["checkout", "-q", branch]).unwrap();
    let merges = |what: &str, clock: &str| {
        git(tree, &["merge", "-q", "--no-commit", "--no-ff", "develop"]).unwrap();
        w.lands(&format!("{}.md", clock.replace(':', "-")), what, &at(clock))
    };
    git(tree, &["branch", "-f", "develop", &base]).unwrap();
    // S11: a commit of the lane's own, beside `staging`'s
    let first = closes(11, "S11 dropped", "01:30");
    on("develop");
    let laid = format!("file-staged: staging's {first} laid onto develop {base}, records alone");
    closes(11, &laid, "02:00");
    on("staging");
    merges("file-staged: develop's tip taken into staging", "02:05");
    // S12: a `laid` line
    let second = closes(12, "S12 dropped", "02:10");
    w.lane(&at("02:30"), "laid", &json!({"snapshot": second}));
    // S16's closing waits while the mend that closes S13 goes ahead of it
    closes(16, "S16: done", "02:35");
    let third = closes(13, "S13: a mend", "02:40");
    w.lane(&at("03:00"), "develop-fix", &json!({"change": third}));
    // S14: moved by hand, told by the merge alone
    on("develop");
    closes(14, "S14: done", "03:10");
    on("staging");
    merges(
        "take develop: the fixed promotion merged into staging",
        "03:30",
    );
    // S15: taken out, and closed again
    let out = closes(15, "S15: done", "03:40");
    w.file(&own(15), "// S15\n");
    let back = w.lands("b.md", "eject: revert S15", &at("03:50"));
    w.lane(
        &at("03:50"),
        "revert",
        &json!({"reverted": out, "to": back}),
    );
    w.moves(&at("04:00"), &base, &back);
    let last = closes(15, "S15: mended", "04:10");
    w.moves(&at("05:00"), &back, &last);
    git(tree, &["branch", "-f", "develop", &last]).unwrap();
    let held = [60.0, 90.0, 120.0, 150.0, 240.0, 180.0];
    assert_eq!(split(&w.look(T0)), held.map(|h| (400.0 - h, h)));
}

// Catches a hold told on past a change of the task's text, which lifts it in the queue, one ended by a note folded into the text or by a change
// that its move kept nothing to tell by, and one that waits for a lane repair told on past the repair's landing, its moot
// close, or for as long as no log says what became of it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_hold_ends_where_the_queue_would_end_it() {
    let tasks = ["S1", "S2", "S3", "S4", "S5"].map(|id| ("standalone", id, 400.0));
    let w = world(
        "pace-held-ends",
        &[&tasks[..], &[("523-x", "T45", 400.0)]].concat(),
    );
    let own = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    let theirs = "specs/open/features/523-x/tasks/F523.T45.md";
    let base = w.lands(&own("S1"), "S1 filed", &at("00:10"));
    w.lands(&own("S2"), "S2 filed", &at("00:11"));
    w.lands(theirs, "T45 filed", &at("00:12"));
    let kept = |on: &str| json!({"until": at("23:00"), "reads": on});
    early(&w, "01:00", "standalone S1", &kept("a"));
    early(&w, "01:00", "standalone S2", &json!({"until": at("05:00")}));
    early(&w, "01:00", "standalone S3", &json!({"after": "r7"}));
    early(&w, "01:00", "standalone S4", &json!({"after": "r8"}));
    early(&w, "01:00", "standalone S5", &json!({"after": "r9"}));
    early(&w, "01:00", "523 T45", &kept("b"));
    let moot = json!({"utc": at("01:45"), "event": "moot", "repair_of": "r8", "moot": "on main"});
    keep_at(&w.place.common.join("builder-pool.log"), &moot);
    w.file(&own("S1"), "      folded in: a note\n// S1 filed\n");
    let note = w.lands("b.md", "S1 noted", &at("02:00"));
    w.lands(&own("S1"), "S1 reworded", &at("03:00"));
    w.lands(&own("S2"), "S2 reworded", &at("03:00"));
    w.lands(
        "specs/open/features/523-x/tasks/F523.T46.md",
        "T46 filed",
        &at("03:10"),
    );
    w.lands(theirs, "T45 reworded", &at("04:00"));
    // the first commit handed in for the repair was not its last
    for commit in [&base, &note] {
        let v = json!({"utc": at("02:10"), "event": "done", "repair_of": "r7", "commit": commit});
        keep_at(&w.place.common.join("builder-pool.log"), &v);
    }
    w.moves(&at("01:30"), &base, &base);
    w.moves(&at("02:30"), &base, &note);
    let held = [120.0, 240.0, 90.0, 45.0, 0.0, 180.0];
    assert_eq!(split(&w.look(T0)), held.map(|h| (400.0 - h, h)));
}

// Catches S2561's hold for the GM's word ended by the task it also named, S2588's by its bound or by a change of the text that did not let
// it start, one told by the title alone missed, and either told on past the line that lets the task start.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_hold_for_the_gm_s_word_lasts_until_the_text_lets_the_task_start() {
    let tasks = ["S1", "S2"].map(|id| ("standalone", id, 900.0));
    let w = world("pace-held-gm", &tasks);
    let own = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    let titled = "title: once the GM says so, and not before: x";
    let base = w.lands(&own("S1"), "S1 filed", &at("00:10"));
    w.lands(&own("S2"), &format!("\n{titled}"), &at("00:11"));
    let said = json!({"why": "the GM has not said so", "after": "standalone S7", "reads": "a"});
    early(&w, "01:00", "standalone S1", &said);
    early(
        &w,
        "01:00",
        "standalone S2",
        &json!({"why": "its condition is not met"}),
    );
    w.lands(&own("S1"), "S1 reworded", &at("03:00"));
    w.lands(&own("S1"), "S1\nMAY START, by the GM", &at("07:00"));
    w.lands(&own("S2"), &format!("\n{titled}\nMAY START"), &at("07:30"));
    w.moves(&at("01:30"), &base, &base);
    let held = [360.0, 390.0];
    assert_eq!(split(&w.look(T0)), held.map(|h| (900.0 - h, h)));
}

// Catches the bound of a hold that names nothing moved in the queue and not here.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_bound_is_the_queue_s_own() {
    let at = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../guard/shared/queue/src/builder_queue/policy/early.rs"
    );
    let text = std::fs::read_to_string(at).unwrap();
    assert!(text.contains("pub const EARLY_S: f64 = 4.0 * 3600.0;"));
    assert!((UNNAMED_S - 14_400.0).abs() < 0.1);
}

fn pool(w: &World, clock: &str, event: &str, task: &str, commit: &str) {
    let v = json!({"utc": at(clock), "event": event, "detail": task, "commit": commit});
    keep_at(&w.place.common.join("builder-pool.log"), &v);
}

// Catches each wait that nothing was waiting for a builder in told as lost, a repair's own wait from its filing left out, a hand-in whose repair
// no log files left out, the rest of a
// task left open told as held, a wait with a place empty left out of a queue's turn, and a real wait told as held.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_other_waits_are_not_lost_between_two_builders() {
    let all =
        ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9"].map(|id| ("standalone", id, 300.0));
    let w = world("pace-other-waits", &all);
    let knob = |to: &str| json!({"knob": "run-dispatch", "to": to});
    w.lane(&at("01:00"), "knob", &knob("session"));
    w.lane(&at("02:00"), "knob", &knob("runner"));
    let places = |empty: u32, why: &str| json!({"move": "run-places", "empty": empty, "why": why});
    w.lane(
        &at("03:00"),
        "move",
        &places(1, "held under the pool's pause (the cap)"),
    );
    w.lane(&at("03:15"), "move", &places(1, "the pool is paused"));
    w.lane(&at("03:30"), "move", &places(1, ""));
    // every place taken for 20 minutes of S5's wait and 30 of S7's
    w.lane(&at("06:10"), "move", &places(0, ""));
    w.lane(&at("06:30"), "move", &places(1, ""));
    w.lane(&at("07:00"), "move", &places(0, ""));
    w.lane(&at("07:30"), "move", &places(2, ""));
    // S4's and S8's files go with their hand-ins; S9's stays
    let file = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    for id in ["S4", "S9"] {
        w.lands(&file(id), "filed", &at("00:10"));
    }
    std::fs::remove_file(w.place.tree.join(file("S4"))).unwrap();
    let closed = w.lands("S4-done.md", "S4 done", &at("00:20"));
    let open = w.lands("S9-half.md", "S9 half done", &at("00:21"));
    w.lane(&at("05:00"), "eject", &json!({"repair": "r7"}));
    let none = Value::Null;
    let gap = |task: &str, event: &str, from: &str, to: &str, repair: &Value| {
        pool(&w, from, event, task, &closed);
        brief(&w, to, task, repair);
    };
    gap("standalone S1", "release", "00:30", "02:30", &none);
    gap("standalone S2", "release", "02:45", "03:45", &none);
    gap("standalone S3", "done", "04:00", "06:00", &json!("r7"));
    gap("standalone S4", "done", "04:00", "05:00", &none);
    gap("standalone S5", "light-back", "06:00", "07:00", &none);
    gap("standalone S6", "release", "07:30", "07:45", &none);
    early(&w, "06:30", "standalone S7", &json!({"until": at("07:00")}));
    gap("standalone S7", "release", "06:30", "07:40", &none);
    gap("standalone S8", "done", "04:00", "05:00", &json!("r9"));
    pool(&w, "04:00", "done", "standalone S9", &open);
    brief(&w, "05:00", "standalone S9", &none);
    let want = [
        (240, 60),
        (270, 30),
        (240, 60),
        (240, 60),
        (280, 20),
        (300, 0),
        (240, 60),
        (300, 0),
        (300, 0),
    ];
    let want = want.map(|(lost, held)| (f64::from(lost), f64::from(held)));
    assert_eq!(split(&w.look(T0)), want);
}

// Catches 532 T26: a wait written on `staging` ended seconds on by the `run-early` hold that the same stop logged, and that one by a change of text.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_written_wait_is_not_ended_by_the_early_hold_after_it() {
    let w = world("pace-written-wait", &[("standalone", "S1", 300.0)]);
    let own = "specs/open/standalone-tasks/S1.md";
    w.lands(own, "S1 filed", &at("00:10"));
    w.lands(
        "a.md",
        "waits: standalone S1 on S7, its tree freed",
        &at("01:00"),
    );
    early(
        &w,
        "01:01",
        "standalone S1",
        &json!({"why": "", "reads": "a"}),
    );
    w.lands(own, "S1 retold", &at("01:05"));
    brief(&w, "03:00", "standalone S1", &Value::Null);
    assert_eq!(split(&w.look(T0)), [(180.0, 120.0)]);
}

// Catches a hold of `make pool-hold` or `make run-stop` told as lost, one counted while its builder was still at work, the queue after its lift
// left out too, and one never lifted going on past the task's brief.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_hold_the_pools_log_tells_as_set_is_not_lost_between_two_builders() {
    let all = ["S1", "S2", "S3"].map(|id| ("standalone", id, 300.0));
    let w = world("pace-held-set", &all);
    let pool = |clock: &str, v: Value| {
        let mut v = v;
        v["utc"] = json!(at(clock));
        keep_at(&w.place.common.join("builder-pool.log"), &v);
    };
    let release =
        |clock: &str, task: &str| pool(clock, json!({"event": "release", "detail": task}));
    let held = |clock: &str, event: &str, task: &str| {
        pool(clock, json!({"event": event, "names": [task]}))
    };
    // set while its builder was at work, lifted an hour before its brief
    held("00:30", "hold-set", "standalone S1");
    release("01:00", "standalone S1");
    held("03:00", "hold-lifted", "standalone S1");
    brief(&w, "04:00", "standalone S1", &Value::Null);
    // S2 has a lift alone; S3's hold has none
    release("01:00", "standalone S2");
    held("03:00", "hold-lifted", "standalone S2");
    brief(&w, "04:00", "standalone S2", &Value::Null);
    release("01:00", "standalone S3");
    held("02:00", "hold-set", "standalone S3");
    brief(&w, "03:00", "standalone S3", &Value::Null);
    release("03:30", "standalone S3");
    brief(&w, "05:00", "standalone S3", &Value::Null);
    let held = [120.0, 0.0, 60.0];
    assert_eq!(split(&w.look(T0)), held.map(|h| (300.0 - h, h)));
}

// Catches a hold of a whole feature or of `make pool-hold CATEGORY=` told as lost time (S3766), and one of two holds of a task ended by the
// other's lift.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_whole_features_hold_and_a_categorys_are_not_lost_between_two_builders() {
    let all = [("417", "T1", 300.0), ("standalone", "S1", 300.0)];
    let w = world("pace-held-whole", &all);
    let pool = |clock: &str, mut v: Value| {
        v["utc"] = json!(at(clock));
        keep_at(&w.place.common.join("builder-pool.log"), &v);
    };
    for task in ["417 T1", "standalone S1"] {
        pool("01:00", json!({"event": "release", "detail": task}));
        brief(&w, "04:00", task, &Value::Null);
    }
    pool("01:00", json!({"event": "hold-set", "names": ["417"]}));
    pool("02:00", json!({"event": "hold-lifted", "names": ["417"]}));
    let lane = |event: &str, names: Value| json!({"event": event, "category": "type:Lane", "names": names});
    pool("01:00", lane("hold-category-set", json!(["standalone S1"])));
    // another hold's lift, which ends nothing of the category's
    pool(
        "01:30",
        json!({"event": "hold-lifted", "names": ["standalone S1"]}),
    );
    pool("03:00", lane("hold-category-lifted", json!([])));
    let held = [60.0, 120.0];
    assert_eq!(split(&w.look(T0)), held.map(|h| (300.0 - h, h)));
}

// Catches the days a task lay outside the designated work told as lost (S3805), a wait inside it told as held off, be it in by its name, its
// feature, an earlier brief or another's sake, and a repair's wait left out.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn time_outside_the_designated_work_is_not_lost_between_two_builders() {
    // each task's brief an hour on or more, what it says, and the minutes held off
    let cases = [
        // named as it waited, and not at all
        ("standalone", "S1", "04:00", json!("designated"), 120.0),
        ("standalone", "S2", "04:00", json!("outside"), 180.0),
        // its feature named at the setting
        (
            "530",
            "T1",
            "04:00",
            json!("of feature 530, designated"),
            0.0,
        ),
        // for the sake of one named at 02:00, of one never named, and by a mark no log dates
        (
            "standalone",
            "S3",
            "04:00",
            json!("come of standalone S8"),
            60.0,
        ),
        (
            "standalone",
            "S4",
            "04:00",
            json!("standalone S8 waits on it"),
            60.0,
        ),
        (
            "standalone",
            "S5",
            "04:00",
            json!("come of standalone S99"),
            0.0,
        ),
        (
            "standalone",
            "S6",
            "04:00",
            json!("a complaint of the GM's waits on it"),
            0.0,
        ),
        // briefed after the end at 05:00, and under the next designation, whose names are its own
        ("standalone", "S7", "05:30", Value::Null, 240.0),
        ("standalone", "S9", "07:00", json!("designated"), 270.0),
    ];
    let all = cases.clone().map(|(f, id, ..)| (f, id, 400.0));
    let more = ["S10", "S11", "S12"].map(|id| ("standalone", id, 400.0));
    let w = world("pace-outside", &[&all[..], &more[..]].concat());
    let pool = |clock: &str, mut v: Value| {
        v["utc"] = json!(at(clock));
        keep_at(&w.place.common.join("builder-pool.log"), &v);
    };
    let set = |clock: &str, what: &str, names: &str| {
        pool(
            clock,
            json!({"event": "designated", "what": what, "detail": names}),
        );
    };
    let started = |clock: &str, task: &str, why: &Value, repair: &Value| {
        pool(
            clock,
            json!({"event": "brief", "detail": task, "designated": why, "repair": repair}),
        );
    };
    let none = Value::Null;
    // an end with nothing standing
    set("00:10", "ended", "");
    set("00:30", "set", "530, standalone S77");
    started("00:40", "standalone S10", &json!("come of a repair"), &none);
    for (feature, id, ..) in &cases {
        pool(
            "01:00",
            json!({"event": "release", "detail": format!("{feature} {id}")}),
        );
    }
    for (_, id, _) in more {
        pool(
            "01:00",
            json!({"event": "release", "detail": format!("standalone {id}")}),
        );
    }
    set("02:00", "set", "standalone S8");
    set("03:00", "set", "standalone S1, standalone S8");
    for (feature, id, to, why, _) in cases.iter().filter(|c| c.2 < "05:00") {
        started(to, &format!("{feature} {id}"), why, &none);
    }
    started("04:00", "standalone S10", &json!("come of a repair"), &none);
    started(
        "04:00",
        "standalone S11",
        &json!("an owed repair"),
        &json!("r5"),
    );
    // one of two briefed together, the other named at 02:00
    started("04:00", "standalone S12, S8", &json!("designated"), &none);
    set("05:00", "ended", "");
    started("05:30", "standalone S7", &none, &none);
    set("06:00", "set", "standalone S78");
    set("06:30", "set", "standalone S9");
    started("07:00", "standalone S9", &json!("designated"), &none);
    let held = cases.iter().map(|c| c.4).chain([0.0, 0.0, 60.0]);
    let want: Vec<(f64, f64)> = held.map(|h| (400.0 - h, h)).collect();
    assert_eq!(split(&w.look(T0)), want);
}

// Catches the word a brief says of work outside changed in the queue crate alone.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_word_for_outside_is_the_queues_own() {
    let at = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../guard/shared/queue/src/builder_queue/policy/designated.rs"
    );
    let text = std::fs::read_to_string(at).unwrap();
    for said in [
        "pub const OUTSIDE: &str = \"outside\";",
        "format!(\"come of {name}\")",
        "format!(\"{name} waits on it\")",
    ] {
        assert!(text.contains(said), "{said}");
    }
}

// How many a whole command, a call and a stage worked on, where their own lines do not say.

use serde_json::{json, Value};

use super::super::day::{begins, Row};
use super::{moment, World, DAY};

const PAIR: &str = "* of one or two loaves";

// A timed line of `make`'s step, `from` to `to` seconds after the day began.
fn line(make: &str, step: &str, (from, to): (f64, f64), more: &Value) -> String {
    let at = |s: f64| moment(begins(DAY - 1) + s);
    let mut v = json!({"ev": "Phase", "src": "shop", "step": step, "t0": at(from), "t1": at(to), "t": at(to), "code": 0, "make": make, "clone": "/a", "run": 1, "sid": "s"});
    for (k, x) in more.as_object().unwrap() {
        v[k] = x.clone();
    }
    v.to_string()
}

fn baked(make: &str, at: f64, loaf: &str, more: &Value) -> String {
    let mut v = more.clone();
    v["loaves"] = json!([loaf]);
    line(make, "bake", (at, at + 1.0), &v)
}

fn per(kept: &[Row], step: &str) -> Option<f64> {
    let row = kept.iter().find(|r| r.step == step).unwrap();
    row.per.get(PAIR).copied()
}

fn cpu(kept: &[Row], step: &str) -> Option<f64> {
    kept.iter().find(|r| r.step == step).unwrap().cpu
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the case of F537.T27: `promotion-fix:run` of 34 crates held to the time of two. Also a crate counted twice that two lines name, one whose
// kept result alone was read counted as worked on, another run's or tree's crates counted, those of an earlier run that had the same number (`check-tier` 3732544), and a long list counted by the names kept of it.
#[test]
fn a_whole_command_is_of_what_its_steps_worked_on() {
    let mut w = World::new("steps-worked");
    for loaf in ["rye", "oat", "bun", "rye"] {
        w.events.push(baked("dough", 5.0, loaf, &json!({})));
    }
    let shelf: Vec<String> = (0..20).map(|i| format!("loaf{i}")).collect();
    w.events.extend([
        line("dough", "shelf", (1.0, 2.0), &json!({"loaves": shelf})),
        baked("dough", 5.0, "pie", &json!({"run": 2})),
        baked("dough", 5.0, "tart", &json!({"clone": "/b"})),
        line("dough", "all", (0.0, 30.0), &json!({})),
        line("feast", "bake", (1.0, 2.0), &json!({"loaves": shelf})),
        line("feast", "all", (0.0, 30.0), &json!({})),
        line("idle", "all", (0.0, 30.0), &json!({})),
        // the same number again, hours later, of a run that worked on nothing
        baked("again", 5.0, "rye", &json!({})),
        line("again", "all", (36000.0, 36030.0), &json!({})),
        line("lone", "bake", (0.0, 30.0), &json!({"run": ""})),
    ]);
    w.write();
    w.says(&[]);
    let kept = w.kept();
    assert_eq!(per(&kept, "dough:all"), Some(20.0));
    assert_eq!(per(&kept, "feast:all"), Some(3.0));
    assert_eq!(per(&kept, "idle:all"), None);
    assert_eq!(per(&kept, "again:all"), None);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a call that sat through the end of a run counted as of nothing, its tests being over, and one that counts another session's run or an earlier one.
#[test]
fn a_call_is_of_what_the_run_it_sat_through_worked_on() {
    let mut w = World::new("steps-worked-call");
    for loaf in ["rye", "oat", "bun", "pie"] {
        w.events.push(baked("dough", 5.0, loaf, &json!({})));
        let other = json!({"run": 2, "sid": "other"});
        w.events
            .push(baked("dough", 605.0, &format!("{loaf}2"), &other));
        w.events
            .push(baked("dough", 9.0, &format!("{loaf}3"), &json!({"run": 3})));
    }
    w.events.extend([
        line("dough", "all", (0.0, 620.0), &json!({})),
        line(
            "dough",
            "all",
            (0.0, 620.0),
            &json!({"run": 2, "sid": "other"}),
        ),
        line("dough", "all", (0.0, 20.0), &json!({"run": 3})),
        // the number of the run sat through, of an earlier day's
        baked("dough", -4000.0, "old", &json!({})),
        line("dough", "all", (-4010.0, -3990.0), &json!({})),
        json!({"ev": "PostToolUse", "t": moment(begins(DAY - 1) + 620.0), "sid": "s", "id": "a", "make": "dough", "ms": 20000}).to_string(),
    ]);
    w.write();
    w.says(&[]);
    assert_eq!(per(&w.kept(), "make:dough"), Some(10.0));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch `make:format` counted as of nothing (run 2783929): the line of the whole command ends before the formatter begins. Also the crates of
// another session's run in the same minute counted.
#[test]
fn a_call_is_of_what_was_done_in_it_outside_any_whole() {
    let mut w = World::new("steps-worked-bare-call");
    for loaf in ["rye", "oat", "bun", "pie"] {
        let other = json!({"run": 2, "sid": "other"});
        w.events.extend([
            baked("dough", 605.0, loaf, &json!({})),
            baked("dough", 605.0, &format!("{loaf}2"), &other),
        ]);
    }
    w.events.extend([
        line("dough", "all", (600.0, 601.0), &json!({})),
        json!({"ev": "PostToolUse", "t": moment(begins(DAY - 1) + 620.0), "sid": "s", "id": "a", "make": "dough", "ms": 20000}).to_string(),
    ]);
    w.write();
    w.says(&[]);
    assert_eq!(per(&w.kept(), "make:dough"), Some(10.0));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch `promotion:rust-changed` of 33 crates held to the time of two, one that counts the run before it or the crates of two trees together, and a
// repair's run counted by the tier's own command.
#[test]
fn a_stage_is_of_what_its_command_worked_on_meanwhile() {
    let mut w = World::new("steps-worked-stage");
    for loaf in ["rye", "oat", "bun", "pie"] {
        w.events.extend([
            baked("fair", 700.0, loaf, &json!({})),
            baked("fair", 500.0, &format!("{loaf}2"), &json!({})),
        ]);
    }
    // it ends within the second that the stage's line was written in
    for loaf in ["nut", "fig"] {
        w.events
            .push(baked("fair", 1199.5, loaf, &json!({"run": 2})));
        w.events
            .push(baked("fair", 700.0, loaf, &json!({"clone": "/b"})));
    }
    w.events
        .push(baked("patch", 2000.0, "rye", &json!({"run": 3})));
    w.events.push(baked("fair", 2000.0, "oat", &json!({})));
    for loaf in ["a", "b", "c", "d"] {
        w.events
            .push(baked("patch", 2000.0, loaf, &json!({"run": 3})));
    }
    w.write();
    let ran = |to: f64, more: Value| {
        let mut v = json!({"utc": super::stamp(begins(DAY - 1) + to), "event": "run", "tier": "taste", "id": "t-1", "code": 0, "minutes": 10.0, "checks": [{"target": "salt", "code": 0, "minutes": 2.0}]});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    let mended = json!({"mend": "r1", "checks": [{"target": "sugar", "code": 0, "minutes": 1.0}]});
    w.put(
        "git/karo-lane/lane.jsonl",
        &format!("{}\n{}\n", ran(1200.0, json!({})), ran(2400.0, mended)),
    );
    w.says(&[]);
    let kept = w.kept();
    assert_eq!(per(&kept, "tasting:salt"), Some(40.0));
    assert_eq!(per(&kept, "tasting:sugar"), Some(24.0));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the case of F537.T28: a build of nine changed crates held to the time of one. Also what was made only because of another counted as changed, a
// library and its program counted as two, and the tool's own build counted to the followed command that it was made for.
#[test]
fn a_build_is_of_what_it_made_for_a_reason_of_its_own() {
    let mut w = World::new("steps-worked-built");
    let made = |what: &str, why: &str| json!({"what": what, "for": why});
    let nine: Vec<Value> = (0..9)
        .map(|i| made(&format!("pan{i}"), "file x"))
        .chain([
            made("pan0", "file x"),
            made("lid", "with pan0"),
            json!({"what": "old"}),
        ])
        .collect();
    w.events.extend([
        line("dough", "forge", (0.0, 30.0), &json!({"made": nine})),
        line(
            "fair",
            "forge",
            (0.0, 30.0),
            &json!({"made": [made("lid", "with pan0")]}),
        ),
        line(
            "feast",
            "forge",
            (0.0, 30.0),
            &json!({"made": nine, "loaves": ["rye"]}),
        ),
        line("oven", "forge", (0.0, 30.0), &json!({"made": nine})),
    ]);
    w.write();
    w.says(&[]);
    let kept = w.kept();
    assert_eq!(per(&kept, "dough:forge"), Some(6.667));
    assert_eq!(per(&kept, "fair:forge"), None);
    assert_eq!(per(&kept, "feast:forge"), Some(30.0));
    assert_eq!(per(&kept, "oven:forge"), Some(6.667));
    assert_eq!(per(&kept, "make:oven"), None);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch `make:format` of many crates held to the time of one, and a step that one command alone is counted by counted in any other.
#[test]
fn a_step_may_count_for_one_command_alone() {
    let mut w = World::new("steps-worked-one");
    let loaves = json!({"loaves": ["rye", "oat", "bun", "pie"]});
    for make in ["trim", "fair"] {
        w.events.extend([
            line(make, "cut", (1.0, 2.0), &loaves),
            line(make, "all", (0.0, 30.0), &json!({})),
        ]);
    }
    w.write();
    w.says(&[]);
    let kept = w.kept();
    assert_eq!(per(&kept, "trim:all"), Some(15.0));
    assert_eq!(per(&kept, "fair:all"), None);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the case of F537.T29: `check-tier:run` of 92 hook suites held to the time of one changed crate. Also a suite run twice counted twice, a run that picked
// suites and ran none left among those of crates, and any other command told apart.
#[test]
fn a_whole_command_of_the_other_kind_of_work_is_a_step_of_its_own() {
    let mut w = World::new("steps-worked-kinds");
    for guest in ["ann", "bob", "cid", "ann"] {
        for make in ["feast", "fair"] {
            let serve = line(make, "serve", (1.0, 2.0), &json!({"what": guest}));
            w.events.push(serve);
        }
    }
    let run = |n: u32| json!({"run": n});
    w.events.extend([
        line("feast", "all", (0.0, 30.0), &json!({})),
        line("feast", "seat", (101.0, 102.0), &run(2)),
        line("feast", "all", (100.0, 130.0), &run(2)),
        baked("feast", 201.0, "rye", &run(3)),
        line("feast", "all", (200.0, 230.0), &run(3)),
        line("fair", "all", (0.0, 30.0), &json!({})),
    ]);
    w.write();
    w.says(&[]);
    let kept = w.kept();
    let row = |step: &str| kept.iter().find(|r| r.step == step).unwrap();
    let guests = |step: &str| row(step).per.get("a guest").copied();
    assert_eq!((row("feast:all").runs, guests("feast:all")), (1, None));
    assert_eq!(row("feast:all-of-guests").runs, 2);
    assert_eq!(guests("feast:all-of-guests"), Some(10.0));
    assert_eq!(guests("fair:all"), Some(10.0));
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a tier's checks told as of unknown kind though their line says what they computed, and a whole run told by some of its checks alone.
#[test]
fn a_tier_s_checks_say_what_they_computed() {
    let mut w = World::new("steps-worked-tier-cpu");
    w.events.push(baked("dough", 5.0, "rye", &json!({})));
    w.write();
    let ran = |to: f64, checks: Value| json!({"utc": super::stamp(begins(DAY - 1) + to), "event": "run", "tier": "taste", "id": "t-1", "code": 0, "minutes": 10.0, "checks": checks});
    let salt = json!({"target": "salt", "code": 0, "minutes": 2.0, "cpu": 90.0});
    let sugar = json!({"target": "sugar", "code": 0, "minutes": 1.0, "cpu": 30.5});
    let old = json!({"target": "sugar", "code": 0, "minutes": 1.0});
    let lines = [
        ran(1200.0, json!([salt, sugar])),
        ran(2400.0, json!([salt, old])),
        ran(3600.0, json!([])),
    ];
    w.put(
        "git/karo-lane/lane.jsonl",
        &lines.map(|l| format!("{l}\n")).concat(),
    );
    w.says(&[]);
    let kept = w.kept();
    assert_eq!(cpu(&kept, "tasting:salt"), Some(180.0));
    assert_eq!(cpu(&kept, "tasting:sugar"), Some(30.5));
    assert_eq!(cpu(&kept, "tasting:run"), Some(120.5));
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a call told as of unknown kind though its command's own line says what it computed, and one given the seconds of another session's run, of
// an earlier run, of the program that ended first, or of a run that was a small part of it, by which it would be one that waits.
#[test]
fn a_call_says_what_its_command_s_own_run_computed() {
    let mut w = World::new("steps-worked-call-cpu");
    let all = |make: &str, span: (f64, f64), run: i32, sid: &str, cpu: f64| {
        let more = json!({"run": run, "sid": sid, "cpu": cpu});
        line(make, "all", span, &more)
    };
    let call = |make: &str, id: &str, to: f64| {
        json!({"ev": "PostToolUse", "t": moment(begins(DAY - 1) + to), "sid": "s", "id": id, "make": make, "ms": 20000}).to_string()
    };
    w.events.extend([
        all("dough", (601.0, 603.0), 1, "s", 1.0),
        all("dough", (600.5, 619.0), 1, "s", 15.0),
        all("dough", (600.0, 620.0), 2, "other", 99.0),
        all("dough", (500.0, 519.0), 3, "s", 77.0),
        all("dough", (601.0, 719.0), 4, "s", 66.0),
        call("dough", "a", 620.0),
        all("feast", (601.0, 611.0), 5, "s", 9.0),
        call("feast", "b", 620.0),
        call("idle", "c", 620.0),
    ]);
    w.write();
    w.says(&[]);
    let kept = w.kept();
    assert_eq!(cpu(&kept, "make:dough"), Some(15.0));
    assert_eq!(cpu(&kept, "make:feast"), None);
    assert_eq!(cpu(&kept, "make:idle"), None);
}

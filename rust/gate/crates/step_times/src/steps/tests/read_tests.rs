use serde_json::json;

use super::super::day::begins;
use super::{moment, stamp, Row, World, DAY};

fn of<'a>(rows: &'a [Row], step: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.step == step)
        .unwrap_or_else(|| panic!("no {step}"))
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a program that knows our own commands alone, a line that is no step counted as one, and a followed run told by its calls.
#[test]
fn a_made_up_project_s_steps_are_read_from_its_own_logs() {
    let mut w = World::new("steps-read");
    let day = DAY - 1;
    let at = |s: f64| begins(day) + s;
    w.runs(day, 6, 2.0, &json!({"cpu": 1.5}));
    w.runs(
        day,
        1,
        900.0,
        &json!({"code": 2, "run": "late", "fallback": true}),
    );
    w.runs(day, 1, 9.0, &json!({"src": "note"}));
    w.runs(day, 1, 9.0, &json!({"make": "", "asleep": 4}));
    w.runs(
        day,
        1,
        4.0,
        &json!({"step": "bake", "loaves": ["rye"], "make": "oven", "run": 7}),
    );
    w.runs(
        day,
        1,
        10.0,
        &json!({"step": "cool", "loaves": ["a", "b"], "make": "oven", "run": 7, "code": 1}),
    );
    w.runs(
        day,
        1,
        3.0,
        &json!({"step": "bake", "loaves": ["rye"], "part": "crust"}),
    );
    w.runs(DAY, 1, 5.0, &json!({"step": "of-today"}));
    let call = |more: serde_json::Value| {
        let mut v = json!({"t": moment(at(50.0)), "sid": "s", "ev": "PostToolUse", "id": "a", "make": "sweep", "ms": 5000});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        v.to_string()
    };
    w.events.extend([
        call(json!({})),
        call(json!({"id": "b", "ms": 1, "bg": "x"})),
        call(json!({"id": "b", "ev": "BgEnd", "t0": moment(at(10.0)), "exit": 1})),
        call(json!({"id": "c", "makes": ["sweep", "mop"]})),
        call(json!({"id": "d", "make": "oven"})),
        call(json!({"id": "e", "ms": "none"})),
        call(json!({"id": "f", "t": "no time"})),
        json!({"ev": "Phase", "src": "shop", "step": "woke", "t": stamp(at(5.0))}).to_string(),
        json!({"ev": "Phase", "src": "shop", "step": "", "t0": stamp(at(5.0)), "t1": stamp(at(6.0)), "t": stamp(at(6.0))}).to_string(),
        "{\"ev\":\"Phase\",\"cut".to_owned(),
        "{\"ev\":\"Other\"}".to_owned(),
    ]);
    w.write();
    std::fs::create_dir_all(w.at("git/karo-events/folder.jsonl")).unwrap();
    let ran = json!({"utc": stamp(at(1200.0)), "event": "run", "tier": "taste", "id": "t-1", "code": 1, "minutes": 10.0, "checks": [{"target": "salt twice", "code": 0, "minutes": 2.0}, {"code": 0}]});
    let other = json!({"utc": stamp(at(1200.0)), "event": "run", "tier": "weigh", "minutes": 1.0});
    w.put(
        "git/karo-lane/lane.jsonl",
        &format!("{ran}\n{other}\n{{\"event\":\"moved\"}}\n"),
    );
    let row = |event: &str, guard: &str, secs: &str| {
        format!("{}\t{event}\t{guard}\t{secs}\ts\t/shop\n", stamp(at(600.0)))
    };
    let old = row("Stop", "(all)", "0.5").replace(&stamp(at(600.0)), "2025-01-01T00:00:00Z");
    let rows = [
        row("Stop", "(all)", "0.5"),
        row("Stop", "lock-up", "0.4"),
        row("Stop", "lock-up/door", "0.3"),
        row("Prompt", "bell", "4"),
        row("Stop", "bell", "x"),
        old,
    ];
    w.put("hooks/stop-timing.tsv", &(rows.concat() + "short\n"));

    let said = w.says(&["TEXT=1"]);
    assert!(
        said.contains("LEFT 1 times of hooks whose quick runs keep none")
            && said.contains("LEFT 1 lines of the event logs")
    );
    assert!(said.contains("folder.jsonl"));
    let kept = w.kept();
    let names: Vec<&str> = kept.iter().map(|r| r.step.as_str()).collect();
    assert_eq!(
        names,
        [
            "dough:bake",
            "dough:knead",
            "hook:Stop",
            "hook:lock-up",
            "loaf:rye",
            "make:oven",
            "make:sweep",
            "oven:bake",
            "oven:cool",
            "shop:knead",
            "tasting:run",
            "tasting:salt"
        ]
    );
    let knead = of(&kept, "dough:knead");
    assert_eq!(
        (knead.runs, knead.judged, knead.red, knead.median, knead.cpu),
        (7, 6, 1, Some(2.0), Some(9.0))
    );
    assert_eq!(
        (knead.waited, knead.slow, knead.slow_s, knead.longest),
        (0.857, 1, 898.0, 900.0)
    );
    assert_eq!(
        knead.slowest,
        [format!("900.0 s to {} (run late)", stamp(at(900.0)))]
    );
    // the first line of the followed run to its last, which was red, and the most loaves of any
    let oven = of(&kept, "make:oven");
    assert_eq!(
        (oven.runs, oven.longest, oven.red, oven.judged),
        (1, 10.0, 1, 0)
    );
    assert_eq!(
        (
            of(&kept, "shop:knead").median,
            of(&kept, "loaf:rye").per["a loaf"]
        ),
        (Some(5.0), 4.0)
    );
    let sweep = of(&kept, "make:sweep");
    assert_eq!(
        (sweep.runs, sweep.red, sweep.longest, sweep.waited),
        (2, 1, 40.0, 0.5)
    );
    assert_eq!(
        (
            of(&kept, "tasting:salt").median,
            of(&kept, "tasting:run").red
        ),
        (Some(120.0), 1)
    );
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a busy machine told as a slower step, and a day judged whose load cannot be taken out.
#[test]
fn the_load_is_taken_out_and_a_day_past_it_is_not_judged() {
    let mut w = World::new("steps-load");
    // twice as slow on the day before yesterday, and past all trust yesterday
    w.samples(|d| {
        if d == DAY - 2 {
            12.0
        } else if d == DAY - 1 {
            30.0
        } else {
            0.0
        }
    });
    for (day, secs) in [
        (DAY - 3, 1.0),
        (DAY - 2, 2.0),
        (DAY - 1, 3.5),
        (DAY - 20, 1.0),
    ] {
        w.runs(day, 6, secs, &json!({}));
    }
    w.write();
    let said = w.says(&["STEP=dough:knead"]);
    assert!(
        said.contains("| 2026-03-01 | 6 | 0 | - | - | 3.5 | 0 | 3.5 |"),
        "{said}"
    );
    assert!(
        said.contains("| 2026-02-28 | 6 | 6 | 1 | 1 | 2 | 0 | 2 |"),
        "{said}"
    );
    assert!(said.ends_with("NUMBER 1 VARIES 0\n"));
    // no sample at all: counted, and no more
    std::fs::remove_file(w.at("git/karo-events/samples/mem-samples.jsonl")).unwrap();
    let reply = w.asked(&["STEP=dough:knead", "AGAIN=2026-02-01"], &super::no_git);
    assert!(reply.code == 1 && reply.stderr.ends_with("too heavy a load\n"));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a day read twice, a kept day read again on each call, and one that was asked for anew left as it was.
#[test]
fn a_day_is_added_once_and_read_anew_when_asked() {
    let mut w = World::new("steps-kept");
    w.runs(DAY - 2, 5, 1.0, &json!({}));
    w.runs(DAY - 1, 5, 1.0, &json!({}));
    w.write();
    w.says(&[]);
    let first = w.kept();
    assert_eq!(first.len(), 2);
    w.runs(DAY - 1, 5, 1.0, &json!({}));
    w.write();
    w.says(&[]);
    assert_eq!(w.kept(), first);
    w.says(&["AGAIN=2026-03-01"]);
    assert_eq!(w.kept().iter().map(|r| r.runs).collect::<Vec<_>>(), [5, 10]);
}

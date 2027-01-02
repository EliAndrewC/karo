use serde_json::json;

use super::super::day::begins;
use super::{moment, stamp, Row, World, DAY};

fn of<'a>(rows: &'a [Row], step: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.step == step)
        .unwrap_or_else(|| panic!("no {step}"))
}

// The events of the world `w`, its lane's log and its hooks' times, `at` giving a second of the day read.
fn the_other_logs_are_written(w: &mut World, at: &dyn Fn(f64) -> f64) {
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
        // it runs what it is given, and is no step
        call(json!({"id": "g", "make": "errand"})),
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
        row("Stop", "(all)", "0.5").replace("/shop", "/shop\t\t0.3"),
        // a tree that does not say its processor seconds yet
        row("Stop", "lock-up", "0.4"),
        row("Stop", "lock-up", "0.4").replace("/shop", "/shop\t"),
        row("Stop", "lock-up/door", "0.3"),
        row("Prompt", "bell", "4"),
        row("Stop", "bell", "x"),
        old,
    ];
    w.put("hooks/stop-timing.tsv", &(rows.concat() + "short\n"));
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
    the_other_logs_are_written(&mut w, &at);
    the_steps_read_are_these(&mut w, &at);
}

// What is read of the world `w`'s logs, `at` giving a second of the day read.
fn the_steps_read_are_these(w: &mut World, at: &dyn Fn(f64) -> f64) {
    let said = w.says(&["TEXT=1"]);
    assert!(
        said.contains("LEFT 1 times of hooks from before their quick runs were counted")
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
    // the hook's own processor seconds, and none where its rows end before them
    assert_eq!(
        (of(&kept, "hook:Stop").cpu, of(&kept, "hook:lock-up").cpu),
        (Some(0.3), None)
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

// Asserts PROCESS_REVIEWED_DAILY.expected_time_blind.
// Would catch different checks told as one step, which no expected time fits, and a step made of each value an option is given.
#[test]
fn a_step_of_many_checks_is_told_by_the_check() {
    let mut w = World::new("steps-apart");
    for (src, what, secs) in [
        ("stall", "salt the_rye --all", 1.0),
        ("stall", "salt the_rye --since a1b2", 2.0),
        ("stall", "salt the_rye --since c3d4", 2.0),
        ("stall", "crumb", 90.0),
        ("stall", "--", 3.0),
        ("stall", "", 3.0),
        ("shelf", "crumb", 4.0),
    ] {
        let of = json!({"src": src, "step": "taste", "make": "market", "what": what});
        w.runs(DAY - 1, 1, secs, &of);
    }
    w.write();
    w.says(&["TEXT=1"]);
    let kept = w.kept();
    let told: Vec<(&str, usize, f64)> = kept
        .iter()
        .map(|r| (r.step.as_str(), r.runs, r.total))
        .collect();
    assert_eq!(
        told,
        [
            ("market:crumb", 1, 90.0),
            ("market:salt-the_rye-all", 1, 1.0),
            ("market:salt-the_rye-since", 2, 4.0),
            ("market:taste", 3, 10.0),
        ]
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
        w.runs(day, 6, secs, &json!({"cpu": 1.0}));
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
    // four times as slow a processor on every day: half of each time is its own, by the root of its speed
    let samples = w.at("git/karo-events/samples/mem-samples.jsonl");
    let slow = std::fs::read_to_string(&samples).unwrap();
    let slow = slow.replace("\"own\"", "\"cpu_ghz\":0.32,\"own\"");
    std::fs::write(&samples, slow).unwrap();
    let said = w.says(&["STEP=dough:knead", "AGAIN=2026-02-01"]);
    assert!(
        said.contains("| 2026-02-27 | 6 | 6 | 0.5 | 0.5 | 1 | 0 | 2 |"),
        "{said}"
    );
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

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the minutes of one command counted once for each program it started (S3420: 91,069 s told of a day's 21,630), and two commands, two
// trees or lines that name no run taken for one.
#[test]
fn a_command_of_several_programs_is_counted_once() {
    let mut w = World::new("steps-whole");
    let mut line = |run: Option<i32>, clone: &str, from: f64, to: f64, code: i32| {
        let at = |s: f64| moment(begins(DAY - 1) + s);
        let mut v = json!({"ev": "Phase", "src": "shop", "step": "all", "make": "market", "clone": clone, "code": code, "t0": at(from), "t1": at(to), "t": at(to)});
        if let Some(run) = run {
            v["run"] = run.into();
        }
        w.events.push(v.to_string());
    };
    // their starts differ by what the clock was read apart, and a short one may be written last
    line(Some(7), "/a", 0.003, 637.0, 1);
    line(Some(7), "/a", 0.0, 643.0, 0);
    line(Some(7), "/a", 0.001, 640.0, 1);
    line(Some(7), "/b", 0.0, 20.0, 0);
    // the same process number, an hour later
    line(Some(7), "/a", 3600.0, 3610.0, 0);
    line(None, "/a", 0.0, 3.0, 0);
    line(None, "/a", 0.0, 4.0, 0);
    w.write();
    w.says(&[]);
    let kept = w.kept();
    let all = of(&kept, "market:all");
    assert_eq!(
        (all.runs, all.red, all.total, all.longest),
        (5, 0, 680.0, 643.0)
    );
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the lines about a followed run, which name none, taken for one run as long as the session's day: on 2026-12-28 that made 283
// slow runs of the checks, the longest of 1,228 s, that nobody had waited for (F537.T02). Also a followed run told as of unknown kind though its steps say
// what they computed, or given a nested one's seconds twice.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn a_followed_run_is_as_long_as_the_lines_about_it_say() {
    let mut w = World::unsampled("steps-about");
    let day = DAY - 1;
    w.sampled(begins(day), 8, |_| 0.0);
    let mut line = |step: &str, run: Option<i32>, from: f64, to: f64| {
        let mut v = json!({"ev": "Phase", "src": "shop", "step": step, "make": "oven", "sid": "s", "code": 0,
            "t0": moment(begins(day) + from), "t1": moment(begins(day) + to), "t": moment(begins(day) + to)});
        if let Some(run) = run {
            v["run"] = run.into();
            v["cpu"] = (to - from).into();
        }
        if step == "peel" {
            v["nested"] = true.into();
        }
        w.events.push(v.to_string());
    };
    // two runs an hour apart, the line before each written after it as the real logs have it, a call between them that began no run, and a line of no run that is of neither kind
    line("bake", Some(1), 2.0, 5.0);
    line("light", None, 0.0, 1.0);
    line("clean", None, 6.0, 7.0);
    line("light", None, 1800.0, 1810.0);
    line("clean", None, 1811.0, 1812.0);
    line("peek", None, 3601.0, 3602.0);
    line("bake", Some(2), 3602.0, 3604.0);
    line("cool", Some(2), 3604.0, 3608.0);
    line("peel", Some(2), 3605.0, 3606.0);
    line("light", None, 3600.0, 3601.0);
    line("clean", None, 3608.0, 3609.0);
    // a call of another session that began no run at all
    let other = w.events[1].replace("\"sid\":\"s\"", "\"sid\":\"z\"");
    w.events.push(other);
    w.write();
    w.says(&[]);
    let kept = w.kept();
    let oven = of(&kept, "make:oven");
    assert_eq!((oven.runs, oven.median, oven.longest), (2, Some(7.0), 9.0));
    assert_eq!(oven.cpu, Some(9.0));
    // a slow line that names no run is found by its end alone
    let light = of(&kept, "oven:light");
    assert_eq!(
        light.slowest,
        [format!("10.0 s to {}", stamp(begins(day) + 1810.0))]
    );
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the case of F537.T14: a guard that goes from 0.02 to 0.06 s and is never seen. Also a guard's times before and
// after a call told as one, a busy slot judged, and its own slow rows told as its usual time.
#[test]
fn a_guard_grown_slower_on_tool_calls_is_flagged_from_its_counted_times() {
    let w = World::unsampled("steps-counted");
    // the machine is past all trust from noon to midnight of yesterday
    let noon = begins(DAY - 1) + 43_200.0;
    let sample = |n: i32| {
        let at = begins(DAY - 14) + 600.0 * f64::from(n);
        let cpu = if at >= noon { 30.0 } else { 0.0 };
        format!(
            "{{\"utc\":\"{}\",\"own\":{{\"cpu_some\":[0,{cpu},0]}}}}\n",
            stamp(at)
        )
    };
    let samples: String = (0..14 * 144).map(sample).collect();
    w.put("git/karo-events/samples/mem-samples.jsonl", &samples);
    w.put(
        "tree/conf/guesses.json",
        r#"[{"step": "hook:bell-hooks", "size": "under 0.1 s", "per": "a call"}]"#,
    );
    let ran = |at: f64, event: &str, of: &[(usize, f64)]| {
        let all = of
            .iter()
            .flat_map(|(n, secs)| vec![("bell-hooks", *secs, 0.0); *n]);
        let all: Vec<_> = all.collect();
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(at);
        karo_os::guard_times::add(&w.at("hooks"), event, &all, at);
    };
    for day in DAY - 10..DAY {
        let usual = if day < DAY - 2 { 0.02 } else { 0.06 };
        ran(begins(day), "PreToolUse", &[(300, usual), (8, 1.0)]);
        ran(begins(day) + 600.0, "PostToolUse", &[(300, 0.000_34)]);
    }
    ran(noon, "PreToolUse", &[(400, 0.9)]);
    ran(begins(DAY), "PreToolUse", &[(400, 0.9)]);
    let row = |at: f64| format!("{}\tPreToolUse\tbell-hooks\t1.0\ts\t/shop\n", stamp(at));
    let rows = row(begins(DAY - 11)) + &row(begins(DAY - 10)) + &row(noon);
    w.put("hooks/stop-timing.tsv", &rows);

    let said = w.says(&["TEXT=1"]);
    let flags: Vec<&str> = said.lines().filter(|l| l.starts_with("FLAG ")).collect();
    let [flag] = flags[..] else {
        panic!("{said}");
    };
    let flag: serde_json::Value = serde_json::from_str(&flag[5..]).unwrap();
    assert_eq!(
        (
            &flag["step"],
            &flag["flag"],
            &flag["since"],
            &flag["should"]
        ),
        (
            &json!("hook:bell-hooks:PreToolUse"),
            &json!("slower"),
            &json!("2026-02-28"),
            &json!("under 0.1 s, for a call")
        )
    );
    assert_eq!(
        (&flag["figure"], &flag["past"]),
        (&json!(0.05957), &json!(0.02113))
    );
    assert!(said.contains("LEFT 1 times of hooks from before"), "{said}");
    let kept = w.kept();
    let last = |step: &str| kept.iter().rfind(|r| r.step == step).unwrap();
    let pre = last("hook:bell-hooks:PreToolUse");
    assert_eq!(
        (
            pre.runs,
            pre.judged,
            pre.median,
            pre.p90,
            pre.longest,
            pre.slow
        ),
        (708, 308, Some(0.05957), Some(0.05957), 1.05925, 0)
    );
    assert_eq!((pre.total > 360.0, pre.load), (true, Some(3.5)));
    assert_eq!(last("hook:bell-hooks:PostToolUse").median, Some(0.00033));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a guard that mostly takes 5 ms and half a second on one call in ten, which keeps no row and moves no usual time, named by nobody; and a
// few slow calls of many flagged though they lose next to nothing.
#[test]
fn a_guard_slow_on_a_tenth_of_its_calls_is_flagged() {
    let w = World::new("steps-counted-tail");
    let ran = |guard: &str, slow: usize| {
        let mut all = vec![(guard, 0.005, 0.0); 270];
        all.resize(270 + slow, (guard, 0.5, 0.0));
        let at = std::time::Duration::from_secs_f64(begins(DAY - 1));
        karo_os::guard_times::add(
            &w.at("hooks"),
            "PreToolUse",
            &all,
            std::time::UNIX_EPOCH + at,
        );
    };
    ran("bell-hooks", 30);
    ran("gate-hooks", 15);
    let said = w.says(&["TEXT=1"]);
    let flags: Vec<&str> = said.lines().filter(|l| l.starts_with("FLAG ")).collect();
    assert!(
        flags.len() == 1 && flags[0].contains("\"flag\":\"tail\""),
        "{said}"
    );
    let kept = w.kept();
    let bell = of(&kept, "hook:bell-hooks:PreToolUse");
    assert_eq!(
        (bell.slow, bell.slow_s, bell.median),
        (30, 14.053, Some(0.00473))
    );
    assert_eq!(bell.slowest, ["30 of 0.5 s from 2026-03-01T00:00:00Z"]);
    let gate = of(&kept, "hook:gate-hooks:PreToolUse");
    assert_eq!((gate.slow, gate.slow_s), (0, 0.0));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the case of F537.T18: a step that mostly has nothing to do flagged for the runs that do its work in the time that work should take, 617 of
// the 674 slow runs of `builder-checks:build`. Also a run of three loaves held to the time of one, and the work itself counted as lost.
#[test]
fn a_run_within_its_estimate_is_not_slow_however_quick_the_usual_one() {
    let mut w = World::unsampled("steps-two-kinds");
    w.sampled(begins(DAY - 1), 21, |_| 0.0);
    w.put(
        "tree/conf/guesses.json",
        r#"[{"step": "dough:knead", "size": "some seconds", "per": "a loaf"}]"#,
    );
    let all = [
        (20, 0.1, json!(["rye"])),
        (5, 9.0, json!(["rye"])),
        (4, 27.0, json!(["rye", "oat", "bun"])),
        (1, 14.0, json!(["rye"])),
        (1, 35.0, json!(["rye", "oat", "bun"])),
        // a line that counts no loaf is of one
        (1, 12.0, json!("rye")),
    ];
    for make in ["dough", "guessed-by-nobody"] {
        for (n, secs, loaves) in &all {
            w.runs(DAY - 1, *n, *secs, &json!({"make": make, "loaves": loaves}));
        }
    }
    w.write();
    w.says(&[]);
    let kept = w.kept();
    let held = of(&kept, "dough:knead");
    assert_eq!((held.median, held.slow, held.slow_s), (Some(0.1), 3, 11.0));
    assert!(held.slowest[0].starts_with("35.0 s to "));
    assert_eq!(of(&kept, "guessed-by-nobody:knead").slow, 12);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the case of F537.T26: a run of many held to the time estimated for one or two, 70 of the 115 slow runs of `make:builder-checks`. Also a run
// of one let take half the time, or one of three held to that of four.
#[test]
fn a_run_of_many_is_held_to_as_many_times_the_one_or_two_of_its_estimate() {
    let mut w = World::unsampled("steps-one-or-two");
    w.sampled(begins(DAY - 1), 21, |_| 0.0);
    w.put(
        "tree/conf/guesses.json",
        r#"[{"step": "dough:knead", "size": "some seconds", "per": "a tray of one or two loaves"}]"#,
    );
    for (n, secs, loaves) in [
        (20, 0.1, 1),
        (1, 9.0, 1),
        (1, 9.0, 2),
        (1, 14.0, 3),
        (1, 95.0, 20),
        (1, 11.0, 1),
        (1, 12.0, 2),
        (1, 18.0, 3),
        (1, 104.0, 20),
    ] {
        let of = json!({"make": "dough", "loaves": vec!["rye"; loaves]});
        w.runs(DAY - 1, n, secs, &of);
    }
    w.write();
    w.says(&[]);
    let kept = w.kept();
    let held = of(&kept, "dough:knead");
    assert_eq!((held.slow, held.slow_s), (4, 1.0 + 2.0 + 3.0 + 4.0));
    assert!(held.per.contains_key("* of one or two loaves"));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the case of F537.T30: a promotion of sixty crates, worked on side by side, let take thirty times the time of two. Also a run of one or two held to
// another time than its estimate, and the time for one of a large run told as if its loaves had gone one after another.
#[test]
fn a_large_run_is_let_take_less_than_its_estimate_times_its_amount() {
    let mut w = World::unsampled("steps-side-by-side");
    w.sampled(begins(DAY - 1), 21, |_| 0.0);
    let mut limits = super::limits();
    limits["grows"] = json!({"loaves": 0.5});
    w.put(&format!("tree/{}", super::FILE), &limits.to_string());
    w.put(
        "tree/conf/guesses.json",
        r#"[{"step": "dough:knead", "size": "some seconds", "per": "a tray of one or two loaves"}, {"step": "feast:knead", "size": "some seconds", "per": "a tray of one or two loaves"}]"#,
    );
    // four trays may take twice as long as one, and sixteen four times
    for (n, secs, loaves) in [
        (20, 0.1, 1),
        (1, 9.0, 2),
        (1, 11.0, 2),
        (1, 19.0, 8),
        (1, 22.0, 8),
        (1, 39.0, 32),
        (1, 43.0, 32),
    ] {
        let bread = json!({"make": "dough", "loaves": vec!["rye"; loaves]});
        w.runs(DAY - 1, n, secs, &bread);
    }
    let bread = json!({"make": "feast", "loaves": vec!["rye"; 32]});
    w.runs(DAY - 1, 5, 36.0, &bread);
    w.write();
    w.says(&[]);
    let kept = w.kept();
    let held = of(&kept, "dough:knead");
    assert_eq!((held.slow, held.slow_s), (3, 1.0 + 2.0 + 3.0));
    let one = of(&kept, "feast:knead");
    assert_eq!(
        one.per["* of one or two loaves"].to_bits(),
        9.0_f64.to_bits()
    );
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the same of a guard, which is held to its estimate by each event.
#[test]
fn a_guard_s_call_within_its_estimate_is_not_slow() {
    let w = World::unsampled("steps-counted-kinds");
    w.sampled(begins(DAY - 2), 145, |_| 0.0);
    w.put(
        "tree/conf/guesses.json",
        r#"[{"step": "hook:bell-hooks", "size": "about 1 s", "per": "a call"}]"#,
    );
    for (day, slow) in [(DAY - 2, 1.5), (DAY - 1, 3.0)] {
        let mut all = vec![("bell-hooks", 0.005, 0.0); 270];
        all.resize(300, ("bell-hooks", slow, 0.0));
        let at = std::time::Duration::from_secs_f64(begins(day));
        karo_os::guard_times::add(
            &w.at("hooks"),
            "PreToolUse",
            &all,
            std::time::UNIX_EPOCH + at,
        );
    }
    w.says(&[]);
    let kept = w.kept();
    let slow: Vec<_> = kept.iter().map(|r| (r.slow, r.slow_s > 20.0)).collect();
    assert_eq!(slow, [(0, false), (30, true)]);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a log parsed in pieces that loses the line a piece ends in, reads it twice, or tells the pieces out of their order: of two
// programs of one command that ended together, the one told last stands.
#[test]
fn a_log_longer_than_a_piece_is_read_whole_and_in_its_order() {
    let mut w = World::new("steps-pieces");
    // the first line is as long as a piece
    for (n, waste) in [(0, 1 << 10), (1, 1), (2, 1)] {
        let more = json!({"step": "all", "make": "dough", "run": 1, "code": i32::from(n < 2), "waste": "x".repeat(waste)});
        w.runs(DAY - 1, 1, 30.0, &more);
        w.runs(DAY - 1, 1, 2.0, &json!({"run": n}));
    }
    w.write();
    w.says(&[]);
    let kept = w.kept();
    let (all, knead) = (of(&kept, "dough:all"), of(&kept, "dough:knead"));
    assert_eq!((all.runs, all.red, knead.runs), (1, 0, 3));
}

// Flags on the days that the processor was held to a low power cap.

use karo_lane_facts::machine_load::Kind;
use serde_json::{json, Value};

use super::super::day::begins;
use super::{stamp, World, DAY};

impl World {
    // A sample every ten minutes of the last 14 days, at the cap that `cap` gives for its day and its place in the day,
    // and at the speed the processor was seen to run at under it.
    fn capped(&self, cap: impl Fn(i64, i64) -> f64) {
        let mut all = String::new();
        for day in DAY - 14..DAY {
            for n in 0..144_i32 {
                let (at, cap) = (begins(day) + 600.0 * f64::from(n), cap(day, n.into()));
                let ghz = if cap < 20.0 { 0.65 } else { 1.38 };
                all += &format!(
                    "{{\"utc\":\"{}\",\"cpu_ghz\":{ghz},\"cpu_limit_w\":{cap},\"own\":{{\"cpu_some\":[0,0.0,0]}}}}\n",
                    stamp(at)
                );
            }
        }
        self.put("git/karo-events/samples/mem-samples.jsonl", &all);
    }

    // The flags by their step and kind, with whether each is marked.
    fn marked(&self) -> Vec<(String, String, bool)> {
        let text = self.says(&["TEXT=1", "AGAIN=2026-02-01"]);
        let all = text.lines().filter_map(|l| l.strip_prefix("FLAG "));
        let all = all.map(|l| serde_json::from_str::<Value>(l).unwrap());
        let word = |v: &Value, k: &str| v[k].as_str().unwrap().to_owned();
        let mut all: Vec<_> = all
            .map(|v| (word(&v, "step"), word(&v, "flag"), v["low_cap"] == true))
            .collect();
        all.sort();
        all
    }
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a step taken for slower that only the laptop's heat slowed, one marked though the days before it stood at the same cap, one so far past
// its estimate that no cap explains it let off, and a step too quick marked at all.
#[test]
fn a_flag_is_marked_where_the_cap_alone_may_have_raised_it() {
    let mut w = World::new("steps-cap");
    // every step here computes
    let own = |make: &str| json!({"make": make, "cpu": 90.0});
    for d in DAY - 9..DAY {
        let late = d >= DAY - 3;
        w.runs(d, 50, if late { 3.0 } else { 1.0 }, &own("rise"));
        // the last hours of a day hold its slow runs
        w.runs(d, 140, 0.5, &own("tenth"));
        w.runs(d, 50, 7.0, &own("over"));
        w.runs(d, 50, 90.0, &own("far"));
        w.runs(d, 50, 0.01, &own("quick"));
    }
    let evening = |d: i64, n: i64| {
        json!({"ev": "Phase", "src": "shop", "step": "knead", "make": "tenth", "code": 0, "cpu": 40.0, "run": 9_000 + n, "sid": "s",
        "t0": stamp(begins(d) + 600.0 * (130.0 + f64::from(i32::try_from(n).unwrap()))), "t1": stamp(begins(d) + 600.0 * (130.0 + f64::from(i32::try_from(n).unwrap())) + 40.0),
        "t": stamp(begins(d) + 600.0 * (130.0 + f64::from(i32::try_from(n).unwrap())) + 40.0)}).to_string()
    };
    for d in DAY - 3..DAY {
        w.events.extend((0..4).map(|n| evening(d, n)));
    }
    w.write();
    let row = |step: &str, size: &str| json!({"step": step, "size": size, "per": "run"});
    let all = [
        row("rise:knead", "some seconds"),
        row("tenth:knead", "some tenths"),
        row("over:knead", "about 1 s"),
        row("far:knead", "about 1 s"),
        row("quick:knead", "about 1 s"),
    ];
    w.put("tree/conf/guesses.json", &json!(all).to_string());
    let want = |rise: bool, tenth: bool, over: bool| {
        [
            ("far:knead", "above", false),
            ("over:knead", "above", over),
            ("quick:knead", "below", false),
            ("rise:knead", "slower", rise),
            ("tenth:knead", "tail", tenth),
        ]
        .map(|(s, f, m)| (s.to_owned(), f.to_owned(), m))
        .to_vec()
    };
    // low since the step got slower, and all day
    w.capped(|d, _| if d >= DAY - 3 { 17.5 } else { 25.0 });
    assert_eq!(w.marked(), want(true, false, true));
    assert!(w.says(&[]).contains("- rise:knead: LOW POWER CAP - half or more of the runs behind this flag ran at 20 W or less"));
    // as low in the week before
    w.capped(|_, _| 17.5);
    // 7 s at a speed that makes 5 of them is never past the estimate, so no flag is left to mark
    let mut raised = want(false, false, true);
    raised.retain(|(step, ..)| step != "over:knead");
    assert_eq!(w.marked(), raised);
    // low in the evenings alone, when the slow runs ran
    w.capped(|_, n| if n >= 129 { 17.5 } else { 25.0 });
    assert_eq!(w.marked(), want(false, true, false));
    // at no low cap, and with no cap on record
    w.capped(|_, _| 25.0);
    assert_eq!(w.marked(), want(false, false, false));
    w.samples(|_| 0.0);
    assert_eq!(w.marked(), want(false, false, false));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged, DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a step that waits excused by a slow processor, its time put right by the speed, one that logs no processor time passed over in
// silence or marked as one that computes, and a stall that hides what a step computes.
#[test]
fn the_speed_excuses_a_step_that_computes_alone() {
    let mut w = World::new("steps-kind");
    for d in DAY - 9..DAY {
        let secs = if d >= DAY - 3 { 3.0 } else { 1.0 };
        for (make, cpu) in [("sums", Some(0.95)), ("waits", Some(0.02)), ("mute", None)] {
            let cpu = cpu.map(|share: f64| share * secs);
            w.runs(d, 10, secs, &json!({"make": make, "cpu": cpu}));
        }
    }
    w.write();
    w.capped(|d, _| if d >= DAY - 3 { 17.5 } else { 25.0 });
    let rises = |step: &str, low| (format!("{step}:knead"), "slower".to_owned(), low);
    assert_eq!(
        w.marked(),
        [
            rises("mute", false),
            rises("sums", true),
            rises("waits", false)
        ]
    );
    let kept = w.kept();
    let last = |step: &str| {
        let row = kept.iter().rfind(|r| r.step == format!("{step}:knead"));
        row.map(|r| (r.median.unwrap(), r.kind.unwrap())).unwrap()
    };
    assert_eq!(last("waits"), (3.0, Kind::Waits));
    assert_eq!(last("mute"), (3.0, Kind::Unknown));
    let (secs, kind) = last("sums");
    assert!(secs < 2.2 && kind == Kind::Computes);
    let page = w.says(&[]);
    assert!(page.contains("- mute:knead: UNKNOWN KIND - "));
    assert!(!page.contains("- waits:knead: LOW") && !page.contains("- waits:knead: UNKNOWN"));
    // a processor waited for half the time and more leaves a step that computes 0.5 of its clock or less
    let mut w = World::new("steps-kind-stall");
    w.runs(DAY - 1, 5, 2.0, &json!({"make": "sums", "cpu": 0.9}));
    w.write();
    w.samples(|_| 12.0);
    w.says(&["TEXT=1"]);
    assert_eq!(w.kept()[0].kind, Some(Kind::Computes));
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a crate's lint told as waiting, where the passes of other crates took most of its span.
#[test]
fn a_step_that_took_turns_is_told_by_the_seconds_it_worked() {
    let mut w = World::new("steps-kind-turns");
    w.runs(
        DAY - 1,
        5,
        20.0,
        &json!({"make": "turns", "cpu": 3.6, "worked": 4.0}),
    );
    w.runs(
        DAY - 1,
        5,
        20.0,
        &json!({"make": "waits", "cpu": 0.2, "worked": 4.0}),
    );
    w.write();
    w.capped(|_, _| 25.0);
    w.says(&["TEXT=1"]);
    let kept = w.kept();
    let of = |step: &str| kept.iter().find(|r| r.step == step).unwrap();
    let (turns, waits) = (of("turns:knead"), of("waits:knead"));
    assert_eq!(
        (turns.kind, waits.kind),
        (Some(Kind::Computes), Some(Kind::Waits))
    );
    assert_eq!(turns.longest.to_bits(), 20.0_f64.to_bits());
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a guard that computes told as of unknown kind with a slow processor's time in it, one that waits put right by the speed, and a guard of an
// older tree, whose counts say no processor seconds, told as either.
#[test]
fn a_guard_s_kind_is_told_by_what_it_computed() {
    let w = World::new("steps-kind-guards");
    w.capped(|_, _| 17.5);
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(begins(DAY - 1));
    let all = [("bell-hooks", 0.02, 0.019), ("door-hooks", 0.02, 0.001)];
    karo_os::guard_times::add(&w.at("hooks"), "PreToolUse", &all, at);
    // another guard with four fast runs and two far past them, all at the low cap: the slow ones are counted among the low
    for (slot, secs) in [
        (1, 0.02),
        (2, 0.02),
        (3, 0.02),
        (4, 0.02),
        (5, 30.0),
        (6, 30.0),
    ] {
        let later = at + std::time::Duration::from_secs(600 * slot);
        karo_os::guard_times::add(
            &w.at("hooks"),
            "PreToolUse",
            &[("late-hooks", secs, secs * 0.9)],
            later,
        );
    }
    let name = "2026-03-01T00:00:00Z.0";
    let new = std::fs::read(w.at("hooks/guard-seconds").join(name)).unwrap();
    std::fs::create_dir_all(w.at("hooks/guard-times")).unwrap();
    // the first record without the eight bytes at its end, and under another name
    let mut old = new[..new.len() / 2 - 8].to_vec();
    old[..21].copy_from_slice(b"PreToolUse aged-hooks");
    std::fs::write(w.at("hooks/guard-times").join(name), old).unwrap();
    w.says(&["TEXT=1"]);
    let kept = w.kept();
    let of = |guard: &str| {
        let step = format!("hook:{guard}:PreToolUse");
        let row = kept.iter().find(|r| r.step == step).unwrap();
        (row.kind.unwrap(), row.median.unwrap(), row.cpu)
    };
    let (kind, secs, cpu) = of("bell-hooks");
    assert!(kind == Kind::Computes && secs < 0.016, "{secs}");
    assert_eq!(cpu, Some(0.019));
    assert_eq!(of("door-hooks"), (Kind::Waits, 0.02113, Some(0.001)));
    assert_eq!(of("aged-hooks"), (Kind::Unknown, 0.02113, None));
    let late = of("late-hooks");
    assert_eq!(late.0, Kind::Computes);
    let row = kept
        .iter()
        .find(|r| r.step == "hook:late-hooks:PreToolUse")
        .unwrap();
    assert_eq!((row.slow, row.low_slow), (2, Some(2)));
}

use karo_os::iso;

use super::{cap_over, caps_apart, compared, minutes, moved, over, times, words, Kind, Load};

fn load(cpu: f64) -> Load {
    Load {
        cpu,
        ..Load::default()
    }
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a sample outside the spans counted, a line without the reading taken for a quiet machine, and another file read.
#[test]
fn a_span_s_load_is_the_mean_of_its_own_samples() {
    let d = karo_os::testkit::dir("machine-load");
    let dir = d.join("karo-events/samples");
    std::fs::create_dir_all(dir.join("mem-samples.9.jsonl")).unwrap();
    let line = |at: &str, cpu: f64| {
        format!("{{\"utc\":\"2026-12-28T{at}Z\",\"load1\":9,\"own\":{{\"io_full\":[0,4.0,0],\"cpu_some\":[90,{cpu},0],\"mem_full\":[0,1.0,0]}},\"held\":[]}}\n")
    };
    let text = line("01:00:00", 80.0)
        + &line("02:00:00", 10.0)
        + &line("02:00:10", 20.0)
        + "{\"utc\":\"2026-12-28T02:00:20Z\",\"load1\":9}\n{\"utc\":\"no time at all, this\"}\ncut"
        + "\n"
        + &line("04:00:00", 30.0);
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    std::fs::write(dir.join("sampler.log"), line("02:00:05", 99.0)).unwrap();
    let at = |t: &str| iso::epoch(&format!("2026-12-28T{t}Z"));
    let one = (at("02:00:00"), at("03:00:00"));
    let got = over(&d, &[one]).unwrap();
    assert_eq!(
        got.kept(),
        serde_json::json!({"cpu": 15.0, "disk": 4.0, "memory": 1.0})
    );
    // two spans are read as one
    let both = over(&d, &[one, (at("04:00:00"), at("05:00:00"))]).unwrap();
    assert!((both.cpu - 20.0).abs() < 1e-9);
    assert_eq!(over(&d, &[(at("05:00:00"), at("06:00:00"))]), None);
    let said = super::beside(&d, (0.0, 1.0), one);
    assert!(said.contains("before: not on record; now: work waited for a processor 15.0%"));
    // written before the span began, so not opened
    assert_eq!(over(&d, &[(iso::now() + 1e6, iso::now() + 2e6)]), None);
    assert_eq!(over(&d.join("none"), &[one]), None);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch the hour of 2026-12-28T03Z held against the one before it as though the machine had been alike.
#[test]
fn a_busier_machine_is_told_from_a_slower_step() {
    let (quiet, busy, near) = (load(2.1), load(48.5), load(3.0));
    let far = times(Some(&quiet), Some(&busy));
    assert!(far.is_some_and(|t| (t - 4.29).abs() < 0.01));
    assert_eq!(moved(far), Some(true));
    assert_eq!(moved(times(Some(&busy), Some(&quiet))), Some(false));
    assert_eq!(moved(times(Some(&quiet), Some(&near))), None);
    assert_eq!(moved(times(None, Some(&near))), None);
    assert!(compared(Some(&quiet), Some(&busy)).ends_with("takes 4.29 times as long now: a time that moved by about as much says nothing of a change."));
    assert!(compared(Some(&quiet), Some(&near)).ends_with("too near to matter."));
    let none = compared(None, Some(&near));
    assert!(
        none.starts_with(
            "The machine before: not on record; now: work waited for a processor 3.0% of the time"
        ) && none.ends_with("is not known.")
    );
    assert_eq!(words(None), "not on record");
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a time taken while the power limit held the processor slow read as a real slowdown (S2330's look of 2026-12-30T02:24Z: as much
// waiting as the day before, at near half the speed), and a speed that few samples or one side alone hold taken for the whole span's.
#[test]
fn a_slower_processor_is_told_from_a_slower_step() {
    let at = |ghz: f64, sped: u32| Load {
        samples: 10,
        ghz,
        sped,
        ..load(12.0)
    };
    let (fast, slow) = (at(1.2, 10), at(0.3, 10));
    let took = |a: &Load, b: &Load| times(Some(a), Some(b)).unwrap();
    assert!((took(&fast, &slow) - 2.0).abs() < 1e-9);
    assert_eq!(moved(times(Some(&slow), Some(&fast))), Some(false));
    // a step that waits is slowed by the wait alone, as one of which it is not known
    assert!((slow.slowed_for(Kind::Computes) / fast.slowed_for(Kind::Computes) - 2.0).abs() < 1e-9);
    for kind in [Kind::Waits, Kind::Unknown] {
        assert!((slow.slowed_for(kind) - 2.0).abs() < 1e-9);
    }
    for unknown in [at(0.3, 5), at(0.0, 0), at(0.0, 10)] {
        assert!((took(&fast, &unknown) - 1.0).abs() < 1e-9);
        assert!((took(&unknown, &fast) - 1.0).abs() < 1e-9);
    }
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a line with no speed counted as a processor standing still, and a speed told without saying that few samples hold it.
#[test]
fn a_span_s_mean_speed_is_said_beside_its_load() {
    let d = karo_os::testkit::dir("machine-load-speed");
    let dir = d.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    let own = "\"own\":{\"cpu_some\":[0,10.0,0]}";
    let text = format!("{{\"utc\":\"2026-12-28T02:00:00Z\",{own}}}\n{{\"utc\":\"2026-12-28T03:00:00Z\",\"cpu_ghz\":0.7,{own}}}\n{{\"utc\":\"2026-12-28T03:00:10Z\",{own},\"cpu_ghz\":2.0}}\n");
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    let at = |t: &str| iso::epoch(&format!("2026-12-28T{t}Z"));
    let of = |from, to| over(&d, &[(at(from), at(to))]).unwrap();
    let all = of("03:00:00", "04:00:00");
    assert!(words(Some(&all)).ends_with("for memory 0.0%, at a mean processor speed of 1.35 GHz"));
    assert_eq!(all.kept()["ghz"], 1.35);
    let some = of("02:00:00", "04:00:00");
    assert!(words(Some(&some)).ends_with("speed of 1.35 GHz (by 2 of 3 samples)"));
    let none = of("02:00:00", "03:00:00");
    assert!(words(Some(&none)).ends_with("for memory 0.0%"));
    assert_eq!(none.kept().get("ghz"), None);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch the quiet hours of a window lowering its load, a line of no step taken for one, a step begun before the window dropped, and
// hours counted where no log tells when steps ran.
#[test]
fn only_the_hours_in_which_steps_ran_are_read() {
    let d = karo_os::testkit::dir("machine-load-ran");
    let dir = d.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    let sample = |at: &str, cpu: f64| {
        format!("{{\"utc\":\"2026-12-28T{at}Z\",\"own\":{{\"cpu_some\":[0,{cpu},0]}}}}\n")
    };
    let text = sample("02:00:00", 40.0) + &sample("03:00:00", 20.0) + &sample("05:00:00", 0.0);
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    let at = |t: &str| iso::epoch(&format!("2026-12-28T{t}Z"));
    let window = (at("02:00:00"), at("06:00:00"));
    let cpu = || over(&d, &[window]).map(|l| l.cpu);
    // no log tells of a step: every hour
    assert_eq!(cpu(), Some(20.0));
    let line = |src: &str, step: &str, make: &str, from: &str, to: &str| {
        format!("{{\"src\":\"{src}\",\"step\":\"{step}\",\"t0\":\"2026-12-28T{from}Z\",\"t1\":\"2026-12-28T{to}Z\",\"t\":\"2026-12-28T{to}Z\",\"make\":\"{make}\"}}\n")
    };
    let text = line("rust", "build", "land", "01:00:00", "02:30:00")
        + &line("gate", "end", "land", "02:00:00", "06:00:00")
        + &line("hand-in", "end", "builder-done", "04:00:00", "06:00:00")
        + "{\"src\":\"rust\",\"step\":\"test\",\"t0\":\"never\"}\nno line\n";
    let log = d.join("karo-events/451-a.jsonl");
    std::fs::write(&log, text).unwrap();
    std::fs::create_dir_all(d.join("karo-events/dir.jsonl")).unwrap();
    assert_eq!(cpu(), Some(40.0));
    // a suite and a lint are work too
    let checks = line("hooks", "suite", "hooks-test", "02:59:00", "03:01:00")
        + &line("rust", "lint", "static", "02:59:00", "03:00:00");
    std::fs::write(d.join("karo-events/452-b.jsonl"), checks).unwrap();
    assert_eq!(cpu(), Some(30.0));
    // a log untouched since the window began is not opened, so none tells of a step
    let later = (iso::now() + 1e6, iso::now() + 2e6);
    assert_eq!(super::ran::since(&d, later.0), None);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch hours counted twice where steps ran together, and a span of no length.
#[test]
fn spans_that_meet_are_one() {
    let spans = vec![
        (5.0, 7.0),
        (0.0, 2.0),
        (1.0, 3.0),
        (3.0, 4.0),
        (1.5, 2.0),
        (9.0, 9.0),
    ];
    let merged = super::ran::merged(spans);
    assert_eq!(merged, [(0.0, 4.0), (5.0, 7.0)]);
    let within = |at| super::ran::within(&merged, at);
    assert!(within(0.0) && within(6.9) && !within(4.0) && !within(-1.0) && !within(8.0));
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a minute's samples told as another's, one outside the span read, a load past an idle machine told as none, and a slow minute
// of the processor told as a usual one.
#[test]
fn each_minute_has_the_mean_of_its_own_samples() {
    let d = karo_os::testkit::dir("machine-load-minutes");
    let dir = d.join("karo-events/samples");
    std::fs::create_dir_all(dir.join("mem-samples.9.jsonl")).unwrap();
    let line = |at: &str, cpu: f64| {
        format!("{{\"utc\":\"2026-12-28T{at}Z\",\"own\":{{\"cpu_some\":[90,{cpu},0]}}}}\n")
    };
    let text = line("02:00:00", 10.0)
        + &line("02:00:50", 20.0)
        + &line("02:01:00", 6.0)
        + &line("02:02:00", 0.0).replace("\"own\"", "\"cpu_ghz\":0.32,\"own\"")
        + &line("03:00:00", 99.0)
        + "cut\n";
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    std::fs::write(dir.join("sampler.log"), line("02:00:05", 99.0)).unwrap();
    let at = |t: &str| iso::epoch(&format!("2026-12-28T{t}Z"));
    let got = super::minutes(&d, (at("02:00:00"), at("03:00:00")));
    let first = super::minute(at("02:00:59"));
    assert_eq!(
        got.into_iter()
            .map(|(m, l)| (m, l.slowed()))
            .collect::<Vec<_>>(),
        [(first, 2.25), (first + 1, 1.5), (first + 2, 2.0)]
    );
    assert!(super::minutes(&d.join("none"), (0.0, 1.0)).is_empty());
    assert!((super::slowed(12.0) - 2.0).abs() < 1e-9);
}

// Would catch a log read on to its end for a stretch long over (534 T12: a gigabyte of younger lines, three times over), a step of the stretch
// that ended hours after it left out, and one put in late behind a few younger lines.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn a_log_is_read_for_a_past_stretch_alone() {
    let d = karo_os::testkit::dir("machine-load-stretch");
    let at = d.join("a.jsonl");
    let line = |t: &str, n: usize| {
        let pad = "x".repeat(1000);
        format!("{{\"t\":\"2026-12-{t}:00:00.000Z\",\"n\":{n},\"pad\":\"{pad}\"}}\n")
    };
    let own = [line("20T08", 1), line("20T20", 2), line("20T09", 3)];
    let young = line("25T08", 9);
    let text = [
        line("10T08", 0).repeat(2000),
        own[..2].concat(),
        young.repeat(20),
        "no time\n".to_owned(),
        own[2].clone(),
        young.repeat(3000),
    ];
    std::fs::write(&at, text.concat()).unwrap();
    let span = ["2026-12-20T07:00:00Z", "2026-12-20T10:00:00Z"].map(iso::epoch);
    let mut seen = Vec::new();
    let read = super::ran::stretch(&at, (span[0], span[1]), &mut |l| {
        seen.push(String::from_utf8_lossy(l).into_owned());
    });
    assert!(read.is_ok() && own.iter().all(|l| seen.contains(l)));
    let count = |l: &str| seen.iter().filter(|s| *s == l).count();
    assert!(count(&line("10T08", 0)) < 1000);
    // twenty before the late one, then what it takes to tell that none of the stretch follows
    assert!((80..100).contains(&count(&young)));
}

// Would catch what stands between two stretches read for them, and a line that both reach shown twice, which would be a step twice as long.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_log_is_read_for_two_past_stretches_and_no_line_twice() {
    let d = karo_os::testkit::dir("machine-load-stretches");
    let at = d.join("a.jsonl");
    let line = |t: &str, n: usize| {
        let pad = "x".repeat(1000);
        format!("{{\"t\":\"2026-12-{t}:00:00.000Z\",\"n\":{n},\"pad\":\"{pad}\"}}\n")
    };
    let own = [line("10T08", 1), line("10T12", 2), line("25T08", 3)];
    let between = line("17T08", 9);
    let text = [
        own[..2].concat(),
        between.repeat(700),
        own[2].clone(),
        line("30T08", 8).repeat(200),
    ];
    std::fs::write(&at, text.concat()).unwrap();
    let spans = |each: &[(&str, &str)]| -> Vec<String> {
        let of = |t: &str| iso::epoch(&format!("2026-12-{t}:00:00Z"));
        let spans: Vec<(f64, f64)> = each.iter().map(|(a, b)| (of(a), of(b))).collect();
        let mut seen = Vec::new();
        super::ran::stretches(&at, &spans, &mut |l| {
            seen.push(String::from_utf8_lossy(l).into_owned());
        })
        .unwrap();
        seen
    };
    let count = |seen: &[String], l: &str| seen.iter().filter(|s| *s == l).count();
    let apart = spans(&[("10T07", "10T10"), ("25T07", "25T10")]);
    assert!(own.iter().all(|l| count(&apart, l) == 1));
    assert!(count(&apart, &between) < 500);
    // the second stretch begins where the first is still read
    let near = spans(&[("10T07", "10T08"), ("10T11", "10T13")]);
    assert!(own[..2].iter().all(|l| count(&near, l) == 1));
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch the two windows by which `compiler-places` went from 13 to 10 set against each other: the commonest cap of both was near 18 W, and
// one of them held 25 W for 218 of its 571 samples. And a span with no cap on record said to stand at another, or its cap said as 0 W.
#[test]
fn two_spans_at_two_power_caps_are_not_compared() {
    let d = karo_os::testkit::dir("machine-load-caps");
    let dir = d.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    let mut text = String::new();
    let mut put = |hour: u32, caps: &[(&str, u32)]| {
        let mut at = 0;
        for (cap, n) in caps {
            for _ in 0..*n {
                text += &format!("{{\"utc\":\"2027-01-01T{hour:02}:{:02}:{:02}Z\",{cap}\"own\":{{\"cpu_some\":[0,10.0,0]}}}}\n", at / 60, at % 60);
                at += 5;
            }
        }
    };
    let (high, low, lower) = (
        "\"cpu_limit_w\":25.0,",
        "\"cpu_limit_w\":18.0,",
        "\"cpu_limit_w\":17.5,",
    );
    put(0, &[(high, 218), (low, 308), (lower, 45)]);
    put(2, &[(lower, 321), ("\"cpu_limit_w\":34.0,", 2)]);
    put(4, &[(low, 100), ("", 10)]);
    put(6, &[("", 10)]);
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    let hour = |h: f64| {
        let from = iso::epoch("2027-01-01T00:00:00Z") + h * 3600.0;
        over(&d, &[(from, from + 3600.0)])
    };
    let (mixed, slow, near, none) = (hour(0.0), hour(2.0), hour(4.0), hour(6.0));
    let said = compared(mixed.as_ref(), slow.as_ref());
    assert!(said.contains(", under a power cap of 20.6 W at the mean (18 W in 308, 25 W in 218 of 571 samples); now: "), "{said}");
    assert!(said.contains("(17.5 W in 321, 34 W in 2 of 323 samples); TWO POWER CAPS, 20.6 W before and 17.6 W now at the mean: times of the two are not compared"), "{said}");
    assert!(caps_apart(mixed.as_ref(), slow.as_ref()).is_some_and(|t| t < 1.0));
    assert!(caps_apart(slow.as_ref(), mixed.as_ref()).is_some_and(|t| t > 1.0));
    // near enough, and not on record
    assert_eq!(caps_apart(slow.as_ref(), near.as_ref()), None);
    assert!(compared(slow.as_ref(), near.as_ref()).ends_with("too near to matter."));
    assert_eq!(caps_apart(mixed.as_ref(), none.as_ref()), None);
    assert_eq!(caps_apart(None, slow.as_ref()), None);
    assert!(words(none.as_ref()).ends_with("for memory 0.0%"));
    assert_eq!(slow.unwrap().kept()["watts"], 17.6);
    assert_eq!(none.unwrap().kept().get("watts"), None);
    // by the minute, for the spans of one task
    let from = iso::epoch("2027-01-01T00:00:00Z");
    let each = minutes(&d, (from, from + 8.0 * 3600.0));
    let cap = |a: f64, b: f64| {
        cap_over(
            &each,
            &[(from + a * 60.0, from + b * 60.0), (from, from - 9.0)],
        )
    };
    assert_eq!(cap(0.0, 5.0), Some(25.0));
    assert_eq!(cap(360.0, 361.0), None);
    assert!(cap(17.0, 20.0).is_some_and(|w| w > 18.0 && w < 25.0));
}

// Would catch a line's opening told otherwise than the standard reading tells it: cut inside a letter of several bytes, or holding bytes that
// are no text; and a tail read with it.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn a_line_s_opening_reads_as_the_standard_reading_reads_it() {
    let cut = format!("{}\u{5c71}tail", "x".repeat(399));
    for line in [&b"{\"t\":\"2026\"}"[..], b"a\xffb", b"", cut.as_bytes()] {
        let opening = &line[..line.len().min(400)];
        assert_eq!(super::ran::head(line), String::from_utf8_lossy(opening));
    }
    assert!(!super::ran::head(cut.as_bytes()).contains("tail"));
}

// Would catch a step's line dated by its start or by a word in its text, or not at all, so that a log is read on to its end or left too early.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn a_line_s_own_time_is_found_first_in_it_or_behind_its_step_s() {
    let at = |line: &str| {
        let found = super::ran::written(line.as_bytes());
        found.map(|t| String::from_utf8_lossy(&t[..1]).into_owned())
    };
    assert_eq!(at("{\"t\":\"1\",\"x\":\"\"}").as_deref(), Some("1"));
    let step = "{\"ev\":\"t\",\"t0\":\"2\",\"t1\":\"3\",\"t\":\"4\"}";
    assert_eq!(at(step).as_deref(), Some("4"));
    let late = format!("{}{step}", "x".repeat(400));
    assert_eq!([at(""), at("t\":\"5"), at(&late)], [None, None, None]);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a step that waits taken for one that computes, the runs not summed, and one with no processor time on record given a kind.
#[test]
fn a_step_is_of_the_kind_its_processor_seconds_say() {
    let of = |runs: &[(f64, f64)]| Kind::of(runs.iter().copied());
    assert_eq!(of(&[(0.9, 1.0)]), Kind::Computes);
    assert_eq!(of(&[(0.1, 9.0), (4.9, 1.0)]), Kind::Computes);
    assert_eq!(of(&[(0.1, 9.0), (1.0, 1.0)]), Kind::Waits);
    assert_eq!(of(&[]), Kind::Unknown);
}

// Catches a log of lines all older than the day read from past them, and a sample file that cannot be opened ending the reading.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn an_old_log_starts_at_its_head_and_a_sample_that_does_not_open_is_passed() {
    let d = karo_os::testkit::dir("machine-load-old");
    let at = d.join("log");
    let line = "{\"t\":\"2026-01-01T00:00:00\"}\n";
    std::fs::write(&at, line.repeat(3)).unwrap();
    let mut log = std::fs::File::open(&at).unwrap();
    assert_eq!(super::ran::start(&mut log, "2027-01-01").unwrap(), 0);
    let samples = d.join(super::DIR);
    std::fs::create_dir_all(&samples).unwrap();
    std::os::unix::fs::symlink(d.join("gone"), samples.join("mem-samples-x")).unwrap();
    let mut seen = 0;
    let mut count = |_: f64, _: &str| seen += 1;
    super::each_line(&d, 0.0, &mut count);
    count(0.0, "");
    assert_eq!(seen, 1);
}

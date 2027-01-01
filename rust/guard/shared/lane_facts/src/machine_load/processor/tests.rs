use karo_os::iso;
use serde_json::{json, Value};

use super::{told, words};

fn at(t: &str) -> f64 {
    iso::epoch(&format!("2026-12-28T{t}Z"))
}

// A sample each half minute of the hour `hour`, each with the fields `of`.
fn hour(hour: u32, of: &str) -> String {
    let line = |n: u32| {
        let (m, s) = (n / 2, n % 2 * 30);
        format!("{{\"utc\":\"2026-12-28T{hour:02}:{m:02}:{s:02}Z\",\"load1\":9{of}}}\n")
    };
    (0..120).map(line).collect()
}

fn fast(n: u32) -> String {
    hour(
        n,
        ",\"cpu_ghz\":1.4,\"cpu_temp_c\":81.0,\"cpu_limit_w\":25.0",
    )
}

// What is told of 01:00 to 05:00 where the samples are `text`.
fn of(text: &str) -> Value {
    let d = karo_os::testkit::dir("processor");
    let dir = d.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    told(&d, (at("01:00:00"), at("05:00:00")))
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch an evening under a low cap told as one mean that shows neither speed (2026-12-31), the hours at the low cap left out or counted
// from outside the stretch, and like hours told one by one.
#[test]
fn an_hour_at_a_low_cap_is_told_apart_from_the_hours_before() {
    let slow = ",\"cpu_ghz\":0.6,\"cpu_temp_c\":82.0,\"cpu_limit_w\":17.5";
    let got = of(&(hour(0, slow) + &fast(1) + &fast(2) + &hour(3, slow) + "{\"utc\":\"cut"));
    let fast = json!({"from": "2026-12-28T01:00:00Z", "to": "2026-12-28T03:00:00Z", "speed": "1.40 GHz", "temperature": "81 C", "cap": "25.0 W"});
    let slow = json!({"from": "2026-12-28T03:00:00Z", "to": "2026-12-28T04:00:00Z", "speed": "0.60 GHz", "temperature": "82 C", "cap": "17.5 W"});
    assert_eq!(
        got,
        json!({"speed": "1.13 GHz", "temperature": "81 C", "cap": "22.5 W", "low_w": "20", "low": "1.0", "hours": "3.0", "each": [fast, slow]})
    );
    let said = "The processor, at the mean of 3.0 h: 1.13 GHz, 81 C, power cap 22.5 W; 1.0 h at a cap of 20 W or less.\n- 2026-12-28T01:00:00Z to 2026-12-28T03:00:00Z: 1.40 GHz, 81 C, power cap 25.0 W\n- 2026-12-28T03:00:00Z to 2026-12-28T04:00:00Z: 0.60 GHz, 82 C, power cap 17.5 W\n";
    assert_eq!(words(&got), said);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch hours told apart that were alike, a gap in the samples taken for a move, a speed that moved under one cap passed over, a figure
// that no sample holds told as 0, and samples of before the sampler wrote any taken for a reading.
#[test]
fn what_did_not_move_and_what_is_not_kept_are_said_as_such() {
    let gap = of(&(fast(1) + &fast(3)));
    assert_eq!((&gap["hours"], &gap["each"]), (&json!("2.0"), &json!([])));
    let speed = of(&(hour(1, ",\"cpu_ghz\":1.4") + &hour(2, ",\"cpu_ghz\":1.1")));
    assert_eq!(speed["each"].as_array().map(Vec::len), Some(2));
    assert_eq!(speed["low"], Value::Null);
    assert!(words(&speed).starts_with("The processor, at the mean of 2.0 h: 1.25 GHz, temperature not on record, power cap not on record.\n"));
    let none = of(&hour(1, ""));
    assert_eq!(none, Value::Null);
    assert_eq!(
        words(&none),
        "The processor: no sample of its speed, temperature and power cap was kept.\n"
    );
}

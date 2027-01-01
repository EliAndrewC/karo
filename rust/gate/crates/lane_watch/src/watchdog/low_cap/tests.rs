use std::fmt::Write as _;
use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{found, KIND};
use crate::watchdog::noted::handed;
use crate::watchdog::{stamp, Finding};

// 2027-01-01T05:00Z, midnight by the GM's clock
const MIDNIGHT: f64 = 1_798_779_600.0;
const HOUR: f64 = 3_600.0;

// The samples of the `n` tens of seconds to `now`, each of the cap that `cap` gives for its place from the last, while work ran or not.
fn samples(common: &Path, (now, n): (f64, u32), cap: impl Fn(u32) -> f64, worked: bool) {
    let mut all = String::from("no sample\n");
    for i in (0..n).rev() {
        let held = if worked {
            json!(["standalone S1"])
        } else {
            json!([])
        };
        let row = json!({"cpu_ghz": 0.55, "cpu_limit_w": cap(i), "fan_rpm": 6700, "held": held, "own": {"cpu_some": [0, 1.0, 0]}, "rustc": 0});
        // `utc` stands first, as the sampler writes it
        let row = row.to_string();
        let _ = writeln!(
            all,
            "{{\"utc\":\"{}\",{}",
            stamp(now - 10.0 * f64::from(i)),
            &row[1..]
        );
    }
    // one of a clock ahead, and one that holds no cap
    let _ = writeln!(
        all,
        "{}",
        json!({"utc": stamp(now + 60.0), "cpu_limit_w": 90.0})
    );
    let _ = writeln!(all, "{}", json!({"utc": stamp(now)}));
    let file = common.join(karo_gate_memory::memuse::SAMPLES);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, all).unwrap();
    std::fs::create_dir_all(karo_text::names::lane_dir(common)).unwrap();
}

fn at(t: &TempDir, now: f64) -> Vec<Finding> {
    found(t.path(), &|_| None, now)
}

// Catches a low cap not said, said at each check, lost with the child that read it, ended by the minutes for which Host raises the cap, or said
// of an idle machine; and a later stretch taken for the same.
// Asserts COORDINATOR_KEPT_AWAKE.low_cap_told.
#[test]
fn a_low_power_cap_is_said_once_a_stretch_with_the_ice_pack() {
    let t = TempDir::new("low-cap-once");
    let evening = MIDNIGHT - 3.0 * HOUR;
    // no sampler, a cap just over the line, no work, and too few samples
    std::fs::create_dir_all(karo_text::names::lane_dir(t.path())).unwrap();
    let night = |f: &Finding| f.kind != KIND;
    assert!(at(&t, evening).is_empty());
    samples(t.path(), (evening, 130), |_| 20.1, true);
    assert!(at(&t, evening).is_empty());
    samples(t.path(), (evening, 130), |_| 17.5, false);
    assert!(at(&t, evening).is_empty());
    samples(t.path(), (evening, 50), |_| 17.5, true);
    assert!(at(&t, evening).is_empty());
    // raised to 25 W for three and a half minutes of the twenty
    samples(
        t.path(),
        (evening, 130),
        |i| if (40..61).contains(&i) { 25.0 } else { 17.5 },
        true,
    );
    let first = at(&t, evening);
    assert_eq!(first.len(), 1);
    assert!(!night(&first[0]));
    for words in [
        "18.8 W at the mean over the last 20 minutes",
        "0.55 GHz, the fan at 6700 rpm",
        "ice pack under it has probably warmed up",
        "Tell the GM at once",
    ] {
        assert!(first[0].line.contains(words), "{words}: {}", first[0].line);
    }
    // the child may be killed before the watch has it
    assert_eq!(at(&t, evening + 10.0), first);
    handed(t.path(), &[KIND]);
    assert!(at(&t, evening + 20.0).is_empty());
    // it lasts
    samples(t.path(), (evening + 0.9 * HOUR, 130), |_| 17.5, true);
    assert!(at(&t, evening + 0.9 * HOUR).is_empty());
    // over an hour after the last, another
    let later = evening + 2.0 * HOUR;
    samples(t.path(), (later, 130), |_| 17.5, true);
    assert_eq!(at(&t, later).len(), 1);
    // one that cannot be noted is not said each minute
    let lane = karo_text::names::lane_dir(t.path());
    std::fs::remove_dir_all(&lane).unwrap();
    std::fs::write(&lane, "").unwrap();
    assert!(at(&t, later).is_empty());
}

// Catches the GM woken for a pack nobody is there to change, a night's low hours told nowhere, told twice, or told of a night that had none.
// Asserts COORDINATOR_KEPT_AWAKE.low_cap_told.
#[test]
fn a_low_cap_in_the_night_is_one_line_in_the_morning() {
    let t = TempDir::new("low-cap-night");
    let deep = MIDNIGHT + 3.0 * HOUR;
    samples(t.path(), (deep, 720), |_| 17.5, true);
    assert!(at(&t, deep).is_empty());
    let eight = MIDNIGHT + 8.0 * HOUR;
    assert!(at(&t, eight - 1.0).is_empty());
    let told = at(&t, eight);
    assert_eq!(told.len(), 1);
    assert_ne!(told[0].kind, KIND);
    assert!(told[0].line.contains("for the morning report, one line at most: the power cap stood at 20 W or less for 2.0 hours of the night"), "{}", told[0].line);
    assert_eq!(at(&t, eight + 60.0), told);
    handed(t.path(), &[told[0].kind]);
    assert!(at(&t, eight + 120.0).is_empty());
    // a night at full power says nothing, and is read once
    let next = MIDNIGHT + 32.0 * HOUR;
    samples(t.path(), (next - HOUR, 720), |_| 25.0, true);
    assert!(at(&t, next).is_empty() && at(&t, next + 60.0).is_empty());
}

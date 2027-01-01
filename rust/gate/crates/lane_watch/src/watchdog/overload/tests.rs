use std::cell::Cell;
use std::fmt::Write as _;
use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{cli, found, means, tally, Reads, KIND};
use crate::watchdog::noted::handed;
use crate::watchdog::{lines, stamp};

const NOW: f64 = 1_798_776_000.0;

// Eleven minutes of samples to `now`, each with the host's and our own waits `host` and `own`: processor, disk, memory.
fn samples(common: &Path, now: f64, host: [f64; 3], own: [f64; 3]) {
    let mut all = String::from("no sample\n");
    let of = |w: [f64; 3]| json!({"cpu_some": [99.0, 99.0, w[0]], "io_full": [99.0, 99.0, w[1]], "mem_full": [99.0, 99.0, w[2]]});
    for n in (0..65).rev() {
        let utc = stamp(now - 10.0 * f64::from(n));
        let _ = writeln!(
            all,
            "{}",
            json!({"utc": utc, "host": of(host), "own": of(own)})
        );
    }
    // one of a clock ahead
    let _ = writeln!(
        all,
        "{}",
        json!({"utc": stamp(now + 60.0), "own": of([0.0; 3])})
    );
    let file = common.join(karo_gate_memory::memuse::SAMPLES);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, all).unwrap();
}

fn clone(name: &str) -> TempDir {
    let t = TempDir::new(name);
    std::fs::create_dir_all(karo_text::names::lane_dir(t.path())).unwrap();
    t
}

// Catches an overload not said, said with no figures, said at each check or again within the hour, and a later one taken for the same.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn an_overload_is_said_once_with_who_uses_the_machine() {
    let t = clone("overload-once");
    let asked = Cell::new(0);
    let who = || {
        asked.set(asked.get() + 1);
        "WHO USES IT: git".to_owned()
    };
    let r = Reads {
        common: t.path(),
        env: &|_| None,
        who: &who,
    };
    // no sampler, and a machine under each line by a hair
    assert_eq!(found(&r, NOW), None);
    samples(t.path(), NOW, [49.9, 19.9, 4.9], [1.0; 3]);
    assert_eq!(found(&r, NOW), None);
    assert_eq!(asked.get(), 0);
    // the host's wait counts, and the processor's alone is enough
    samples(t.path(), NOW, [50.0, 2.0, 1.0], [30.0, 3.0, 1.0]);
    let f = found(&r, NOW).unwrap();
    assert_eq!(f.kind, KIND);
    assert!(f.line.starts_with("watchdog: THE MACHINE IS OVERLOADED - over the last 10 minutes work waited for a processor 50% (line 50), all work waited for the disk 3%, all work waited for memory 1%. WHO USES IT: git. Go through docs/process/question-lists/overload.md"), "{}", f.line);
    assert_eq!(lines(t.path())[0]["who"], "WHO USES IT: git");
    // the child that read it may be killed before the watch has it: it is given again, with no second look, until it was handed on
    assert_eq!(found(&r, NOW + 10.0), Some(f.clone()));
    samples(t.path(), NOW + 20.0, [0.0; 3], [1.0; 3]);
    assert_eq!(found(&r, NOW + 20.0), Some(f));
    handed(t.path(), &[KIND]);
    assert_eq!(found(&r, NOW + 30.0), None);
    // it lasts, and fifty minutes of less do not end it
    for more in [60.0, 3_000.0, 6_000.0] {
        samples(t.path(), NOW + more, [0.0; 3], [1.0, 2.0, 5.0]);
        assert_eq!(found(&r, NOW + more), None);
    }
    assert_eq!(asked.get(), 1);
    // over an hour after the last, another
    samples(t.path(), NOW + 9_700.0, [0.0; 3], [1.0, 20.0, 1.0]);
    assert!(found(&r, NOW + 9_700.0).is_some());
    assert_eq!(asked.get(), 2);
}

// Catches a look that ended before its record was written, taken for one that was said.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn a_look_cut_short_is_made_again() {
    let t = TempDir::new("overload-cut");
    samples(t.path(), NOW, [0.0; 3], [60.0, 0.0, 0.0]);
    let r = Reads {
        common: t.path(),
        env: &|_| None,
        who: &String::new,
    };
    // a file stands where the lane's directory belongs, so nothing can be written
    let lane = karo_text::names::lane_dir(t.path());
    std::fs::write(&lane, "").unwrap();
    assert_eq!(found(&r, NOW), None);
    std::fs::remove_file(&lane).unwrap();
    std::fs::create_dir_all(&lane).unwrap();
    assert!(found(&r, NOW + 60.0).is_some());
}

// Catches a knob that moves no line, and a length read over too few samples.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn the_lines_and_the_length_are_knobs() {
    let t = clone("overload-knobs");
    samples(t.path(), NOW, [0.0; 3], [40.0, 0.0, 0.0]);
    let env = |k: &str| match k {
        "LANE_WATCHDOG_OVERLOAD_CPU" => Some("40".to_owned()),
        "LANE_WATCHDOG_OVERLOAD_S" => Some("300".to_owned()),
        _ => None,
    };
    let r = Reads {
        common: t.path(),
        env: &env,
        who: &String::new,
    };
    let f = found(&r, NOW).unwrap();
    assert!(f
        .line
        .contains("last 5 minutes work waited for a processor 40% (line 40)"));
    let text = super::samples(t.path());
    assert!(means(&text, NOW, 1_200.0).is_some());
    assert_eq!(means(&text, NOW, 1_400.0), None);
}

// Catches an answer with no deed known or no reason, one to no overload, and an overload counted as answered by an older answer.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn an_overload_is_answered_by_what_was_done_and_counted_so() {
    let t = clone("overload-answer");
    let run = |did: &str, why: &str| {
        let env = |k: &str| match k {
            "DID" => Some(did.to_owned()),
            "WHY" => Some(why.to_owned()),
            _ => None,
        };
        let r = Reads {
            common: t.path(),
            env: &env,
            who: &|| "WHO".to_owned(),
        };
        cli(&r, NOW)
    };
    assert!(run("", "")
        .stdout
        .starts_with("overload: the sampler has too few lines"));
    samples(t.path(), NOW, [0.0; 3], [12.0, 2.0, 1.0]);
    assert_eq!(run("", "").stdout, "overload: over the last ten minutes work waited for a processor 12%, all work waited for the disk 2%, all work waited for memory 1%\nWHO\n");
    let refused = |did: &str, why: &str, words: &str| {
        let r = run(did, why);
        assert!(r.code == 2 && r.stderr.contains(words), "{}", r.stderr);
    };
    refused("slept", "two words", "DID=slept is none of these");
    refused("mended", "", "WHY= says");
    refused("mended", "a loop ended", "no overload has been said");
    let raised = json!({"event": "overload"});
    super::record(t.path(), &raised).unwrap();
    assert_eq!(
        run("mended, tests", "a loop ended").stdout,
        "overload: answered (mended, tests); so far: RAISED 1, UNANSWERED 0, WRONG 0; what was done: mended 1, tests 1\n"
    );
    super::record(t.path(), &raised).unwrap();
    assert_eq!(
        tally(&lines(t.path())),
        "RAISED 2, UNANSWERED 1, WRONG 0; what was done: mended 1, tests 1"
    );
    run("none", "nothing was slow");
    let log: Vec<Value> = lines(t.path());
    assert!(tally(&log).starts_with("RAISED 2, UNANSWERED 0, WRONG 1;"));
    assert!(tally(&[]).ends_with("what was done: nothing yet"));
}

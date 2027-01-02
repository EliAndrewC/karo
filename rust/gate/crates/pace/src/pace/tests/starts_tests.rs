// The git starts and the seconds of the mended crates' tests.

use serde_json::{json, Value};

use super::super::starts::report;
use super::{time, World, T0};

// Catches a run that counted nothing read as none started, a run of several crates or of a builder's in promotion's mean, a figure told
// before each crate has a run, the last promotion's count taken from a builder's run or an earlier one, and a crate mended since counted into the two figures.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn the_two_figures_are_of_the_runs_that_counted() {
    let w = World::new("pace-starts");
    let (lane, pace) = ("rust/gate/crates/lane", "rust/gate/crates/pace");
    let ran = |crates: &[&str], make: &str, starts: Option<u64>| {
        let mut v = json!({"crates": crates, "make": make});
        if let Some(n) = starts {
            v["git_starts"] = Value::from(n);
        }
        w.line(("S1", "b2"), "test", 10, &v);
    };
    let ends = |words: &str| report(&w.place.common, time(T0)).ends_with(words);
    ran(&[lane], "check-tier", None);
    assert!(ends("\nMENDED SECONDS none\nMOST STARTS none\n"));
    ran(&[lane], "check-tier", Some(84));
    ran(&[lane], "builder-checks", Some(90));
    ran(&[lane, pace], "check-tier", Some(900));
    assert!(ends("\nMENDED SECONDS none\nMOST STARTS 90\n"));
    ran(&[pace], "check-tier", Some(0));
    let hand_in = "rust/gate/crates/land_hand_in";
    ran(&[hand_in], "check-tier", Some(700));
    ran(&[hand_in], "check-tier", Some(300));
    ran(&[hand_in], "builder-checks", Some(310));
    let lines = [
        "rust/gate/crates/lane: runs counted 2, at most 90 git starts; 60.0 s in the mean of 1 at promotion, 84 git starts in the last",
        "rust/gate/crates/pace: runs counted 1, at most 0 git starts; 60.0 s in the mean of 1 at promotion, 0 git starts in the last",
        "rust/gate/crates/land_hand_in: runs counted 3, at most 700 git starts; 60.0 ± 0.00 s in the mean of 2 at promotion, 300 git starts in the last",
        "MENDED SECONDS 120.0\nMOST STARTS 90\n",
    ];
    assert_eq!(report(&w.place.common, time(T0)), lines.join("\n"));
    assert_eq!(w.cli(&["starts"]).1, 0);
}

// Would catch the error of the two figures' sum left out once each crate has two runs in promotion.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn the_sum_s_error_is_told_once_each_crate_has_two_runs() {
    let w = World::new("pace-starts-two");
    for krate in ["lane", "pace", "land_hand_in"] {
        let v = json!({"crates": [format!("rust/gate/crates/{krate}")], "make": "check-tier", "git_starts": 1});
        w.line(("S1", "b2"), "test", 10, &v);
        w.line(("S1", "b2"), "test", 10, &v);
    }
    assert!(report(&w.place.common, time(T0)).contains("MENDED SECONDS 120.0 ±"));
}

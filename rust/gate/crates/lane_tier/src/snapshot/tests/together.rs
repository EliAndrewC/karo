// The checks that can compile start together, each judged by its own output, and the run's one file holds all of it whole.

use std::sync::{Condvar, Mutex};
use std::time::Duration;

use serde_json::json;

use super::order::{tier, world};
use super::*;

const TESTS: &str = "rust-changed";
const SUITES: &str = "hooks-changed";

// Who has started, for a check that ends only once another runs beside it.
#[derive(Default)]
struct Met {
    on: Mutex<usize>,
    moved: Condvar,
}

impl Met {
    // Whether two checks run at once.
    fn both(&self) -> bool {
        let mut on = self.on.lock().unwrap();
        *on += 1;
        self.moved.notify_all();
        let long = Duration::from_secs(60);
        let (on, _) = self
            .moved
            .wait_timeout_while(on, long, |on| *on < 2)
            .unwrap();
        *on == 2
    }
}

// One step over `checks` with `together` the make of those that run at once.
fn stepped(w: &World, checks: &[&str], together: &(dyn Fn(&Path, &str, &Path) -> i32 + Sync)) {
    let checks: Vec<String> = checks.iter().map(|c| (*c).to_owned()).collect();
    let t = |c: &str| brought(&w.common, c);
    let alone = |_: &Path, target: &str, _: &Path| panic!("{target} was run by itself");
    let tier = Tier {
        together: Some(together),
        ..tier(w, &checks, &t, &alone)
    };
    step(&tier, &mut None).unwrap();
}

fn attempt(w: &World) -> String {
    std::fs::read_to_string(w.common.join("karo-lane/attempts/check-1.log")).unwrap()
}

fn append(file: &Path, text: &str) {
    super::super::append_to(file, text).unwrap();
}

// Would catch checks still run in turn, a check judged by what another wrote, two outputs mixed line by line, and the crates' tests written
// where nobody looks while they run.
// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
#[test]
fn two_long_checks_run_at_once_and_each_is_judged_by_its_own_output() {
    let w = world("together-both");
    let s = w.hand_in("b.txt");
    let met = Met::default();
    let make = |_: &Path, target: &str, file: &Path| {
        // the tests' output goes to the file that is looked at, wherever the setting names them
        assert_eq!(target == TESTS, file.ends_with("check-1.log"), "{target}");
        append(file, &format!("{target} began\n"));
        assert!(met.both(), "{target} ran alone");
        append(file, &format!("{target} ended\n"));
        if target == SUITES {
            append(
                file,
                "karo-gate.sh: not run in promotion: 'check x' - left\n",
            );
        }
        0
    };
    stepped(&w, &[SUITES, TESTS], &make);
    assert_eq!(w.tip(DEVELOP), s);
    let run = of(&w, "run").remove(0);
    let said: Vec<_> = run["checks"].as_array().unwrap().iter().collect();
    assert_eq!(said.len(), 2);
    for (c, (target, left)) in said.iter().zip([(SUITES, json!(1)), (TESTS, Value::Null)]) {
        assert_eq!((&c["target"], &c["code"]), (&json!(target), &json!(0)));
        assert_eq!((&c["left"], &c["together"]), (&left, &json!(true)));
    }
    let text = attempt(&w);
    for target in [SUITES, TESTS] {
        let whole = format!("{target} began\n{target} ended\n");
        assert!(text.contains(&whole), "{text}");
    }
    let beside = w
        .common
        .join("karo-lane/attempts/check-1-hooks-changed.log");
    // while it ran, the run's file said where its words were
    assert!(text.contains(&beside.display().to_string()), "{text}");
    assert!(!beside.exists());
}

// Would catch a red lost beside a green, and a check that broke off taken for passed.
// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
#[test]
fn each_red_of_checks_run_at_once_is_named_and_one_that_broke_off_is_red() {
    let w = world("together-red");
    w.hand_in("b.txt");
    let d = w.tip(DEVELOP);
    let make = |_: &Path, target: &str, _: &Path| {
        assert_ne!(target, SUITES, "broke off");
        2
    };
    stepped(&w, &[TESTS, SUITES, "later"], &make);
    let run = of(&w, "run").remove(0);
    let mut red: Vec<&str> = run["red"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    red.sort_unstable();
    assert_eq!(red, [SUITES, "later", TESTS]);
    assert_eq!(w.tip(DEVELOP), d);
}

// Each `run` line of the correctness tier names every check it ran with its exit and minutes (`checks`), and the snapshot's own the
// minutes before its first check (`setup_minutes`), so a slow promotion's time is placed check by check.

use std::cell::Cell;

use serde_json::json;

use super::*;

// One step over a clock that `make` moves on by `secs` of the target it runs (60 where unnamed), each target's exit `run`'s.
fn step_timed(w: &World, secs: &[(&str, f64)], run: &dyn Fn(&Path, &str, &Path) -> i32) -> bool {
    let checks = checks();
    let at = Cell::new(100.0);
    let clock = || at.get();
    let t = |c: &str| brought(&w.common, c);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let took = secs
            .iter()
            .find(|(n, _)| *n == target)
            .map_or(60.0, |(_, s)| *s);
        at.set(at.get() + took);
        run(tree, target, attempt)
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        together: None,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap()
}

#[test]
fn a_snapshot_s_run_line_names_each_check_with_its_exit_and_minutes() {
    let w = World::new("check-timed");
    let m = Make {
        codes: vec![("hooks-test", 2)],
        calls: RefCell::new(Vec::new()),
    };
    w.hand_in("b.txt");
    step_timed(
        &w,
        &[("rust-test", 90.0), ("hooks-test", 3.0)],
        &|a, b, c| m.run(a, b, c),
    );
    let run = of(&w, "run").remove(0);
    assert_eq!(
        run["checks"],
        json!([
            {"target": "rust-test", "code": 0, "minutes": 1.5},
            {"target": "hooks-test", "code": 2, "minutes": 0.05},
        ])
    );
    assert_eq!(run["setup_minutes"], 0.0);
    // the whole run's minutes stand beside them, to the tenth
    assert_eq!(run["minutes"], 1.6);
}

// A command that develop's kept tools do not know is not run in promotion: its check stays green and says how many were left, each
// line counted on the check that wrote it.
#[test]
fn a_command_left_to_validation_is_counted_on_its_check_and_is_no_red() {
    let w = World::new("check-left");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    w.hand_in("b.txt");
    step_timed(&w, &[], &|tree, target, attempt| {
        let code = m.run(tree, target, attempt);
        if target == "rust-test" {
            let said = "karo-gate.sh: not run in promotion: 'rust recount' - develop's kept karo-rust, 0123456789, has no \"recount\"; left to validation\n";
            let text = std::fs::read_to_string(attempt).unwrap() + said;
            std::fs::write(attempt, text).unwrap();
        }
        code
    });
    let run = of(&w, "run").remove(0);
    assert_eq!(run["code"], 0);
    assert_eq!(
        run["checks"],
        json!([
            {"target": "rust-test", "code": 0, "minutes": 1.0, "left": 1},
            {"target": "hooks-test", "code": 0, "minutes": 1.0},
        ])
    );
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a check whose `make` and what it starts compute and whose entry says nothing of it, so that `make step-times` cannot tell a slow
// processor from a slow check, and the seconds of one check told of the next.
#[test]
fn a_check_s_entry_says_the_processor_seconds_of_its_make() {
    let w = World::new("check-timed-cpu");
    let recipe = "check-tier:\n\t@:\nhooks-test:\n\t@echo\nrust-test:\n\t@head -c 200000000 /dev/zero | cksum\n";
    std::fs::write(w.root.join("Makefile"), recipe).unwrap();
    w.hand_in("b.txt");
    step_timed(&w, &[], &|_, target, attempt| {
        super::super::make(&w.root, target, attempt)
    });
    let run = of(&w, "run").remove(0);
    let cpu = |target: &str| {
        let all = run["checks"].as_array().unwrap().iter();
        let mut own = all.filter(|c| c["target"] == target);
        own.next().unwrap()["cpu"].as_f64().unwrap()
    };
    assert!(cpu("rust-test") > 0.02 && cpu("hooks-test") < cpu("rust-test"));
}

// A check repeated in a counted loop is refused before it starts, and the repeats of a built test program add up to the 10 minutes.

use super::trial::{ran, sh, typed};
use super::{put, refusal, world};

const LOOPED: &str = "for i in $(seq \"$1\"); do\n  for c in a b; do echo $c; done\n  said=$(KARO_GATE_OWN_BUILD=1 make rust-test CRATE=rust/x ONLY=\"fast_\" 2>&1)\ndone\n";

// Catches F536.T01's 138 minutes: a loop of `make rust-test`, by hand, by `make under-load` or in a script, started with no count or minutes.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn a_check_repeated_in_a_counted_loop_is_refused_before_it_starts() {
    let w = world("repeat", &["T06"], "");
    typed(&w, "Check");
    let file = w.tree.join("docs/process/X/measurements/d/loaded.sh");
    put(&file, LOOPED);
    let by_cd = format!(
        "cd {}; bash docs/process/X/measurements/d/loaded.sh 25 14 5400 > /tmp/470-t06-r.txt",
        w.tree.display()
    );
    let commented = format!(
        "cat > /tmp/470-t06-c.sh <<'E'\n# the builder's proof, it goes on\n{LOOPED}# and that's all\nE\nbash /tmp/470-t06-c.sh 20"
    );
    let written = format!("cat > /tmp/470-t06-l.sh <<'E'\n{LOOPED}E\nbash /tmp/470-t06-l.sh 20");
    for cmd in [
        "for i in $(seq 20); do make rust-test CRATE=rust/x; done",
        "for i in 1 2 3; do touch /tmp/470-t06-x; timeout 170 make builder-checks CRATE=rust/x; done",
        "for ((i=0;i<9;i++)); do make crate-checks CRATE=rust/x",
        "make under-load CMD=\"make rust-test CRATE=rust/x FRESH=1\" COPIES=2 LOOPS=9 MAX_MINUTES=5",
        "for i in $(seq 25); do make rust-test CRATE=rust/x || break; done",
        "for i in $(seq 25); do make rust-test CRATE=rust/x || exit 1; done # it goes on",
        // an escaped `#` opens no comment
        "for i in 1 2; do echo \\#; make rust-test CRATE=rust/x; done",
        &by_cd,
        &commented,
        &written,
    ] {
        let said = w.bash(cmd);
        let text = refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"));
        assert!(text.contains("470 T06 repeats a whole check"), "{text}");
        assert!(text.contains("make under-load CMD="), "{text}");
    }
    let passed = format!("TRIAL_OK=\"5 x 1 = 5 minutes: the check is what changed\" {by_cd}");
    assert!(w.bash(&passed).is_empty());
    let bare = w.bash(&format!("TRIAL_OK=\"the check is what changed\" {by_cd}"));
    assert!(refusal(&bare).is_some_and(|t| t.contains("its figures with it")));
    // the script mended to run the built program is refused no more
    put(&file, "for i in $(seq 9); do ./built; done");
    assert!(w.bash(&by_cd).is_empty());
}

// Catches a refusal of correct work: each crate once, a wait, busy loops beside one run, a loop written and not run, a built program.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn what_repeats_no_check_passes() {
    let w = world("repeat-pass", &["T06"], "");
    typed(&w, "Check");
    let only_written = format!("cat > /tmp/470-t06-w.sh <<'E'\n{LOOPED}E\nls");
    for cmd in [
        "for c in rust/x rust/y; do make rust-test CRATE=$c; done",
        "for i in 1 2 3; do timeout 170 make builder-checks CRATE=rust/x > /tmp/470-t06-b.log; grep -q 'goes on' /tmp/470-t06-b.log || break; done",
        "while ! make builder-checks CRATE=rust/x; do :; done",
        "for i in 1 2; do sh -c 'while :; do :; done' & done; make rust-test CRATE=rust/x",
        "for i in $(seq 9); do echo 'make rust-test'; done",
        "make under-load CMD=\"/t/debug/deps/x-1 --exact a\" COPIES=6 LOOPS=9 MAX_MINUTES=5",
        "bash /tmp/470-t06-none.sh rust-test",
        &only_written,
    ] {
        assert!(w.bash(cmd).is_empty(), "{cmd}");
    }
    typed(&w, "Measurement");
    let looped = "for i in $(seq 20); do make rust-test CRATE=rust/x; done";
    assert!(w.bash(looped).is_empty(), "such runs are its job");
}

// Catches repeats of a built program that are each short and together pass the 10 minutes, in a task that is no speed-up.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn the_repeats_of_a_built_program_add_up_to_the_ten_minutes() {
    let w = world("repeat-min", &["T06"], "");
    typed(&w, "Check");
    let load = "make under-load CMD=\"/t/debug/deps/x-1 a\" COPIES=6 LOOPS=9 MAX_MINUTES=5";
    let hand = "B=/t/debug/deps/x-1; for i in $(seq 50); do $B a; done";
    ran(&w, &[(sh(load), 0, 2), (sh(hand), 6, 9)]);
    assert!(w.bash(load).is_empty(), "10 minutes are the most");
    ran(&w, &[(sh(load), 0, 5), (sh(hand), 6, 12)]);
    for cmd in [load, hand] {
        let said = w.bash(cmd);
        assert!(refusal(&said).is_some_and(|t| t.contains("repeated tests")));
    }
    assert!(w.bash("make rust-test CRATE=rust/x").is_empty());
}

// Catches a bound that is read only once it has been waited: the plan review's `MAX_MINUTES=60` in a task with minutes left.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn a_bound_that_would_pass_what_is_left_of_the_ten_minutes_is_refused() {
    let w = world("repeat-bound", &["T06"], "");
    typed(&w, "Check");
    let load = |m: &str| {
        format!("make under-load CMD=\"/t/debug/deps/x-1 a\" COPIES=6 LOOPS=9 MAX_MINUTES={m}")
    };
    assert!(w.bash(&load("10")).is_empty());
    for (minutes, says) in [("60", "MAX_MINUTES=60 more"), ("$M", "MAX_MINUTES=60 more")] {
        let said = w.bash(&load(minutes));
        assert!(
            refusal(&said).is_some_and(|t| t.contains(says)),
            "{minutes}"
        );
    }
    ran(&w, &[(sh(&load("5")), 0, 4)]);
    assert!(w.bash(&load("6")).is_empty());
    let said = w.bash(&load("7"));
    assert!(refusal(&said).is_some_and(|t| t.contains("at most 6,")));
    // one that a script gives
    let inside = format!(
        "cat > /tmp/470-t06-u.sh <<'E'\n{}\nE\nbash /tmp/470-t06-u.sh",
        load("60")
    );
    let said = w.bash(&inside);
    let text = refusal(&said).unwrap_or("nothing");
    assert!(text.contains("MAX_MINUTES=60 more"), "{text}");
    let passed = format!(
        "TRIAL_OK=\"54 x 0.5 = 27 minutes: a rare red\" {}",
        load("30")
    );
    assert!(w.bash(&passed).is_empty());
}

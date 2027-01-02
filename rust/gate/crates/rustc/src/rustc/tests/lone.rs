// One test timed alone (`lone.rs`): the ratio of the machine's moment, what a reading says of a bar, and the runs between two loops.

use std::cell::{Cell, RefCell};
use std::time::Duration;

use super::*;
use crate::rustc::alive::{Bound, ENDED};
use crate::rustc::lone::{beat, load, machine, Timer, Took, APART, KNOWN, MOST};
use crate::rustc::run::run_seen;
use crate::rustc::spent::noted;

const DAY: f64 = 86_400.0;

// Catches a ratio told before enough loops are in, a least that is not the least, one never lowered or learned anew, and loops added by every timing.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn the_least_loop_is_learned_over_runs_lowered_and_learned_anew() {
    let dir = scratch("calm-loop");
    let at = dir.join("deep/calm.json");
    let turns = Cell::new(0);
    let now = |key: &str, first: bool, day: f64, took: f64| {
        turns.set(0);
        let turn = || {
            turns.set(turns.get() + 1);
            (took, took)
        };
        let met = load((&at, key), (first, day * DAY), 1, &turn);
        met.map(|l| l.ratio)
    };
    let apart = APART / DAY;
    for run in 0..KNOWN / 50 - 1 {
        let day = (0..run).fold(1.0, |d, _| d + apart);
        assert_eq!(now("cpu", true, day, 2.0), None, "run {run}");
        assert_eq!((turns.get(), now("cpu", false, day, 4.0)), (51, None));
    }
    assert_eq!(now("cpu", true, 1.0 + 3.0 * apart, 3.0), Some(1.5));
    assert_eq!((now("cpu", true, 2.0, 1.0), turns.get()), (Some(1.0), 1));
    assert_eq!(now("cpu", false, 2.0, 5.0), Some(5.0));
    assert_eq!(now("another", false, 2.0, 5.0), None);
    assert_eq!(now("cpu", false, 40.0, 5.0), None);
    // several loops are read together, and the least of them kept, by the clock and by the processor's time apart
    let lengths = RefCell::new(vec![(1.0, 0.5), (0.5, 1.0), (2.5, 0.75)]);
    let turn = || lengths.borrow_mut().pop().unwrap();
    std::fs::write(
        &at,
        "{\"cpu\":{\"since\":0.0,\"least\":1.0,\"cpu\":0.6,\"loops\":200}}",
    )
    .unwrap();
    let both = Load {
        ratio: 4.0 / 1.5,
        slower: 1.5,
    };
    assert_eq!(load((&at, "cpu"), (false, DAY), 3, &turn), Some(both));
}

// Catches a least learned wholly in one stretch of load: batches that follow each other at once, one taken just before its time, a time of the last batch lost when a
// loop lowers the least between two, and a row kept before batches had a time, which stays known with its 200 loops and else learns on.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn the_batches_of_loops_are_taken_far_apart() {
    let dir = scratch("calm-apart");
    let at = dir.join("calm.json");
    let now = |first: bool, seconds: f64, took: f64| {
        let turns = Cell::new(0);
        let turn = || {
            turns.set(turns.get() + 1);
            (took, took)
        };
        let met = load((&at, "cpu"), (first, seconds), 1, &turn);
        (turns.get(), met.map(|l| l.slower))
    };
    assert_eq!(now(true, DAY, 3.0), (51, None));
    for run in 1..9 {
        assert_eq!(now(true, DAY + 60.0 * f64::from(run), 3.0), (1, None));
    }
    assert_eq!(now(false, DAY + 600.0, 2.0), (1, None));
    assert_eq!(now(true, DAY + APART - 1.0, 3.0), (1, None));
    assert_eq!(now(true, DAY + APART, 3.0), (51, None));
    let old = |loops: usize| {
        let row =
            format!("{{\"cpu\":{{\"since\":0.0,\"least\":1.0,\"cpu\":1.0,\"loops\":{loops}}}}}");
        std::fs::write(&at, row).unwrap();
    };
    old(KNOWN);
    assert_eq!(now(true, DAY, 2.0), (1, Some(2.0)));
    old(KNOWN - 50);
    assert_eq!(now(true, DAY, 2.0), (51, Some(2.0)));
}

// Catches a machine whose name is not read, and a beat that keeps nothing or answers from one run.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_repository_keeps_the_least_by_the_processor_s_name() {
    assert_eq!(
        machine("processor\t: 0\nmodel name\t: A 7: B\n"),
        Some("A 7: B")
    );
    assert_eq!(machine("processor\t: 0\n"), None);
    let (root, ..) = fakes::crates_held();
    let beat = beat(&root);
    assert_eq!((beat(1), beat(2)), (None, None));
    let common = karo_gate_core::codeid::common_git_dir(&root).unwrap();
    let kept = std::fs::read_to_string(common.join("karo-cache/calm-loop.json")).unwrap();
    assert!(kept.contains("\"loops\":50"), "{kept}");
}

fn took(seconds: f64, ratio: Option<f64>) -> Took {
    Took {
        seconds,
        ratio,
        wait: ratio,
        floor: 0.0,
        ended: false,
        passed: true,
    }
}

// Catches a bar not raised by the ratio, or not held further off where much of it was waiting or it is not known.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_reading_is_past_a_bar_by_its_calm_time_and_further_the_busier_the_machine() {
    let least = [
        (Some(1.0), 0.5),
        (Some(3.0), 1.5),
        (Some(4.0), 4.0),
        (None, 5.0),
    ];
    for (ratio, seconds) in least {
        assert!(took(seconds, ratio).over(0.5), "{ratio:?}");
        assert!(!took(seconds - 0.01, ratio).over(0.5), "{ratio:?}");
    }
}

// Catches a limit held against the whole ratio, which a processor held slow is past at any hour, one that lets a long wait by, and a reading of unknown load taken for a calm one.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_slow_processor_makes_no_machine_busy_and_waiting_does() {
    let read = |loops: Option<[(f64, f64); 2]>| {
        let loops = RefCell::new(loops.map(Vec::from));
        let beat = |_| {
            let (ratio, slower) = loops.borrow_mut().as_mut()?.pop()?;
            Some(Load { ratio, slower })
        };
        let alone = |_: &[String], _: Option<Duration>| fakes::says(0, "test a ... ok <0.100s>\n");
        let took = Timer::new(&beat).run(("a", 0.0), None, &alone).unwrap();
        // a bar that its time is at, and one that it is past twice over
        let bar = took.calm();
        (
            took.steady(),
            took.over(bar),
            took.over(bar / 2.0),
            took.load(),
        )
    };
    let said = |load: &str| load.to_owned();
    assert_eq!(
        read(Some([(10.0, 10.0), (7.0, 7.0)])),
        (true, true, true, said("load 10.0, waiting 1.0"))
    );
    assert_eq!(
        read(Some([(10.0, 8.0), (9.0, 3.0)])),
        (true, true, true, said("load 10.0, waiting 3.0"))
    );
    // the larger wait of the two loops counts, whichever of them it was
    for loops in [[(4.0, 1.0), (10.0, 8.0)], [(10.0, 8.0), (4.0, 1.0)]] {
        let busy = (false, false, true, said("load 10.0, waiting 4.0"));
        assert_eq!(read(Some(loops)), busy);
    }
    // a loop that used more of the processor than its time over the least says waited for nothing
    assert!(read(Some([(2.0, 4.0), (2.0, 4.0)]))
        .3
        .ends_with("waiting 1.0"));
    assert_eq!(read(None), (false, false, false, said("load unknown")));
}

// Catches a floor that is not told, one that a busy machine still holds in doubt, and one that no run reached.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn what_the_processor_time_shows_is_sure_at_any_load() {
    let at = |floor| Took {
        floor,
        ..took(4.0, Some(20.0))
    };
    assert_eq!((at(0.5).calm(), at(0.1).calm()), (0.5, 0.2));
    assert!(at(0.5).over(0.5) && !at(0.49).over(0.5));
}

// Catches a floor with the program's own start in it, or with what a slow processor added to that start, one not divided by how slow the processor went, one of the slower of the two loops, one over the time read, one
// under 0, and one told where no load is known.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn the_floor_is_the_run_s_own_processor_time_at_the_processor_s_speed() {
    let floor = |used: f64, slower: Option<[f64; 2]>| {
        let mut slower = slower.map(Vec::from);
        let loops = RefCell::new(slower.take());
        let beat = |_| {
            let slower = loops.borrow_mut().as_mut()?.pop()?;
            Some(Load { ratio: 4.0, slower })
        };
        let alone = |_: &[String], _: Option<Duration>| {
            noted(used, 0);
            fakes::says(0, "test a ... ok <0.400s>\n")
        };
        Timer::new(&beat)
            .run(("a", 0.0), None, &alone)
            .unwrap()
            .floor
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(near(floor(0.32, Some([2.0, 3.0])), 0.14));
    assert!(near(floor(0.32, Some([3.0, 2.0])), 0.14));
    // a fast test on a processor ten times slower, its start drawn out as much: 5 ms, not 23
    assert!(near(floor(0.25, Some([10.0, 10.0])), 0.005));
    assert!(near(floor(3.0, Some([1.0, 1.0])), 0.4));
    assert!(near(floor(0.01, Some([1.0, 1.0])), 0.0));
    assert!(near(floor(0.32, None), 0.0));
}

// Catches loops far shorter than the test, a run held to the quieter of the two loops beside it, a loop timed twice between two runs, a limit not raised by the load, and a run ended
// or without a time read as a fast one.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn each_run_stands_between_two_loops_and_is_ended_at_its_limit() {
    let loops = RefCell::new(vec![Some(1.0), None, Some(1.0), Some(2.0), Some(1.5)]);
    let counts = RefCell::new(Vec::new());
    let beat = |count| {
        counts.borrow_mut().push(count);
        loops.borrow_mut().pop().unwrap().map(met)
    };
    let mut timer = Timer::new(&beat);
    let limits = RefCell::new(Vec::new());
    let says = |out: &'static str, err: &'static str| {
        let limits = &limits;
        move |_: &[String], most: Option<Duration>| {
            limits.borrow_mut().push(most.map(|m| m.as_secs_f64()));
            Ran {
                code: 0,
                stdout: out.to_owned(),
                stderr: err.to_owned(),
            }
        }
    };
    let ok = says("test a ... ok <9.000s>\ntest b ... ok <0.400s>\n", "");
    assert_eq!(
        timer.run(("b", 9.0), Some(5.0), &ok),
        Some(took(0.4, Some(2.0)))
    );
    let ended = Took {
        ended: true,
        ..took(10.0, Some(2.0))
    };
    let cut = says("", ENDED);
    assert_eq!(timer.run(("b", 0.03), Some(5.0), &cut), Some(ended));
    assert_eq!(timer.run(("b", 0.0), None, &ok), Some(took(0.4, None)));
    assert_eq!(timer.run(("b", 0.0), Some(5.0), &says("", "")), None);
    assert_eq!(*limits.borrow(), [Some(7.5), Some(10.0), None, Some(5.0)]);
    // as many loops as the test is long, and those after it stand before a test no longer
    assert_eq!(*counts.borrow(), [MOST, MOST, 2, 1, 1]);
}

// Catches a run past its limit left going, or its end not said.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_run_past_its_limit_is_ended_and_no_record_is_made() {
    let bound = Bound::end(Duration::from_millis(1));
    let words = ["60".to_owned()];
    let (ran, record) = run_seen(None, "sleep", &words, &BTreeMap::new(), Some(&bound));
    assert_eq!((ran.code, ran.stderr.as_str(), record), (1, ENDED, None));
}

// `make test-times`: each test of a crate timed alone, over a fake cargo and a stand-in test binary.

use std::collections::BTreeSet;

use super::*;
use crate::rustc::times::{test_times, BAR, END_TO_END};

// A fake cargo whose `--no-run` build names one test binary, `<target>/a-lib`, and fails for a crate whose manifest says `broken`.
fn one_binary(c: &fakes::Call) -> Ran {
    if !c.opens("test --no-run --message-format=json --quiet --tests ") {
        return fakes::says(0, "");
    }
    let manifest = std::fs::read_to_string(c.words.last().unwrap()).unwrap();
    if manifest.contains("broken") {
        return fakes::errs(101, "error: could not compile\n");
    }
    fakes::says(0, &fakes::names(c, "a-lib", "lib"))
}

// The stand-in binary: its tests listed; the run of all together gives each its time, and a run of one notes its test and its TMPDIR.
// Together `m::slow` takes 0.250 s, `m::whole_run` 0.150 s, `m::broken` fails, `m::off` is ignored, `m::lost` gives no time, and the three
// `m::quick` ones and `m::quicker` are fast; alone every test that gives a time takes 0.150 s, `m::slow` 0.250 s.
fn binary(c: &fakes::Call) -> Ran {
    if c.words[0] == "--list" {
        let names = [
            "m::slow",
            "m::whole_run",
            "m::broken",
            "m::off",
            "m::lost",
            "m::quick_a",
            "m::quick_b",
            "m::quick_c",
            "m::quicker",
        ];
        let listed: String = names.iter().map(|n| format!("{n}: test\n")).collect();
        return fakes::says(0, &(listed + "bench_it: benchmark\n"));
    }
    if !c.words.iter().any(|w| w == "--exact") {
        fakes::noted(c.beside, "whole", "whole");
        let took = [
            ("m::slow", "ok <0.250s>"),
            ("m::whole_run", "ok <0.150s>"),
            ("m::broken", "FAILED <0.001s>"),
            ("m::off", "ignored"),
            ("m::quick_a", "ok <0.004s>"),
            ("m::quick_b", "ok <0.003s>"),
            ("m::quick_c", "ok <0.002s>"),
            ("m::quicker", "ok <0.000s>"),
        ];
        let lines: String = took
            .iter()
            .map(|(n, t)| format!("test {n} ... {t}\n"))
            .collect();
        return fakes::says(101, &lines);
    }
    let (test, tmp, krate) = (&c.words[3], c.var("TMPDIR"), c.var("CARGO_PKG_NAME"));
    fakes::noted(c.beside, "runs", &format!("run {test} {tmp} {krate}"));
    let took = if test == "m::slow" { "0.250" } else { "0.150" };
    let line = format!("test {test} ... ok <{took}s>\n");
    fakes::says(0, if test == "m::lost" { "" } else { &line })
}

fn timed_world() -> (TempDir, Held<World>) {
    let (root, a, _) = two_crates();
    std::fs::write(&a, "[package]\nname = \"pkg-a\"\n").unwrap();
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        format!("//! x\n#[test]\nfn slow() {{}}\n// {END_TO_END} the real command.\n#[test]\nfn whole_run() {{}}\n"),
    )
    .unwrap();
    let world = fakes::world_of(&root, one_binary);
    fakes::give(&world.target.join("a-lib"), binary);
    (root, world)
}

fn runs(world: &World) -> Vec<String> {
    runs_of(&world.target, "runs")
}

fn runs_of(beside: &Path, file: &str) -> Vec<String> {
    std::fs::read_to_string(beside.join(file))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn ran_of(world: &World, test: &str) -> usize {
    let word = format!("run {test} ");
    runs(world).iter().filter(|r| r.starts_with(&word)).count()
}

// Catches a test timed alone that the run of all showed fast, one at the bar there (or with no time there) not timed alone, an ignored
// test run or told as failed, and a failure seen only in the run of all left unsaid.
#[test]
fn only_the_tests_near_the_bar_are_timed_alone_each_run_in_a_fresh_tmpdir() {
    let (_root, world) = timed_world();
    let done = test_times(&world, &["rust/a".to_owned()], 0.1, 2);
    assert_eq!(done.code, 0, "{}", done.stderr);
    // at the bar there: two runs each while over it; no time there: timed alone; the three slowest under it: timed alone
    for test in ["m::slow", "m::whole_run", "m::lost"] {
        assert_eq!(ran_of(&world, test), 2, "{test}");
    }
    for test in ["m::quick_a", "m::quick_b", "m::quick_c"] {
        assert_eq!(ran_of(&world, test), 2, "{test}");
    }
    for test in ["m::quicker", "m::broken", "m::off"] {
        assert_eq!(ran_of(&world, test), 0, "{test}");
    }
    let ran = runs(&world);
    assert!(ran.iter().all(|r| r.ends_with(" pkg-a")));
    let tmps: BTreeSet<&str> = ran.iter().map(|r| r.split(' ').nth(2).unwrap()).collect();
    assert_eq!(tmps.len(), ran.len(), "a fresh TMPDIR each run: {ran:?}");
    assert!(tmps.iter().all(|t| !Path::new(t).exists()));
    assert_eq!(runs_of(&world.target, "whole").len(), 1);
    let out = &done.stdout;
    assert!(
        out.contains("rust/a: 8 test(s), run once together"),
        "{out}"
    );
    assert!(
        out.contains("FAILED m::broken") && !out.contains("m::off"),
        "{out}"
    );
}

// Catches a run of a test repeated after one has shown it under the bar, which the least of them can only confirm.
#[test]
fn a_test_once_under_the_bar_is_not_run_again() {
    let (_root, world) = timed_world();
    let done = test_times(&world, &["rust/a".to_owned()], 0.2, 3);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(ran_of(&world, "m::slow"), 3);
    assert_eq!(ran_of(&world, "m::whole_run"), 1);
}

#[test]
fn a_test_over_the_bar_is_listed_and_a_declared_end_to_end_one_marked() {
    let (_root, world) = timed_world();
    let done = test_times(&world, &["rust/a".to_owned()], 0.1, 1);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let marked: Vec<&str> = done
        .stdout
        .lines()
        .filter(|l| l.contains("declared end-to-end,"))
        .collect();
    assert_eq!(marked.len(), 1, "{}", done.stdout);
    assert!(marked[0].contains("m::whole_run"));
    assert!(
        done.stdout
            .contains("over the bar, 1 of them declared end-to-end"),
        "{}",
        done.stdout
    );
}

#[test]
fn a_build_that_fails_times_nothing_and_no_crate_is_a_usage_error() {
    let (root, world) = timed_world();
    std::fs::write(
        root.join("rust/b/Cargo.toml"),
        "[package]\nname = \"broken\"\n",
    )
    .unwrap();
    let done = test_times(&world, &["rust/b".to_owned()], BAR, 1);
    assert_eq!(done.code, 1);
    assert!(
        done.stderr.contains("rust/b: the tests did not build")
            && done.stderr.contains("could not compile")
    );
    assert!(runs(&world).is_empty());
    // through the command line: no crate is a usage error, and `--check` is no flag of it
    let none = dispatch(&world, &["test-times".to_owned()]);
    assert_eq!(none.code, 2);
    assert!(none.stderr.contains("make test-times CRATE=<crate dir>"));
    let flagged = dispatch(&world, &["test-times".to_owned(), "--check".to_owned()]);
    assert_eq!(flagged.code, 2);
    assert!(flagged
        .stderr
        .contains("karo-gate rust test-times [--git] --crate DIR..."));
    let named = dispatch(
        &world,
        &[
            "test-times".to_owned(),
            "--crate".to_owned(),
            "rust/b".to_owned(),
        ],
    );
    assert_eq!(named.code, 1);
}

// Catches a time told with the machine's load still in it, and a run that gave no time taken for the least.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn the_time_told_is_the_least_calm_one_with_its_load() {
    let (_root, world) = timed_world();
    let loops = std::sync::atomic::AtomicUsize::new(0);
    // the third loop is the busiest, and stands on both sides of a run
    let beat = move |_: usize| {
        let i = loops.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(met(if i == 2 { 2.5 } else { 1.0 }))
    };
    let world = world.map(|w| World {
        beat: Box::new(beat),
        ..w
    });
    let done = test_times(&world, &["rust/a".to_owned()], 0.125, 3);
    let out = &done.stdout;
    // `m::slow` is over in its first run (0.250 s, load 1.0) and under in its second, at load 2.5
    assert!(
        out.contains("       0.100 s  m::slow (load 2.5, waiting 2.5)\n"),
        "{out}"
    );
}

mod list;

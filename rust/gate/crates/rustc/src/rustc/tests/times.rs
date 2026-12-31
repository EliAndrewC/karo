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

// The stand-in binary: three tests and a benchmark listed; a run notes its test and its TMPDIR, and `m::broken` fails.
fn binary(c: &fakes::Call) -> Ran {
    if c.words[0] == "--list" {
        return fakes::says(
            0,
            "m::fast: test\nm::whole_run: test\nm::broken: test\nbench_it: benchmark\n",
        );
    }
    let (test, tmp, krate) = (&c.words[3], c.var("TMPDIR"), c.var("CARGO_PKG_NAME"));
    fakes::noted(c.beside, "runs", &format!("run {test} {tmp} {krate}"));
    // the first run of all gives no time
    let took = if test == "m::fast" { "0.250" } else { "0.150" };
    let line = format!("test {test} ... ok <{took}s>\n");
    let first = runs_of(c.beside).len() == 1;
    let said = if first { "" } else { &line };
    fakes::says(i32::from(test == "m::broken"), said)
}

fn timed_world() -> (TempDir, Held<World>) {
    let (root, a, _) = two_crates();
    std::fs::write(&a, "[package]\nname = \"pkg-a\"\n").unwrap();
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        format!("//! x\n#[test]\nfn fast() {{}}\n// {END_TO_END} the real command.\n#[test]\nfn whole_run() {{}}\n"),
    )
    .unwrap();
    let world = fakes::world_of(&root, one_binary);
    fakes::give(&world.target.join("a-lib"), binary);
    (root, world)
}

fn runs(world: &World) -> Vec<String> {
    runs_of(&world.target)
}

fn runs_of(beside: &Path) -> Vec<String> {
    std::fs::read_to_string(beside.join("runs"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_test_runs_alone_each_time_in_a_fresh_tmpdir_and_the_best_is_kept() {
    let (_root, world) = timed_world();
    let done = test_times(&world, &["rust/a".to_owned()], 1000.0, 2);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let ran = runs(&world);
    // three tests, two runs each, the benchmark never run; each run with cargo's variables
    assert_eq!(ran.len(), 6, "{ran:?}");
    assert!(ran.iter().all(|r| r.ends_with(" pkg-a")));
    let tmps: BTreeSet<&str> = ran.iter().map(|r| r.split(' ').nth(2).unwrap()).collect();
    assert_eq!(tmps.len(), 6, "a fresh TMPDIR each run: {ran:?}");
    assert!(
        tmps.iter().all(|t| !Path::new(t).exists()),
        "each removed after its run"
    );
    assert!(done
        .stdout
        .contains("rust/a: 3 test(s), each alone (--exact), best of 2"));
    assert!(done
        .stdout
        .contains("rust/a: 0 over the bar, 0 of them declared end-to-end; 3 under"));
    // a failing test is named, its verdict left to `make rust-test`: time is never a gate, so the exit stands at 0
    assert!(done.stdout.contains("FAILED m::broken"));
}

#[test]
fn a_test_over_the_bar_is_listed_and_a_declared_end_to_end_one_marked() {
    let (_root, world) = timed_world();
    let done = test_times(&world, &["rust/a".to_owned()], 0.0, 1);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let marked: Vec<&str> = done
        .stdout
        .lines()
        .filter(|l| l.contains("declared end-to-end,"))
        .collect();
    assert_eq!(marked.len(), 1, "{}", done.stdout);
    assert!(marked[0].contains("m::whole_run"));
    assert!(done
        .stdout
        .contains("3 over the bar, 1 of them declared end-to-end; 0 under"));
    assert_eq!(done.stdout.matches("  OVER ").count(), 3);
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

// Catches a time told with the machine's load still in it, a run other than the least calm one told, and a run that gave no time taken for the least.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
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
    let (under, over) = (
        "       0.100 s  m::fast (load 2.5)\n",
        "  OVER 0.150 s  m::whole_run (load 1.0)  (declared",
    );
    assert!(out.contains(under) && out.contains(over), "{out}");
}

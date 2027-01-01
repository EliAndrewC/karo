use std::cell::RefCell;
use std::time::Duration;

use super::side::built;
use super::*;
use crate::rustc::lone::Beat;
use crate::rustc::new_slow::{named, Slow, KEPT};
use crate::rustc::side::{run_told, Job};
use crate::rustc::spent::noted;

fn lines(tests: &[(&str, &str)]) -> Vec<String> {
    let line = |(name, s): &(&str, &str)| format!("test {name} ... ok <{s}s>");
    tests.iter().map(line).collect()
}

// `files` written under `root`, one whose text is empty taken out.
fn put(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        if text.is_empty() {
            std::fs::remove_file(&path).unwrap();
        }
    }
}

// What a builder is told of a run, the tests timed alone in turn, and what the crate's line and its end take.
type Told = (String, Vec<String>, Slow);

// A change of `rust/a` that takes the tree from the files `was` to `now`, and what its run under the goal `make` is told, on a machine as busy as
// `beat` says: the first times are `ran`, and a test's times alone those that `alone` holds of it, in turn.
fn told(
    (was, now): (&[(&str, &str)], &[(&str, &str)]),
    (make, beat): (&str, Beat),
    ran: &[(&str, &str)],
    alone: &[(&str, &str)],
) -> Told {
    let (root, mut world) = built("one");
    put(&root, was);
    fakes::commit(&root, "as it stands");
    put(&root, now);
    make.clone_into(&mut world.make);
    world.beat = beat;
    let asked = RefCell::new(Vec::new());
    let program = |words: &[String], most: Option<Duration>| {
        assert_eq!(words[4..], ["--exact", "--test-threads=1"]);
        assert!(most >= Some(Duration::from_secs(5)));
        let before = asked.borrow().iter().filter(|n| **n == words[3]).count();
        asked.borrow_mut().push(words[3].clone());
        let plain = |n: &str| n.trim_end_matches(" - should panic") == words[3];
        let mut of = alone.iter().filter(|(n, _)| plain(n));
        let one = of.nth(before).expect("a run that was not to be made");
        // `<clock>+<processor>`: a run that used that many seconds of a processor
        let (clock, used) = one.1.split_once('+').unwrap_or((one.1, "0"));
        noted(used.parse().unwrap());
        Ran {
            code: 0,
            stdout: lines(&[(one.0, clock)]).join("\n"),
            stderr: String::new(),
        }
    };
    let manifest = world.root.join("rust/a/Cargo.toml");
    let mut slow = Slow::default();
    let said = named(&world, &manifest, &lines(ran), &program, &mut slow);
    (said, asked.into_inner(), slow)
}

// A machine on which every loop takes `ratio` times its least.
fn busy(ratio: Option<f64>) -> Beat {
    Box::new(move |_| ratio.map(met))
}

const LIB: &str = "rust/a/src/lib.rs";

// Catches a slow new test not named, an `e2e` module's among them, one named that is old, fast alone or listed, a time that is not the least,
// one taken again for nothing, and two tests timed in one run.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_new_test_slow_alone_too_is_named_by_its_bar_and_no_other_is() {
    let now =
        "fn fast() {}\nfn mid() {}\nfn listed() {}\nfn high() {}\nmod e2e {\n    fn real() {}\n}\n";
    let ran = [
        ("old", "5.000"),
        ("e2e::real", "8.000"),
        ("high - should panic", "0.700"),
        ("mid", "0.200"),
        ("listed", "4.000"),
        ("fast", "0.060"),
        ("under", "0.009"),
    ];
    let alone = [
        ("e2e::real", "1.000"),
        ("e2e::real", "0.500"),
        ("e2e::real", "0.900"),
        ("high - should panic", "0.200"),
        ("high - should panic", "0.100"),
        ("high - should panic", "0.150"),
        ("mid", "0.120"),
        ("mid", "0.099"),
        ("mid", "0.130"),
        ("fast", "0.009"),
    ];
    let row = format!("{KEPT}/T1.tsv");
    let now = [(LIB, now), (&*row, "# head\nlisted\t30\twhy\n")];
    let goal = ("builder-checks", busy(Some(1.0)));
    let (said, asked, slow) = told((&[], &now), goal, &ran, &alone);
    let head = "rust-checks: SLOW NEW TESTS of rust/a, ";
    let said: Vec<&str> = said
        .lines()
        .map(|l| l.strip_prefix(head).unwrap())
        .collect();
    let named = [
        "REFUSED: e2e::real 0.500 s (load 1.0) - rewrite",
        "100 ms or more: high 0.100 s (load 1.0) - rewrite",
        "10 ms or more: mid 0.099 s (load 1.0) - rewrite",
    ];
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(
        said.iter().zip(named).all(|(s, n)| s.starts_with(n)),
        "{said:?}"
    );
    assert!(said.iter().all(|s| s.ends_with("/<task>.tsv")));
    assert_eq!(asked.len(), 10);
    assert_eq!(slow.high, ["e2e::real", "high"]);
    assert!(slow.refused && slow.spared.is_empty());
}

// What is told of one new test under a goal and a load, by its first time and its three alone.
fn one(make: &str, ratio: Option<f64>, first: &str, alone: [&str; 3]) -> Told {
    let now = [(LIB, "fn sure() {}\n")];
    let alone = alone.map(|t| ("sure", t));
    told((&[], &now), (make, busy(ratio)), &[("sure", first)], &alone)
}

// Catches a time under the limit refused, one at it let by, a goal of a builder's that refuses nothing, and a test refused on its first time.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn both_goals_of_a_builder_refuse_and_only_from_the_limit() {
    let refused = |make: &str, took: &str| one(make, Some(1.0), "9.000", [took; 3]).2.refused;
    assert!(refused("rust-test", "0.500"));
    assert!(!refused("builder-checks", "0.499"));
}

// Catches a fast test refused for the machine's load, a far slower one let by for it, and one let by that nothing says or counts.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_loaded_machine_raises_the_bars_and_a_doubtful_test_is_said_and_written() {
    let read = |ratio, took: &str| {
        let (said, asked, slow) = one("rust-test", ratio, "9.000", [took; 3]);
        (said, asked.len(), slow)
    };
    // a time of 0.6 s where the loop took three times its least is one of 0.2
    let (said, _, slow) = read(Some(3.0), "0.600");
    assert!(said.contains(", 100 ms or more: sure 0.200 s (load 3.0) - "));
    assert!(!slow.refused && slow.spared.len() == 1);
    // past that ratio a test is over at twice its bar
    let busy = "SLOW TESTS of rust/a, on a machine too busy to be sure: sure ";
    let (said, _, slow) = read(Some(4.0), "2.400");
    assert!(said.contains(&format!("{busy}0.600 s (load 4.0) - ")));
    let row =
        serde_json::json!([{"test": "sure", "s": 0.6, "read": 2.4, "load": 4.0, "new": true}]);
    assert_eq!((slow.refused, serde_json::json!(slow.spared)), (false, row));
    // a run that is not surely past the lowest bar is the last
    let (said, runs, _) = read(Some(4.0), "0.060");
    assert!(said.contains(busy) && runs == 1);
}

// Catches a slow test let by because its calm time reads too little, though its processor time shows it slow, and one that only the load taken out brought
// under the refusal and that nothing writes.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_test_is_refused_by_its_processor_time_and_one_brought_under_is_written() {
    let now = [(LIB, "fn works() {}\nfn under() {}\nfn less() {}\n")];
    let times = [
        ("works", "2.000+0.520"),
        ("under", "2.000+0.510"),
        ("less", "0.499+0.500"),
    ];
    let ran = times.map(|(name, _)| (name, "9.000"));
    let alone: Vec<_> = times.iter().flat_map(|t| [*t; 3]).collect();
    let goal = ("builder-checks", busy(Some(10.0)));
    let (said, _, slow) = told((&[], &now), goal, &ran, &alone);
    assert!(
        said.contains(", REFUSED: works 0.500 s (load 10.0) - "),
        "{said}"
    );
    let named = ", 100 ms or more: under 0.490 s (load 10.0), less 0.480 s (load 10.0) - ";
    assert!(slow.refused && said.contains(named), "{said}");
    // under the refusal by the clock too, a test is only named
    let written: Vec<_> = slow.spared.iter().map(|t| &t["test"]).collect();
    assert_eq!(written, ["under"]);
}

// Catches a run ended for its length made again, or let by because the machine grew busy while it ran.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_test_ended_for_its_length_is_refused_and_not_run_again() {
    let (root, mut world) = built("one");
    fakes::commit(&root, "as it stands");
    put(&root, &[(LIB, "fn endless() {}\n")]);
    "rust-test".clone_into(&mut world.make);
    let loops = std::sync::atomic::AtomicUsize::new(0);
    world.beat = Box::new(move |_| {
        let before = loops.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 0;
        Some(met(if before { 1.0 } else { 50.0 }))
    });
    let runs = std::cell::Cell::new(0);
    let program = |_: &[String], _: Option<Duration>| {
        runs.set(runs.get() + 1);
        fakes::errs(1, crate::rustc::alive::ENDED)
    };
    let manifest = world.root.join("rust/a/Cargo.toml");
    let (ran, mut slow) = (lines(&[("endless", "80.000")]), Slow::default());
    let said = named(&world, &manifest, &ran, &program, &mut slow);
    assert!(
        said.contains("REFUSED: endless 0.100 s (load 50.0)"),
        "{said}"
    );
    assert!(slow.refused && runs.get() == 1);
}

// Catches a moved test taken for a new one, out of another crate too, a changed one refused, a new one missed that is a copy or bears the name of a test
// that stands, and one told by the wrong file of two that hold its name.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_test_is_the_change_s_by_its_own_lines_and_only_a_new_one_is_refused() {
    let m = "rust/a/src/m.rs";
    let was = [
        (LIB, "mod m;\nmod far;\n"),
        (m, "fn stays() {\n    let a = 1;\n\n}\nfn edited() { let a = 1; }\nfn moved() {\n    let b = 2;\n}\n"),
        ("rust/a/src/far.rs", "fn twin() { let t = 1; }\n"),
        ("rust/b/src/lib.rs", "fn given() { let c = 3; }\n"),
    ];
    let now = [
        (LIB, "mod m;\nmod n;\nmod far;\n"),
        (m, "fn above() {}\nfn stays() {\n    let a = 1;\n\n}\nfn edited() { let a = 2; }\n"),
        (
            "rust/a/src/n.rs",
            "mod tests {\n    fn moved() {\n        let b = 2;\n    }\n    fn given() { let c = 3; }\n    fn stays() {\n        let a = 1;\n    }\n    fn twin() { let t = 2; }\n}\nmacro_rules! made { () => {} }\n",
        ),
        ("rust/b/src/lib.rs", ""),
        ("rust/a/tests/it.rs", "fn outer() {}\n"),
    ];
    let names = [
        "m::stays",
        "m::edited",
        "n::tests::moved",
        "n::tests::given",
        "n::tests::stays",
        "n::tests::twin",
        "far::twin",
        "made",
        "outer",
    ];
    let ran = names.map(|n| (n, "0.700"));
    let alone: Vec<_> = ran.iter().flat_map(|r| [*r; 3]).collect();
    let goal = ("rust-test", busy(Some(1.0)));
    let (said, _, slow) = told((&was, &now), goal, &ran, &alone);
    assert_eq!(
        slow.high,
        ["n::tests::stays", "n::tests::twin", "outer"],
        "{said}"
    );
    assert!(slow.refused);
    let (new, changed) = said.split_once('\n').unwrap();
    assert!(new.contains("NEW TESTS of rust/a, REFUSED: n::tests::stays"));
    let named = "SLOW CHANGED TESTS of rust/a, 100 ms or more: m::edited 0.700 s (load 1.0) - ";
    assert!(changed.contains(named) && changed.lines().count() == 1);
}

// Catches promotion, which can mend nothing, told of a test or made to run one again.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_run_that_is_no_builder_s_is_told_nothing_and_neither_is_one_with_no_slow_test() {
    for (make, first) in [("check-tier", "0.700"), ("rust-test", "0.009")] {
        let (said, asked, slow) = one(make, Some(1.0), first, ["0.700"; 3]);
        assert!(said.is_empty() && asked.is_empty() && !slow.refused);
    }
}

// Catches a line not among those that a green run shows (`alive::slow_lines`), a refusal that leaves the run green or its later programs not
// run, the starts of git counted twice for a test timed again, and a `test` line that does not hold the test.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_builder_s_run_says_the_line_and_ends_red_only_where_it_refuses() {
    for (took, code, bar) in [("0.300", 0, "100 ms or more"), ("0.600", 1, "REFUSED")] {
        let (root, world) = slow_one(took);
        let manifest = world.root.join("rust/a/Cargo.toml");
        let exes = ["a-lib", "a-it"].map(|e| world.target.join(e).display().to_string());
        let (done, starts) = run_told(&world, &Job::whole(&manifest, exes.to_vec()));
        assert_eq!((done.code, starts.as_str()), (code, "high\n"));
        assert!(done.stdout.contains("7 passed"));
        let line =
            format!("rust-checks: SLOW NEW TESTS of rust/a, {bar}: high {took} s (load 1.0) - ");
        assert!(done.stderr.starts_with(&line), "{}", done.stderr);
        let rows = super::phases::phases(&root);
        let test = rows.iter().find(|l| l["step"] == "test").unwrap();
        assert_eq!(test["slow_new"], serde_json::json!(["high"]));
    }
}

// Catches a green run inside its bound whose line names no slowest test, a later program's tests left out, and the quickest kept for the slowest.
// Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
#[test]
fn a_test_line_names_the_slowest_tests_of_all_the_programs() {
    let (root, world) = slow_one("0.300");
    let said = "test b ... ok <0.400s>\ntest c ... ok <0.001s>\ntest d ... ok <0.002s>\ntest result: ok. 3 passed\n";
    fakes::binary(&world.target.join("a-it"), "three more tests", |_| {
        fakes::says(0, said)
    });
    let exes = ["a-lib", "a-it"].map(|e| world.target.join(e).display().to_string());
    let manifest = world.root.join("rust/a/Cargo.toml");
    run_told(&world, &Job::whole(&manifest, exes.to_vec()));
    let rows = super::phases::phases(&root);
    let test = rows.iter().find(|l| l["step"] == "test").unwrap();
    let want = [("b", 0.4), ("high", 0.3), ("d", 0.002)]
        .map(|(name, secs)| serde_json::json!({"name": name, "secs": secs}));
    assert_eq!(test["slowest"], serde_json::json!(want));
}

// A world whose `rust/a` has one new test that takes `took`, alone too, in the first of its two programs, under the goal `rust-test`.
fn slow_one(took: &str) -> (TempDir, Held<World>) {
    let (root, mut world) = built("one");
    crate::rustc::git_starts::tests::five(&world.root);
    fakes::commit(&root, "as it stands");
    std::fs::write(root.join("rust/a/src/lib.rs"), "fn high() {}\n").unwrap();
    // the program runs on a worker, which then asks git of the change: this thread's repository is its too
    let repository = karo_os::testkit::git::sharing();
    let said = format!("test high ... ok <{took}s>\ntest result: ok. 1 passed\n");
    fakes::binary(&world.target.join("a-lib"), "one slow test", move |c| {
        repository();
        let at = c.var(crate::rustc::git_starts::TO).to_owned();
        let before = std::fs::read_to_string(&at).unwrap_or_default();
        std::fs::write(at, before + "high\n").unwrap();
        fakes::says(0, &said)
    });
    fakes::binary(&world.target.join("a-it"), "the later program", |_| {
        fakes::says(0, "test result: ok. 7 passed\n")
    });
    world.make = "rust-test".to_owned();
    (root, world)
}

// Catches a slow new test let by through a green that `make rust-test` kept, which `make builder-checks` would take with no test run.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn no_green_is_kept_of_a_crate_with_a_test_refused() {
    let (_root, mut world) = slow_one("0.600");
    let first = answer(&world, "test", &[], false);
    assert_eq!(first.code, 1, "{}", first.stdout);
    world.make = "builder-checks".to_owned();
    let then = answer(&world, "test", &[], false);
    assert!(then.code == 1 && then.stderr.contains("REFUSED: high"));
}

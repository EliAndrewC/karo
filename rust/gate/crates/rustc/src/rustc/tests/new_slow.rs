use std::cell::RefCell;
use std::time::Duration;

use super::side::built;
use super::*;
use crate::rustc::lone::Beat;
use crate::rustc::new_slow::excuse::{self, Excuse};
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
    goal: (&str, Beat),
    ran: &[(&str, &str)],
    alone: &[(&str, &str)],
) -> Told {
    let (_root, mut world) = changed(was, now);
    told_in(&mut world, goal, ran, alone)
}

// A world whose tree the change takes from the files `was` to `now`.
fn changed(was: &[(&str, &str)], now: &[(&str, &str)]) -> (TempDir, Held<World>) {
    let (root, world) = built("one");
    put(&root, was);
    fakes::commit(&root, "as it stands");
    put(&root, now);
    (root, world)
}

// `told` in a world that stands, which several questions share: making one is most of what each would take.
fn told_in(
    world: &mut World,
    (make, beat): (&str, Beat),
    ran: &[(&str, &str)],
    alone: &[(&str, &str)],
) -> Told {
    make.clone_into(&mut world.make);
    world.beat = beat;
    let asked = RefCell::new(Vec::new());
    let program = |words: &[String], most: Option<Duration>| {
        assert_eq!(words[4..], ["--exact", "--test-threads=1"]);
        assert!(most >= Some(Duration::from_secs(1)));
        let before = asked.borrow().iter().filter(|n| **n == words[3]).count();
        asked.borrow_mut().push(words[3].clone());
        let plain = |n: &str| n.trim_end_matches(" - should panic") == words[3];
        let mut of = alone.iter().filter(|(n, _)| plain(n));
        let one = of.nth(before).expect("a run that was not to be made");
        // `<clock>+<processor>`: a run that used that many seconds of a processor
        let (clock, used) = one.1.split_once('+').unwrap_or((one.1, "0"));
        noted(used.parse().unwrap(), 0);
        Ran {
            code: 0,
            stdout: lines(&[(one.0, clock)]).join("\n"),
            stderr: String::new(),
        }
    };
    let manifest = world.root.join("rust/a/Cargo.toml");
    let mut slow = Slow::default();
    let said = named(world, &manifest, &lines(ran), &program, &mut slow);
    (said, asked.into_inner(), slow)
}

// A machine on which every loop takes `ratio` times its least.
fn busy(ratio: Option<f64>) -> Beat {
    Box::new(move |_| ratio.map(met))
}

const LIB: &str = "rust/a/src/lib.rs";

// Catches a slow new test let by, an `e2e` module's or one that only a row in the old lists excuses among them, one refused that is old or fast alone, a time that is not the least,
// one taken again for nothing, and two tests timed in one run.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_new_test_slow_alone_too_is_refused_by_its_bar_and_no_other_is() {
    let now =
        "fn fast() {}\nfn mid() {}\nfn listed() {}\nfn high() {}\nmod e2e {\n    fn real() {}\n}\n";
    let ran = [
        ("old", "5.000"),
        ("e2e::real", "8.000"),
        ("high - should panic", "0.700"),
        ("mid", "0.200"),
        ("listed", "0.040"),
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
        ("listed", "0.030"),
        ("listed", "0.030"),
        ("listed", "0.010"),
        ("fast", "0.009"),
    ];
    let row = format!("{KEPT}/T1.tsv");
    let now = [(LIB, now), (&*row, "# head\nlisted\t30\twhy\n")];
    let goal = ("builder-checks", busy(Some(1.0)));
    let (said, asked, slow) = told((&[], &now), goal, &ran, &alone);
    let head = "rust-checks: SLOW NEW TESTS of rust/a, ";
    let named: Vec<&str> = said.lines().filter_map(|l| l.strip_prefix(head)).collect();
    let want = [
        "REFUSED at 100 ms or more: e2e::real 0.500 s (load 1.0, waiting 1.0), high 0.100 s (load 1.0, waiting 1.0) - rewrite",
        "REFUSED at 10 ms or more: mid 0.099 s (load 1.0, waiting 1.0), listed 0.010 s (load 1.0, waiting 1.0) - rewrite",
    ];
    assert_eq!(named.len(), 2, "{said}");
    assert!(
        named.iter().zip(want).all(|(s, n)| s.starts_with(n)),
        "{said}"
    );
    // the forms of both, once
    assert_eq!(
        said.matches("    // SLOW: <why it is slow>\n").count(),
        1,
        "{said}"
    );
    assert!(
        said.ends_with(
            "    // 7. <a time in ms or s>, <a few words>      <- What must it do at the least to show what it proves, and what does that come to? Counted, not taken from its time.\n"
        ),
        "{said}"
    );
    assert!(
        said.contains("    // SLOW, SIGNED:\n    // 1. no, <a few words>      <- Does it sleep"),
        "{said}"
    );
    assert_eq!(asked.len(), 13);
    assert_eq!(slow.high, ["e2e::real", "high"]);
    assert!(slow.refused && slow.spared.is_empty());
}

// A world with one new test, `sure`.
fn with_one() -> (TempDir, Held<World>) {
    changed(&[], &[(LIB, "fn sure() {}\n")])
}

// What is told of that test under a goal and a load, by its first time and its three alone.
fn one(
    world: &mut World,
    (make, ratio): (&str, Option<f64>),
    first: &str,
    alone: [&str; 3],
) -> Told {
    let alone = alone.map(|t| ("sure", t));
    told_in(world, (make, busy(ratio)), &[("sure", first)], &alone)
}

// Catches a time under the lower bar refused, one at it let by, a goal of a builder's that refuses nothing, a test refused on its first time, and the checklist shown for one that a tag passes.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn both_goals_of_a_builder_refuse_and_only_from_the_lower_bar() {
    let (_root, mut world) = with_one();
    let mut told = |make: &str, took: &str| {
        let (said, _, slow) = one(&mut world, (make, Some(1.0)), "9.000", [took; 3]);
        (
            slow.refused,
            said.contains("// SLOW: "),
            said.contains("SIGNED"),
        )
    };
    assert_eq!(told("rust-test", "0.010"), (true, true, false));
    assert_eq!(told("builder-checks", "0.100"), (true, true, true));
    assert_eq!(told("builder-checks", "0.009"), (false, false, false));
}

// Catches a fast test refused for the machine's load, a far slower one let by for it, and one let by that nothing says or counts.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_loaded_machine_raises_the_bars_and_a_doubtful_test_is_said_and_written() {
    let (_root, mut world) = with_one();
    let mut read = |ratio, took: &str| {
        let (said, asked, slow) = one(&mut world, ("rust-test", ratio), "9.000", [took; 3]);
        (said, asked.len(), slow)
    };
    // a time of 0.29 s where the loop took three times its least is one of 0.097, and refused at the lower bar alone
    let (said, _, slow) = read(Some(3.0), "0.290");
    assert!(
        said.contains(", REFUSED at 10 ms or more: sure 0.097 s (load 3.0, waiting 3.0) - "),
        "{said}"
    );
    assert!(slow.refused && slow.spared.is_empty() && slow.high.is_empty());
    // where that much of it is waiting a test is over at twice its bar: one past the upper bar in doubt is past the lower for sure
    let (said, _, _) = read(Some(4.0), "0.600");
    assert!(
        said.contains(", REFUSED at 10 ms or more: sure 0.150 s (load 4.0, waiting 4.0) - "),
        "{said}"
    );
    let (said, runs, slow) = read(Some(4.0), "0.060");
    let busy = "SLOW TESTS of rust/a, on a machine too busy to be sure: sure 0.015 s (load 4.0, waiting 4.0) - ";
    assert!(
        said.contains(busy) && said.ends_with("(// SLOW: <why>)\n"),
        "{said}"
    );
    let row = serde_json::json!([{"test": "sure", "s": 0.015, "read": 0.06, "load": 4.0, "wait": 4.0, "new": true}]);
    assert_eq!((slow.refused, serde_json::json!(slow.spared)), (false, row));
    // a run that is not surely past the lowest bar is the last
    assert_eq!(runs, 1);
    // with no ratio, ten times
    assert!(read(None, "0.100").2.refused && !read(None, "0.099").2.refused);
}

// Catches a slow test let by because its calm time reads too little, though its processor time shows it slow, and one that only the load taken out brought
// under the refusal and that nothing writes.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_test_is_refused_by_its_processor_time_and_one_brought_under_is_written() {
    let now = [(LIB, "fn works() {}\nfn under() {}\nfn less() {}\n")];
    let times = [
        ("works", "0.900+0.130"),
        ("under", "0.500+0.022"),
        ("less", "0.090+0.022"),
    ];
    let ran = times.map(|(name, _)| (name, "9.000"));
    let alone: Vec<_> = times.iter().flat_map(|t| [*t; 3]).collect();
    let goal = ("builder-checks", busy(Some(60.0)));
    let (said, _, slow) = told((&[], &now), goal, &ran, &alone);
    assert!(
        said.contains(", REFUSED at 100 ms or more: works 0.110 s (load 60.0, waiting 60.0) - "),
        "{said}"
    );
    // one let by is written where the clock read half a second, though nothing names it
    assert!(slow.refused && !said.contains("less"), "{said}");
    let written: Vec<_> = slow.spared.iter().map(|t| &t["test"]).collect();
    assert_eq!(written, ["under"]);
}

// Catches a run ended for its length made again, or let by because the machine grew busy while it ran.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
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
        said.contains("REFUSED at 100 ms or more: endless 0.020 s (load 50.0, waiting 50.0)"),
        "{said}"
    );
    assert!(slow.refused && runs.get() == 1);
}

// Catches a moved test taken for a new one, out of another crate too, a changed one refused, a new one missed that is a copy or bears the name of a test
// that stands, and one told by the wrong file of two that hold its name.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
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
    assert!(new.contains("NEW TESTS of rust/a, REFUSED at 100 ms or more: n::tests::stays"));
    let named = "SLOW CHANGED TESTS of rust/a, 100 ms or more: m::edited 0.700 s (load 1.0, waiting 1.0) - ";
    assert!(changed.contains(named) && changed.matches("rust-checks: SLOW").count() == 1);
}

// Catches promotion, which can mend nothing, told of a test or made to run one again.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_run_that_is_no_builder_s_is_told_nothing_and_neither_is_one_with_no_slow_test() {
    let (_root, mut world) = with_one();
    for (make, first) in [("check-tier", "0.700"), ("rust-test", "0.009")] {
        let (said, asked, slow) = one(&mut world, (make, Some(1.0)), first, ["0.700"; 3]);
        assert!(said.is_empty() && asked.is_empty() && !slow.refused);
    }
}

// Catches a line not among those that a green run shows (`alive::slow_lines`), a refusal that leaves the run green or its later programs not
// run, the starts of git counted twice for a test timed again, and a `test` line that does not hold the test.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_builder_s_run_says_the_line_and_ends_red_only_where_it_refuses() {
    for (took, code, bar) in [("0.009", 0, ""), ("0.300", 1, "REFUSED at 100 ms or more")] {
        let (root, world) = slow_one(took);
        let manifest = world.root.join("rust/a/Cargo.toml");
        let exes = ["a-lib", "a-it"].map(|e| world.target.join(e).display().to_string());
        let (done, starts) = run_told(&world, &Job::whole(&manifest, exes.to_vec()));
        assert_eq!((done.code, starts.as_str()), (code, "high\n"));
        assert!(done.stdout.contains("7 passed"));
        let line =
            format!("rust-checks: SLOW NEW TESTS of rust/a, {bar}: high {took} s (load 1.0, waiting 1.0) - ");
        assert_eq!(done.stderr.starts_with(&line), code == 1, "{}", done.stderr);
        let rows = super::phases::phases(&root);
        let test = rows.iter().find(|l| l["step"] == "test").unwrap();
        let named = (code == 1).then(|| serde_json::json!(["high"]));
        assert_eq!(test.get("slow_new"), named.as_ref());
        // what the timing took has its line, where there was one
        let alone = rows.iter().filter(|l| l["step"] == "slow-alone").count();
        assert_eq!(alone, usize::from(code == 1));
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
    world.unsaid = Duration::ZERO;
    (root, world)
}

// Catches a slow new test let by through a green that `make rust-test` kept, which `make builder-checks` would take with no test run.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn no_green_is_kept_of_a_crate_with_a_test_refused() {
    let (_root, mut world) = slow_one("0.600");
    let first = answer(&world, "test", &[], false);
    assert_eq!(first.code, 1, "{}", first.stdout);
    world.make = "builder-checks".to_owned();
    let then = answer(&world, "test", &[], false);
    assert!(then.code == 1 && then.stderr.contains("REFUSED at 100 ms or more: high"));
}

const ANSWERS: [&str; 7] = [
    "no, it waits for nothing",
    "no, it starts none",
    "no, it has no timeout",
    "No, twelve rows are the least that show it",
    "the sum itself is the question",
    "every smaller table passes the fault",
    "50 ms, 2,500 rows summed at 20 us each",
];

// The checklist, with line `n` answered `as_said`.
fn signed(n: usize, as_said: &str) -> String {
    let each = ANSWERS.iter().enumerate();
    let each =
        each.map(|(i, a)| format!("// {}. {}\n", i + 1, if i + 1 == n { as_said } else { a }));
    format!("// SLOW, SIGNED:\n{}", each.collect::<String>())
}

// What is told of one new test with `above` over it, whose every time is `took`: whether it is refused, how often it was run, and the words.
fn excused(above: &str, took: &str) -> (bool, usize, String) {
    let text = format!("fn before() {{}}\n{above}#[test]\nfn sure() {{}}\n");
    let goal = ("builder-checks", busy(Some(1.0)));
    let (said, asked, slow) = told(
        (&[], &[(LIB, &text)]),
        goal,
        &[("sure", took)],
        &[("sure", took); 3],
    );
    (slow.refused, asked.len(), said)
}

// Catches a tag that passes a test at the upper bar, or none under it, one with no reason taken for one, one of another test's read, and a test timed that its
// tag passes already.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_reason_above_a_test_passes_it_only_under_the_upper_bar() {
    let tag = "// SLOW: it reads the whole table\n// Catches a row lost.\n";
    assert_eq!(excused(tag, "0.099"), (false, 0, String::new()));
    let (refused, runs, said) = excused(tag, "0.100");
    assert!(refused && runs == 3);
    assert!(
        said.contains(
            "sure 0.100 s (load 1.0, waiting 1.0) [its reason passes it only under 100 ms] - "
        ),
        "{said}"
    );
    for blank in ["", " <why it is slow>"] {
        let bad = Excuse::Bad("its tag gives no reason".to_owned());
        assert_eq!(excuse::read(&[format!("// SLOW:{blank}")]), bad);
    }
    // one that stands over the item before is not this test's
    assert!(
        excused(
            "// SLOW: it reads the whole table\nfn other() {}\n",
            "0.030"
        )
        .0
    );
}

// Catches the checklist passing a test with a line left out, blank, unexplained or answered yes, a comment under a blank answer taken for it, one that
// does not say every line at fault, and a test signed for that is refused or timed.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn the_checklist_passes_a_test_at_any_time_once_every_line_is_answered() {
    // fifty ms expected: nothing is timed under three times that
    assert_eq!(excused(&signed(0, ""), "0.149"), (false, 0, String::new()));
    // what stands above it is read from its lines alone
    let read = |above: &str| excuse::read(&above.lines().map(str::to_owned).collect::<Vec<_>>());
    let bad = |n: usize, said: &str, why: &str| {
        let whole = format!("its checklist passes nothing: line {n} {why}");
        assert_eq!(read(&signed(n, said)), Excuse::Bad(whole));
    };
    bad(
        1,
        "yes, it sleeps a second",
        "says yes, which is a cause to mend",
    );
    bad(4, "yes it does", "says yes, which is a cause to mend");
    bad(2, "", "is not answered `no, <a few words>`");
    bad(3, "no", "is not answered `no, <a few words>`");
    // the refusal's own form, pasted
    bad(
        3,
        "no, <a few words>      <- Does it wait",
        "is not answered `no, <a few words>`",
    );
    bad(5, "<a few words>", "is not answered in a few words");
    bad(2, "nothing, really", "is not answered `no, <a few words>`");
    bad(
        6,
        "\n// Catches a row lost in the sum.",
        "is not answered in a few words",
    );
    let (refused, _, told) = excused(
        "// SLOW, SIGNED:\n// 1. no, it waits for nothing\n",
        "0.150",
    );
    assert!(
        refused
            && told.contains("[its checklist passes nothing: line 2")
            && told.contains("line 2 is not")
            && told.contains("; line 6 is not")
            && told.contains("; line 7 is not"),
        "{told}"
    );
}

// Catches an expected time read wrongly, and one taken with no unit, no counts, no figure among them, or for no time at all.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn the_checklist_s_last_line_is_a_time_and_the_counts_that_give_it() {
    let read = |said: &str| {
        let above: Vec<String> = signed(7, said).lines().map(str::to_owned).collect();
        excuse::read(&above)
    };
    let good = [
        ("40 ms, 2,000 rows at 20 us each", 40),
        ("1.5s, 3 builds of half a second", 1500),
    ];
    for (said, ms) in good {
        assert_eq!(read(said), Excuse::Signed(Duration::from_millis(ms)));
    }
    let why = "its checklist passes nothing: line 7 is not answered `<a time in ms or s>, <the counts that give it>`";
    for said in [
        "",
        "40 ms",
        "40 ms, ",
        "40 ms, it is a small table",
        "40, 2000 rows at 20 us each",
        "some ms, 2000 rows at 20 us each",
        "0 ms, 2000 rows at 20 us each",
        "-4 ms, 2000 rows at 20 us each",
        "inf s, 2000 rows at 20 us each",
        "<a time in ms or s>, <a few words>      <- What must it do in 7 steps",
    ] {
        assert_eq!(read(said), Excuse::Bad(why.to_owned()), "{said}");
    }
}

// Catches a signed test let by far over the time it expects, one refused within three times that or under the lower bar, a long one cut off before its own
// bar, one that only the load made long written down as spared, and a changed one refused.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_signed_test_is_held_to_three_times_the_time_it_expects() {
    let of = |time: &str| signed(7, &format!("{time}, 12 rows at the same each"));
    let (refused, runs, said) = excused(&of("50 ms"), "0.151");
    assert!(refused && runs == 3);
    assert!(said.contains("REFUSED at over 3 times the time that its own checklist expects: sure 0.151 s (load 1.0, waiting 1.0) [its checklist expects 0.050 s] - rewrite"), "{said}");
    assert!(
        said.contains("never because the test is slow\n")
            && said.contains("// 7. <a time in ms or s>"),
        "{said}"
    );
    // a tiny estimate is held to the lower bar
    assert_eq!(excused(&of("1 ms"), "0.009"), (false, 0, String::new()));
    assert!(excused(&of("1 ms"), "0.010").0);
    // a long one runs to ten times its own bar
    assert!(!excused(&of("4 s"), "11.900").0 && excused(&of("4 s"), "12.000").0);

    let text = |body: &str| {
        format!(
            "fn before() {{}}\n{}#[test]\nfn sure() {{{body}}}\n",
            of("300 ms")
        )
    };
    let goal = || ("builder-checks", busy(Some(1.0)));
    let (was, now) = (text(""), text(" 1; "));
    // over its bar beside others and under it alone
    let (said, asked, slow) = told(
        (&[], &[(LIB, &now)]),
        goal(),
        &[("sure", "2.000")],
        &[("sure", "0.800")],
    );
    assert!(said.is_empty() && asked.len() == 1);
    assert!(!slow.refused && slow.high.is_empty() && slow.spared.is_empty());
    let (said, _, slow) = told(
        (&[(LIB, &was)], &[(LIB, &now)]),
        goal(),
        &[("sure", "2.000")],
        &[("sure", "0.900"); 3],
    );
    assert!(
        said.contains("SLOW CHANGED TESTS of rust/a, over 3 times the time"),
        "{said}"
    );
    assert!(!slow.refused && slow.high.is_empty());
}

// Catches a changed test refused, and one named though a row of the old lists or a reason above it stands for it.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_changed_test_is_named_unless_something_gives_its_reason() {
    let was = [(LIB, "fn listed() {}\nfn plain() {}\n\nfn tagged() {}\n")];
    let now = "fn listed() { 1; }\nfn plain() { 1; }\n\n// SLOW: it reads the whole table\nfn tagged() { 1; }\n";
    let row = format!("{KEPT}/T1.tsv");
    let now = [(LIB, now), (&*row, "listed\t30\twhy\n")];
    let ran = ["listed", "plain", "tagged"].map(|n| (n, "0.050"));
    let goal = ("rust-test", busy(Some(1.0)));
    let (said, asked, slow) = told((&was, &now), goal, &ran, &[("plain", "0.050"); 3]);
    assert!(
        said.contains(
            "SLOW CHANGED TESTS of rust/a, 10 ms or more: plain 0.050 s (load 1.0, waiting 1.0) - "
        ),
        "{said}"
    );
    assert!(said.lines().count() == 1 && asked.len() == 3 && !slow.refused);
}

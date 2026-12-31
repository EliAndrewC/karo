use std::cell::RefCell;

use super::side::built;
use super::*;
use crate::rustc::new_slow::{added, kept, named, Slow, KEPT};
use crate::rustc::side::{run_told, Job};

// Catches a moved or an edited test taken for a new one, and a new one missed for how its line is written.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_test_is_new_where_the_change_adds_it_and_removes_none_of_its_name() {
    let diff = "+++ b/x.rs\n+#[test]\n+fn fresh() {\n+    pub async fn inner<T>(x: T) {\n-fn moved() {\n+    fn moved() {\n-fn gone() {\n+let f = 1;\n";
    assert_eq!(
        added(diff).into_iter().collect::<Vec<_>>(),
        ["fresh", "inner"]
    );
}

fn lines(tests: &[(&str, &str)]) -> Vec<String> {
    let line = |(name, s): &(&str, &str)| format!("test m::tests::{name} ... ok <{s}s>");
    tests.iter().map(line).collect()
}

// A change of `rust/a` that adds the tests `names`, one file of it untracked, and what its run is told under the goal `make`: the first
// times `ran`, those of each run alone `alone`; the tests that each of these was asked for; and whether it is refused.
fn told(
    make: &str,
    ran: &[(&str, &str)],
    alone: &[&[(&str, &str)]],
) -> (String, Vec<String>, bool) {
    let (root, mut world) = built("one");
    fakes::commit(&root, "as it stands");
    let edited = "#[test]\nfn fast() {}\n#[test]\nfn mid() {}\n#[test]\nfn listed() {}\n";
    std::fs::write(root.join("rust/a/src/lib.rs"), edited).unwrap();
    std::fs::write(
        root.join("rust/a/src/tests.rs"),
        "#[test]\nfn high() {}\nfn sure() {}\nfn real() {}\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join(KEPT)).unwrap();
    std::fs::write(
        root.join(KEPT).join("T1.tsv"),
        "# head\nm::tests::listed\t30\twhy\n",
    )
    .unwrap();
    assert!(kept(&root).contains("m::tests::listed"));
    world.make = make.to_owned();
    let asked = RefCell::new(Vec::new());
    let program = |words: &[String]| {
        let (names, ends) = words[3..].split_at(words.len() - 5);
        assert_eq!(ends, ["--exact", "--test-threads=1"]);
        asked.borrow_mut().push(names.join(" "));
        let alone = alone[asked.borrow().len() - 1];
        Ran {
            code: 0,
            stdout: lines(alone).join("\n"),
            stderr: String::new(),
        }
    };
    let manifest = world.root.join("rust/a/Cargo.toml");
    let mut slow = Slow::default();
    let said = named(&world, &manifest, &lines(ran), &program, &mut slow);
    let high: Vec<&str> = said.lines().filter(|l| !l.contains(", 10 ms")).collect();
    let high = high.concat();
    assert!(slow.high.iter().all(|n| high.contains(n.as_str())));
    assert_eq!(slow.high.len(), high.matches("m::tests::").count());
    (said, asked.into_inner(), slow.refused)
}

// Catches a slow new test not named, one named that is old, fast alone, listed or an `e2e` module's, a time that is not the least, and one taken
// again for nothing.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_new_test_slow_alone_too_is_named_by_its_bar_and_no_other_is() {
    let ran = [
        ("old", "5.000"),
        ("sure", "8.000"),
        ("e2e::real", "3.000"),
        ("high - should panic", "0.700"),
        ("mid", "0.200"),
        ("listed", "4.000"),
        ("fast", "0.060"),
        ("under", "0.009"),
    ];
    let first = [
        ("sure", "1.000"),
        ("high - should panic", "0.200"),
        ("mid", "0.120"),
        ("fast", "0.009"),
    ];
    let second = [("high - should panic", "0.100"), ("mid", "0.099")];
    let third = [("high - should panic", "0.150"), ("mid", "0.130")];
    let (said, asked, refused) = told("builder-checks", &ran, &[&first, &second, &third]);
    let head = "rust-checks: SLOW NEW TESTS of rust/a, ";
    let said: Vec<&str> = said
        .lines()
        .map(|l| l.strip_prefix(head).unwrap())
        .collect();
    let named = [
        "REFUSED: m::tests::sure 1.000 s - rewrite",
        "100 ms or more: m::tests::high 0.100 s - rewrite",
        "10 ms or more: m::tests::mid 0.099 s - rewrite",
    ];
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(
        said.iter().zip(named).all(|(s, n)| s.starts_with(n)),
        "{said:?}"
    );
    assert!(said.iter().all(|s| s.ends_with("/<task>.tsv")));
    let left = "m::tests::high m::tests::mid";
    let all = format!("m::tests::sure {left} m::tests::fast");
    assert_eq!(
        (asked, refused),
        (vec![all, left.into(), left.into()], true)
    );
}

// Catches a time under the limit refused, one at it let by, and a goal of a builder's that refuses nothing.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn both_goals_of_a_builder_refuse_and_only_from_the_limit() {
    let refused = |make: &str, took: &str| {
        let ran = [("sure", took)];
        told(make, &ran, &[&ran[..]; 3]).2
    };
    assert!(refused("rust-test", "0.500"));
    assert!(!refused("builder-checks", "0.499"));
}

// Catches promotion, which can mend nothing, told of a test or made to run one again.
// Asserts TESTS_DECIDE_ON_VALUES.slow_new_test_named.
#[test]
fn a_run_that_is_no_builder_s_is_told_nothing_and_neither_is_one_with_no_slow_new_test() {
    let none = (String::new(), Vec::new(), false);
    assert_eq!(told("check-tier", &[("high", "0.700")], &[]), none);
    assert_eq!(told("rust-test", &[("old", "0.700")], &[]), none);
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
        assert_eq!((done.code, starts.as_str()), (code, "m::high\n"));
        assert!(done.stdout.contains("7 passed"));
        let line = format!("rust-checks: SLOW NEW TESTS of rust/a, {bar}: m::high {took} s - ");
        assert!(done.stderr.starts_with(&line), "{}", done.stderr);
        let rows = super::phases::phases(&root);
        let test = rows.iter().find(|l| l["step"] == "test").unwrap();
        assert_eq!(test["slow_new"], serde_json::json!(["m::high"]));
    }
}

// A world whose `rust/a` has one new test that takes `took`, alone too, in the first of its two programs, under the goal `rust-test`.
fn slow_one(took: &str) -> (TempDir, Held<World>) {
    let (root, mut world) = built("one");
    crate::rustc::git_starts::tests::five(&world.root);
    fakes::commit(&root, "as it stands");
    std::fs::write(root.join("rust/a/src/lib.rs"), "fn high() {}\n").unwrap();
    // the program runs on a worker, which then asks git of the change: this thread's repository is its too
    let repository = karo_os::testkit::git::sharing();
    let said = format!("test m::high ... ok <{took}s>\ntest result: ok. 1 passed\n");
    fakes::binary(&world.target.join("a-lib"), "one slow test", move |c| {
        repository();
        let at = c.var(crate::rustc::git_starts::TO).to_owned();
        let before = std::fs::read_to_string(&at).unwrap_or_default();
        std::fs::write(at, before + "m::high\n").unwrap();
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
    assert!(then.code == 1 && then.stderr.contains("REFUSED: m::high"));
}

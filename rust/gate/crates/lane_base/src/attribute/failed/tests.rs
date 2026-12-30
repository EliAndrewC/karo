use super::failed;

// A red run as `rust-test` prints it: each crate with its failed tests and what each said, the first told how to get a backtrace.
fn run(crates: &[(&str, &[(&str, &str)])]) -> String {
    let mut out =
        String::from("rust-checks: test on rust/z: test result: ok. 3 passed; 0 failed\n");
    for (dir, tests) in crates {
        out += &format!("rust-checks: test FAILED on {dir}\n\nrunning 9 tests\n\nfailures:\n\n");
        for (i, (name, said)) in tests.iter().enumerate() {
            let hint =
                "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";
            let hint = if i == 0 { hint } else { "" };
            out += &format!("---- {name} stdout ----\n{said}\n{hint}\n");
        }
        let names: String = tests.iter().map(|(n, _)| format!("    {n}\n")).collect();
        let n = tests.len();
        out += &format!(
            "\nfailures:\n{names}\ntest result: FAILED. 8 passed; {n} failed; 0 ignored\n\n"
        );
        out += "rust-checks: the red run's output is kept: /x/failed.txt\nother words\n";
    }
    let n = crates.len();
    out + &format!("rust-checks: {n} crate(s) failed test - fix the failing test cargo names\n")
}

const LIST: &str = "thread 'list' panicked at a/x.rs:5:5:\ntoo long: docs/a.md, 15919 bytes";

// Catches a failed test missed in an output of several crates, and one whose message holds a line that reads as a name.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn each_failed_test_is_read_by_its_crate_and_name() {
    let read = failed(&run(&[
        ("rust/a", &[("list", LIST), ("bare", "    no_name")]),
        ("rust/b", &[("list", "b")]),
    ]))
    .unwrap();
    let names: Vec<(&str, &str)> = read
        .iter()
        .map(|f| (f.dir.as_str(), f.name.as_str()))
        .collect();
    assert_eq!(
        names,
        [("rust/a", "list"), ("rust/a", "bare"), ("rust/b", "list")]
    );
}

// Catches an output with a failure that is no failed test's, or that names fewer than it counts, read as if it were all there.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn an_output_not_read_whole_is_none() {
    let whole = run(&[("rust/a", &[("list", LIST)])]);
    // a lint's red is reported alone, and is none of them
    let lint = "rust-checks: lint FAILED on rust/a\nerror: x\nrust-checks: 1 crate(s) failed lint - fix it\n";
    assert!(failed(&whole).is_some());
    assert_eq!(failed(&format!("{whole}{lint}")), failed(&whole));
    for (from, to) in [
        // a crate that does not build, by its own line and by the count
        (
            "rust-checks: test FAILED on rust/a",
            "rust-checks: build FAILED on rust/a",
        ),
        ("failed test - ", "failed build - "),
        // a crate counted and not shown, a count that is none, and a run that ended before its count
        ("1 crate(s) failed", "2 crate(s) failed"),
        ("1 crate(s) failed", "some crate(s) failed"),
        ("rust-checks: 1 crate(s) failed test", "killed"),
        // a test counted and not named, a result with no count, and a program that died before its result
        ("; 1 failed;", "; 2 failed;"),
        ("; 1 failed;", "; no failed;"),
        ("; 1 failed;", ";"),
        ("test result: FAILED. ", "signal: 11 "),
    ] {
        assert!(whole.contains(from), "{from}");
        assert_eq!(failed(&whole.replace(from, to)), None, "{to}");
    }
    assert_eq!(failed("make: *** [Makefile:1: rust-test] Error 1\n"), None);
}

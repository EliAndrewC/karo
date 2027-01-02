// The weeks of made-up logs whose answers are known.

use super::super::read::batches;
use super::*;

const DAY: f64 = 86_400.0;

fn line(at: f64, event: &str, more: &str) -> String {
    let utc = super::super::super::super::super::shared::iso_of(at);
    format!("{{\"utc\":\"{utc}\",\"event\":\"{event}\"{more}}}\n")
}

fn batch(id: &str, from: f64, red: &[&str], landed: bool) -> String {
    let of = format!(",\"batch\":\"{id}\"");
    let red = json!(red);
    let end = if landed { "[\"c\"]" } else { "[]" };
    [
        line(
            from,
            "batch",
            &format!("{of},\"changes\":[\"{id}-c\"],\"snapshot\":\"s\""),
        ),
        line(
            from + 600.0,
            "run",
            &format!("{of},\"n\":1,\"code\":2,\"minutes\":9,\"red\":{red}"),
        ),
        line(
            from + 1800.0,
            "run",
            &format!("{of},\"n\":2,\"code\":0,\"minutes\":9,\"red\":[]"),
        ),
        line(
            from + 1800.0,
            "landed",
            &format!("{of},\"landed\":{end},\"runs\":2"),
        ),
    ]
    .concat()
}

const MANIFESTS: &str = "s:rust/top/Cargo.toml:mid = { path = \"../mid\" }\ns:rust/mid/Cargo.toml:low = { path = \"../low\" }\ns:rust/mid/Cargo.toml:top = { path = \"../top\" }\nno line";

#[expect(
    clippy::unnecessary_wraps,
    reason = "the shape of the reader `table` takes"
)]
fn saw(_: &[String], _: &str) -> Seen {
    Some((vec!["rust/low/src/a.rs".to_owned()], MANIFESTS.to_owned()))
}

fn rows(log: &str, hi: f64) -> Vec<Value> {
    table(log, &batches(log), hi, (&saw, &str::to_owned))
}

// Would catch a week's figures taken from another week, a batch that never reached main counted in the runs to land, and a log's first short week
// followed by weeks that it does not reach.
// Asserts CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
#[test]
fn each_week_has_its_own_batches() {
    let t = 1_800_000_000.0;
    let eject = line(t + 700.0, "eject", ",\"batch\":\"a\"");
    let strange = line(t + 700.0, "eject", ",\"batch\":\"check-1\"");
    let torn = "{\"event\":\"run\"}\n";
    let check = line(t + 8.0 * DAY, "run", ",\"tier\":\"check\"");
    let log = [
        batch("a", t, &[], false),
        eject,
        strange,
        torn.to_owned(),
        batch("b", t + 7200.0, &[], true),
        batch("c", t + 9.0 * DAY, &[], true),
        check,
    ]
    .concat();
    let got = rows(&log, t + 10.0 * DAY);
    let of = |k: &str| got.iter().map(|w| w[k].clone()).collect::<Vec<_>>();
    assert_eq!(of("ended"), [json!(1), json!(2)]);
    assert_eq!(of("reached"), [json!(1), json!(1)]);
    assert_eq!(of("runs"), [json!(2), json!(2)]);
    assert_eq!(of("refused"), [json!(0), json!(1)]);
    assert_eq!(of("checks"), [json!(1), json!(0)]);
    assert!((got[0]["spared"].as_f64().unwrap() - 558.6).abs() < 1.0);
    assert!(rows("", t).is_empty());
    // nothing is reckoned of a run before the day that the figure was measured from
    let old = 1_797_000_000.0;
    let log = batch("a", old, &[], true) + &line(old + DAY, "run", ",\"tier\":\"check\"");
    assert_eq!(rows(&log, old + 2.0 * DAY)[0]["checks"], json!(0));
}

// Would catch a standstill that began the week before told short or not at all, a wait of under two hours told as one, and the hours that validation
// was switched off told as its own fault.
// Asserts CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
#[test]
fn main_stands_still_from_one_landing_to_the_next() {
    let week = (100.0 * 3600.0, 200.0 * 3600.0);
    let moved = [90.0, 110.0, 111.0, 150.0, 200.0].map(|h| h * 3600.0);
    let off = [(95.0 * 3600.0, 105.0 * 3600.0), (190.0 * 3600.0, f64::MAX)];
    let hours = stood(week, &moved, &off).map(|s| s / 3600.0);
    assert_eq!(hours.map(|h| format!("{h:.0}")), ["99", "50", "15"]);
    let log = [
        line(1.0e9, "release", ""),
        line(1.0e9, "hold", ""),
        line(1.0e9 + 5.0, "hold", ""),
        line(1.0e9 + 9.0, "release", ""),
        line(2.0e9, "hold", ""),
    ]
    .concat();
    assert_eq!(marks(&log).off, [(1.0e9, 1.0e9 + 9.0), (2.0e9, f64::MAX)]);
}

// Would catch a red of a crate that a change touched told as met first in one built on it, one red again in the next batch counted twice, one
// reached only through another crate missed, and a mend shared by two crates added twice.
// Asserts CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
#[test]
fn a_fault_is_told_by_where_its_crate_stands() {
    let t = 1_800_000_000.0;
    let red = [
        "rust/top/src/x/tests.rs test",
        "rust/mid cover-run",
        "rust/low/tests/y.rs test",
        "rust/far cover-run",
        "rust/mid lint",
    ];
    let log = batch("a", t, &red, false) + &batch("b", t + 3600.0, &red[..1], true);
    let got = rows(&log, t + DAY);
    let want = json!({"own": 1, "below": 2, "elsewhere": 1, "unread": 0});
    assert_eq!(got[0]["faults"], want);
    // from the red at 10 minutes to the next batch's landing at 90
    assert_eq!(got[0]["mend"], json!(4800.0));
    assert_eq!(got[0]["apart"].as_array().map(Vec::len), Some(3));
    let gone = table(
        &log,
        &batches(&log),
        t + DAY,
        (&|_, _| None, &str::to_owned),
    );
    assert_eq!(gone[0]["faults"]["unread"], 4);
}

// THE FAULT OF 2027-01-01 (this task's own first count): lane-257's red tests were met by the run beside its review and mended before the next, so no
// `run` line named them. Would catch those left out, a crate red in its coverage alone taken for one, and a later red of it told for the first. The lines
// stand after the batch's end: would also catch one that moves that end.
// Asserts CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
#[test]
fn a_red_met_beside_the_review_is_read_from_its_log() {
    let t = 1_800_000_000.0;
    let beside = |at: f64, done: u8| {
        line(
            at,
            "beside",
            &format!(",\"batch\":\"a\",\"done\":{done},\"attempt\":\"/old/attempts/a.{done}.log\""),
        )
    };
    let log = batch("a", t, &["rust/top cover-run"], true)
        + &beside(t + 300.0, 2)
        + &beside(t + 400.0, 0);
    let kept = |name: &str| {
        assert_eq!(name, "a.2.log");
        "rust-checks: cover FAILED on rust/top\nx: cover FAILED on rust/low\nrust-checks: the coverage run's TESTS failed on top - failing: a::b - fix".to_owned()
    };
    let got = table(&log, &batches(&log), t + DAY, (&saw, &kept));
    assert_eq!(got[0]["faults"]["below"], 1);
    assert_eq!(
        (&got[0]["faults"]["own"], &got[0]["mend"]),
        (&json!(0), &json!(1500.0))
    );
}

// Would catch a coverage gap, a file that a test named, or a path outside the project read as a crate's red tests.
// Asserts CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
#[test]
fn only_a_crates_own_tests_are_read_as_red() {
    for none in [
        "rust/a/src/b.rs cover-run",
        "rust/a/src/b.rs named by rust/a/src/c.rs test",
        "rust//rustc/1/src/x.rs test",
        "docs/a.md test",
        "word",
    ] {
        assert_eq!(tested(none), None, "{none}");
    }
    assert_eq!(tested("rust/a test"), Some("rust/a"));
}

// Would catch a batch whose commits git no longer has told as one that touched nothing.
// Asserts CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
// SLOW: it asks git itself, in a repository of one commit
#[test]
fn git_tells_what_a_batch_touched_and_what_is_built_on_what() {
    let tmp = karo_os::tempdir::TempDir::new("validation-weeks");
    let root = tmp.path();
    let run = |words: &[&str]| git(root, words);
    run(&["init", "-q"]);
    std::fs::create_dir_all(root.join("rust/a")).unwrap();
    std::fs::write(root.join("rust/a/Cargo.toml"), "b = { path = \"../b\" }\n").unwrap();
    run(&["add", "."]);
    run(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qm",
        "x",
    ]);
    let tip = run(&["rev-parse", "HEAD"]).trim().to_owned();
    for snapshot in ["", tip.as_str()] {
        let (files, named) = seen(root, std::slice::from_ref(&tip), snapshot).unwrap();
        assert_eq!(files, ["rust/a/Cargo.toml"]);
        assert_eq!(built_on(&named)["rust/a"], ["rust/b"]);
    }
    assert!(seen(root, &["1".repeat(40)], "").is_none());
    assert!(seen(root, &[], "").is_none());
}

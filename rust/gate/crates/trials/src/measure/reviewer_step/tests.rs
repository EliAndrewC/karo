// `make reviewer-step`: the word each number gives, on S3462's own trial too, and that the lines stand before the runs.

use std::path::Path;

use karo_gate_core::ci::fixtures::put;
use serde_json::{json, Map, Value};

use super::cli;
use crate::checks::scratch;
use crate::Reply;

fn ask(root: &Path) -> Reply {
    cli(&["n.json".to_owned()], root, 1_798_800_000.0)
}

fn write(root: &Path, whole: &Value) {
    put(root, "n.json", &whole.to_string());
}

fn read(root: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root.join("n.json")).unwrap()).unwrap()
}

// `n` cases, the first `with` of them marked 1 in both runs of the page with the step, the first `without` on the other.
fn marks(n: usize, with: usize, without: usize) -> Value {
    let two = |one: bool| json!([u8::from(one), u8::from(one)]);
    let case = |i: usize| {
        let of = json!({"with": two(i < with), "without": two(i < without)});
        (format!("c{i}"), of)
    };
    Value::Object((0..n).map(case).collect::<Map<_, _>>())
}

fn names(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("c{i}")).collect()
}

// 14 faults in 7 days of 30 minutes each, so 420 minutes a week, and a trial of 20 known faults and 10 sound plans.
fn lines() -> Value {
    json!({"step": "search", "known": names(20), "sound": names(10), "gain": 0.2, "sent_back_at_most": 0.25,
        "faults": {"what": "a reader left out", "count": 14, "days": 7, "min_each": 30, "from": "counted.md"}})
}

// 10 of the 20 caught with the step and none without it, no sound plan sent back, 100 minutes a week waited.
fn runs() -> Value {
    json!({"known": marks(20, 10, 0), "sound": marks(10, 0, 0), "wait_min": 1, "reviews_week": 100, "points_week": 0.4})
}

// What is said of `runs` by `lines`.
fn judged(lines: &Value, runs: &Value) -> String {
    super::judged(
        &serde_json::from_value(lines.clone()).unwrap(),
        &serde_json::from_value(runs.clone()).unwrap(),
        "then",
    )
}

fn with(mut whole: Value, key: &str, value: Value) -> Value {
    whole[key] = value;
    whole
}

// Catches a number that no longer settles the word, or one that outweighs another.
// Asserts REVIEWER_CALIBRATION.step_judged_by_numbers.
#[test]
fn each_number_gives_its_word() {
    let harmful = |count: u8| json!({"what": "another", "count": count, "days": 7, "min_each": 60, "from": "counted.md"});
    // ten cases do here, which the lines would not be sealed on
    let runs = || with(runs(), "known", marks(10, 5, 0));
    let slow = with(runs(), "wait_min", json!(2.5));
    for (case, runs, word, says) in [
        ("passes", runs(), "TAKEN", "+50% caught over 10 cases"),
        (
            "dear",
            with(runs(), "points_week", json!(1.0)),
            "TAKEN",
            "Tell the GM its price",
        ),
        ("sealed", runs(), "TAKEN", "- Lines sealed then."),
        (
            "no_gain",
            with(runs(), "known", marks(10, 1, 1)),
            "OUT",
            "+0% caught over 10 cases; a gain of 20% matters: THE SAME",
        ),
        (
            "worse",
            with(runs(), "known", marks(10, 0, 5)),
            "OUT",
            "WORSE",
        ),
        (
            "not_shown",
            with(runs(), "known", marks(10, 1, 0)),
            "OUT",
            "CANNOT TELL. Anything but BETTER is OUT.\n  A gain may be there",
        ),
        // 210 minutes saved a week, 250 waited
        (
            "slow",
            slow.clone(),
            "OUT",
            "210 of mending saved, 250 waited",
        ),
        // two harmful faults of an hour a week bring it to 330; one is not counted
        (
            "slow_harmful",
            with(slow.clone(), "harmful", harmful(2)),
            "TAKEN",
            "330 of mending",
        ),
        (
            "slow_one",
            with(slow, "harmful", harmful(1)),
            "OUT",
            "1, under 2 and not counted",
        ),
        (
            "harsh",
            with(runs(), "sound", marks(10, 3, 0)),
            "OUT",
            "30% with the step",
        ),
        (
            "at_line",
            with(runs(), "sound", marks(10, 2, 0)),
            "TAKEN",
            "20% with the step",
        ),
        // as harsh without it: the step raised nothing
        (
            "harsh_both",
            with(runs(), "sound", marks(10, 3, 3)),
            "TAKEN",
            "30% without it",
        ),
    ] {
        let got = judged(&lines(), &runs);
        let held = got.starts_with(&format!("{word}: search\n"));
        assert!(held, "{case}: {got}");
        assert!(got.contains(says), "{case}: {got}");
    }
}

// Catches a step taken on a handful of sound plans, and one kept open though another number put it out.
// Asserts REVIEWER_CALIBRATION.step_judged_by_numbers.
#[test]
fn too_few_sound_plans_cannot_tell() {
    for (n, known, word) in [
        (9, 10, "CANNOT TELL: "),
        (0, 10, "CANNOT TELL: "),
        (9, 2, "OUT: "),
    ] {
        let few = with(runs(), "sound", marks(n, n, 0));
        let few = with(few, "known", marks(20, known, 0));
        let lines = with(lines(), "sound", json!(names(n)));
        let got = judged(&lines, &few);
        assert!(got.starts_with(word), "{got}");
        assert!(got.contains("Nothing is asked of the GM"), "{got}");
    }
}

// The trial the GM was asked about: 3 runs of 40 caught a known fault with the step, 2 without it.
// Asserts REVIEWER_CALIBRATION.step_judged_by_numbers.
#[test]
fn the_step_of_s3462_is_out() {
    let mut known = marks(20, 0, 0);
    known["c0"] = json!({"with": [1, 1], "without": [1, 0]});
    known["c1"] = json!({"with": [0, 1], "without": [1, 0]});
    let got = judged(&lines(), &with(runs(), "known", known));
    assert!(got.starts_with("OUT: "), "{got}");
}

// Catches lines chosen once the runs were seen, and cases dropped or added after them.
// Asserts REVIEWER_CALIBRATION.step_judged_by_numbers.
#[test]
fn the_lines_stand_before_the_runs() {
    let root = scratch("reviewer_step_seal");
    put(
        &root,
        "counted.md",
        "14 in 7 days, 30 minutes each, of 1,000\n",
    );
    write(&root, &json!({"lines": lines(), "runs": runs()}));
    assert!(ask(&root)
        .stderr
        .contains("not those sealed before the runs"));
    write(&root, &json!({"lines": lines()}));
    assert!(ask(&root).stdout.starts_with("SEALED "));
    let sealed = read(&root);
    // asked again it stands, and lines moved since get no seal of their own
    assert_eq!(
        ask(&root).stdout,
        "SEALED 2027-01-01T10:40:00Z already, and not moved since.\n"
    );
    let mut other = sealed.clone();
    other["lines"]["gain"] = json!(0.5);
    write(&root, &other);
    assert!(ask(&root)
        .stderr
        .contains("not those sealed 2027-01-01T10:40:00Z: a new trial"));
    for (key, value, says) in [
        ("known", marks(19, 10, 0), "under \"known\" are not those"),
        ("sound", marks(11, 0, 0), "under \"sound\" are not those"),
        (
            "known",
            json!({"c0": {"with": [], "without": [1]}}),
            "known c0: a mark of 0 or 1",
        ),
        (
            "known",
            json!({"c0": {"with": [1], "without": [2]}}),
            "known c0: a mark of 0 or 1",
        ),
        (
            "harmful",
            json!({"what": "w", "count": 3, "days": 7, "min_each": 30, "from": "counted.md"}),
            "counted.md must hold",
        ),
        ("wait", json!(1), "\"runs\": unknown field `wait`"),
    ] {
        write(
            &root,
            &with(sealed.clone(), "runs", with(runs(), key, value)),
        );
        let got = ask(&root);
        let held = got.code == 1 && got.stderr.contains(says);
        assert!(held, "{key}: {}", got.stderr);
    }
    let mut moved = with(sealed, "runs", runs());
    write(&root, &moved);
    assert!(ask(&root).stdout.starts_with("TAKEN: "));
    assert_eq!(read(&root)["sealed"]["at"], "2027-01-01T10:40:00Z");
    moved["lines"]["gain"] = json!(0.5);
    write(&root, &moved);
    assert!(ask(&root).stderr.contains("not those sealed"));
}

// Catches a trial begun that could settle nothing, and figures no file holds.
// Asserts REVIEWER_CALIBRATION.step_judged_by_numbers.
#[test]
fn lines_that_settle_nothing_are_not_sealed() {
    let root = scratch("reviewer_step_lines");
    put(&root, "counted.md", "14 in 7 days, 30 each\n");
    let faults = |key: &str, value: Value| with(lines()["faults"].clone(), key, value);
    for (key, value, says) in [
        (
            "known",
            json!(names(5)),
            "5 known faults cannot show a gain of 0.2: name 20,",
        ),
        ("gain", json!(0.001), "name 4000,"),
        ("gain", json!(0), "a share over 0"),
        ("sent_back_at_most", json!(1), "a share over 0"),
        ("faults", faults("count", json!(15)), "counted.md must hold"),
        (
            "faults",
            faults("from", json!("none.md")),
            "none.md must hold",
        ),
        ("faults", faults("days", json!(0)), "the days are more"),
        ("faults", faults("days", json!(8)), "counted.md must hold"),
        ("step", json!(null), "\"lines\": "),
    ] {
        write(&root, &json!({"lines": with(lines(), key, value)}));
        let got = ask(&root);
        let held = got.code == 1 && got.stderr.contains(says);
        assert!(held, "{key}: {}", got.stderr);
    }
    put(&root, "n.json", "{");
    assert_eq!(ask(&root).code, 1);
    std::fs::remove_file(root.join("n.json")).unwrap();
    assert_eq!(ask(&root).code, 1);
    assert_eq!(cli(&[], &root, 0.0).code, 2);
}

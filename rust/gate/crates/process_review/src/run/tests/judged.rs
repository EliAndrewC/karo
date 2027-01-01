// What became of the tasks a run filed.

use super::{flag, json, task, Value, World, NOW};
use crate::run::landed;

const MARK: &str = "watch: the daily review, a";
const LATER: &str = "2027-01-05T12:00:00Z";

// A run that filed a task for the step `a`, which has since landed as S7 at `at`; the figure of `a` then printed as `figure`.
fn landed_task(tag: &str, at: u64, figure: &str) -> World {
    let w = World::new(tag);
    w.prints("steps", &flag("a", "above", 10));
    landed_as_s7(&w, at);
    w.prints("step-times STEP=a", figure);
    w
}

// The run over what stands out in `w`, and its task landed as S7 at `at`.
fn landed_as_s7(w: &World, at: u64) {
    w.begin(NOW);
    w.answer("1: WRONG slow\nT1: FINE no\nT2: FINE no", 5, false);
    w.answer(&task("1", "A"), 5, false);
    let develop = karo_project::text("{branches.develop}");
    let path = "specs/closed/standalone-tasks/S7.md";
    w.prints(
        &format!("grep -l -x -F -e {MARK} {develop} -- specs/closed/standalone-tasks"),
        &format!("{develop}:{path}\n"),
    );
    w.prints(
        &format!("log --diff-filter=A --format=%ct {develop} -- {path}"),
        &format!("{at}\n"),
    );
    w.prints("tasks 2026-12-31T12:00:00Z", "TEXT=a-page");
    w.prints("steps", "");
    w.write(
        "git/karo-events/usage/usage.jsonl",
        "{\"tasks\":[\"S7\"],\"tokens\":{\"total\":50}}\n{\"tasks\":[\"S70\"]}\n",
    );
}

// 2027-01-01T12:00:00Z
const DAY_ONE: u64 = 1_798_804_800;

// Catches a change that lowered nothing left in with nobody asked, or its removal not filed.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_task_that_lowered_nothing_is_taken_out() {
    let w = landed_task("review-out", DAY_ONE, "NUMBER 5.7 VARIES 0.3");
    w.begin(LATER);
    assert!(w.page().contains("- S7 for `a`: 5.8 s before, 5.7 s now, 0.3 s from day to day, promised 0.3 s; 0.50 points of the week; it did not help\n"));
    w.answer("T1: FINE no\nT2: FINE no", 5, false);
    assert_eq!(w.last()["ask"]["of"], json!(["S7"]));
    w.answer("S7: OUT its figure stood", 5, false);
    assert_eq!(
        w.last()["filed"][0]["title"],
        "S7 is taken out, which did not lower a"
    );
}

// Catches a figure judged before it had its two days, one judged twice, and one that saved a part of what was promised called a failure.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_task_that_helped_in_part_stays_and_is_judged_once() {
    let w = landed_task("review-part", DAY_ONE, "NUMBER 2 VARIES 0.3");
    w.begin("2027-01-02T12:00:00Z");
    assert!(!w.page().contains("S7"));
    w.prints("tasks 2027-01-02T12:00:00Z", "TEXT=a-page");
    w.begin(LATER);
    assert!(w.page().contains("it helped, by less than was promised"));
    w.prints("tasks 2027-01-05T12:00:00Z", "TEXT=a-page");
    w.begin("2027-01-06T12:00:00Z");
    assert!(!w.page().contains("S7"));
}

// Catches a slow tail that was mended taken out again, its usual time read, which such a mend leaves as it was.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_slow_tail_is_judged_by_what_its_slow_runs_lose() {
    let w = World::new("review-tail");
    let by = "make step-times STEP=a OF=tail";
    let mut tail: Value =
        serde_json::from_str(flag("a", "tail", 30).strip_prefix("FLAG ").unwrap()).unwrap();
    tail["by"] = json!(by);
    w.prints("steps", &format!("FLAG {tail}\n"));
    landed_as_s7(&w, DAY_ONE);
    assert!(w
        .read("git/karo-lane/process-review-2026-12-31T120000Z.md")
        .contains("; what is to fall is the number of `make step-times STEP=a OF=tail`\n"));
    w.prints("step-times STEP=a", "NUMBER 5.8 VARIES 0.1");
    w.prints("step-times STEP=a OF=tail", "NUMBER 2 VARIES 4");
    // three days on, the loss still holds a day from before the landing
    w.begin("2027-01-04T12:00:00Z");
    assert!(!w.page().contains("S7"));
    w.prints("tasks 2027-01-04T12:00:00Z", "TEXT=a-page");
    w.begin(LATER);
    assert!(w
        .page()
        .contains("- S7 for `a`: 30.0 s before, 2.0 s now, 4.0 s from day to day"));
    assert!(w.page().contains("; it helped"));
    // one that did not help is taken out by the same figure
    w.prints("step-times STEP=a OF=tail", "NUMBER 29 VARIES 4");
    let rows = w.read("git/karo-lane/process-review.jsonl");
    let before: Vec<&str> = rows.lines().filter(|l| !l.contains(LATER)).collect();
    w.write(
        "git/karo-lane/process-review.jsonl",
        &(before.join("\n") + "\n"),
    );
    w.begin(LATER);
    w.answer("T1: FINE no\nT2: FINE no", 5, false);
    w.answer("S7: OUT its figure stood", 5, false);
    assert_eq!(w.last()["filed"][0]["by"], by);
}

// Catches a mend of a slow tail that swings by more than it lost called no help, and taken out, while the swing still holds the mend's own fall;
// one that is never settled; and a reading that is not settled counted among those that stop the runs.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_figure_that_varies_too_much_is_read_again_until_it_is_settled() {
    // what is read at last, and what is said of it
    for (figure, said) in [
        ("NUMBER 0 VARIES 0", "; it helped\n"),
        ("NUMBER 5 VARIES 6", "; it did not help\n"),
    ] {
        let w = landed_task("review-unsettled", DAY_ONE, "NUMBER 0 VARIES 6");
        // the last run before the 17 days are over, which a slow tail's 14 stretches of three days take to come after the landing
        for now in [LATER, "2027-01-18T11:00:00Z"] {
            w.prints(&format!("tasks {now}"), "TEXT=a-page");
            w.begin(now);
            assert!(w.page().contains("; not settled, as it varies too much"));
            w.answer("T1: FINE no\nT2: FINE no", 5, false);
            assert_eq!(w.last()["closed"], true);
        }
        let rows = crate::run::rows(&w.dir.path().join("git"));
        let set = w
            .with(|p| crate::run::settings::Settings::read(&p.tree))
            .unwrap();
        assert!(!landed::stopped(&set, &rows));
        w.prints("step-times STEP=a", figure);
        w.begin("2027-01-18T12:00:00Z");
        assert!(w.page().contains(said));
    }
}

// Catches a whole mend said to fall short, its promise opening with a word or naming no number.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_promise_is_read_by_the_number_in_it() {
    for (should, said) in [
        ("about 2 s", "; it helped\n"),
        ("about 1 s for a day", "less than was promised"),
        ("some tenths", "; it helped\n"),
    ] {
        let w = landed_task("review-promise", DAY_ONE, "NUMBER 2 VARIES 0.3");
        let rows = w.read("git/karo-lane/process-review.jsonl");
        let promised = rows.replace("\"should\":\"0.3 s\"", &format!("\"should\":\"{should}\""));
        assert_ne!(rows, promised);
        w.write("git/karo-lane/process-review.jsonl", &promised);
        w.begin(LATER);
        assert!(w.page().contains(said));
    }
}

// Catches the form or the words of it read wrongly.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_figure_that_cannot_be_read_is_said_and_asked_again() {
    let w = landed_task("review-untold", DAY_ONE, "NUMBER 2");
    let line = w.begin(LATER);
    assert!(line.contains("skipped: S7: its figure, or how far that varies, could not be read"));
}

// Catches a review that goes on filing though most of what it filed did harm, and one that tells the GM of it at every run.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn once_most_did_not_help_none_is_filed_and_the_gm_is_told_once() {
    let w = World::new("review-stopped");
    let bad = json!({"run": "2026-12-01T00:00:00Z", "n": 0, "landed": [{"mark": "x", "helped": false}, {"mark": "y", "helped": false}]});
    w.write("git/karo-lane/process-review.jsonl", &format!("{bad}\n"));
    let set = w
        .with(|p| crate::run::settings::Settings::read(&p.tree))
        .unwrap();
    assert!(landed::stopped(&set, std::slice::from_ref(&bad)));
    w.prints("steps", &flag("a", "above", 10));
    for (since, now) in [("2026-12-01T00:00:00Z", NOW), (NOW, "2027-01-01T12:00:00Z")] {
        w.prints(&format!("tasks {since}"), "TEXT=a-page");
        w.begin(now);
        w.answer("1: WRONG slow", 5, false);
        w.answer(&task("1", "A"), 5, false);
        assert!(w
            .page()
            .contains("over half of the last tasks filed did not help"));
    }
    assert!(w.filed().is_empty());
    assert_eq!(w.read("git/karo-lane/gm-next.txt").lines().count(), 1);
}

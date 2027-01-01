// The forms of what the agents and the steps' report say, by value.

use super::{json, said, World, NOW};

// Catches a reader's line on a name that was not asked, one with no reason, and a task with a part left out taken as answers.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_line_that_does_not_hold_is_no_answer() {
    let names = ["1", "T1", "S9"].map(str::to_owned);
    assert_eq!(
        said::read("- 1: WRONG slow\nT1: FINE\n7: WRONG slow", &names),
        json!({"1": "WRONG slow"})
    );
    let held = said::causes("1, T1: TASK a | NOW 5 | SHOULD 1 | BY make x | WHY y\n1: TASK a | NOW 5\nS9: OUT no gain\n1: MAYBE so\n1: NOTHING", &names);
    assert_eq!(
        held,
        [
            json!({"of": ["1", "T1"], "kind": "TASK", "title": "a", "now": "5", "should": "1", "by": "make x", "why": "y"}),
            json!({"of": ["S9"], "kind": "OUT", "why": "no gain"})
        ]
    );
}

// Catches a time let through to the estimator, and a sentence sent back for a word that is none.
// Asserts PROCESS_REVIEWED_DAILY.expected_time_blind.
#[test]
fn a_sentence_with_a_time_in_it_is_told_from_one_without() {
    for s in [
        "known in 3 s",
        "known in 0.5s",
        "takes minutes",
        "within 20 ms.",
        "2h of logs",
    ] {
        assert!(said::holds_time(s), "{s}");
    }
    for s in [
        "every page's links are known",
        "12 files are read",
        "the last day's lines",
        "S3051 is known",
    ] {
        assert!(!said::holds_time(s), "{s}");
    }
}

// Catches the form or the words of it read wrongly.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_number_is_read_with_how_far_it_varies() {
    assert_eq!(
        said::number("a table\nNUMBER 4.1 VARIES 0.3\n"),
        Some((4.1, Some(0.3)))
    );
    assert_eq!(said::number("NUMBER 4.1 WORK 3"), Some((4.1, None)));
    assert_eq!(said::number("none"), None);
}

// Catches a report skipped without its reason.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn each_report_that_cannot_be_read_says_why() {
    let w = World::new("review-skipped");
    w.prints("steps", "");
    w.prints("moves", "no moves in these hours");
    let line = w.begin(NOW);
    assert!(line.contains("skipped: moves: nothing ran"));
    std::fs::remove_file(w.dir.path().join("lists/tasks.md")).unwrap();
    std::fs::remove_file(w.dir.path().join(".claude/agents/process-review.md")).unwrap();
    let line = w.begin("2027-01-01T12:00:00Z");
    assert!(line.ends_with("skipped: tasks: it has no checklist yet; skipped: moves: it has no checklist yet; skipped: every checklist: its agents are not there yet\n"));
}

// Catches a question that its report could not answer read as passed, in the reader's old words too, and a second reader started for it.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn a_question_that_its_report_cannot_answer_is_not_passed() {
    let w = World::new("review-told");
    w.prints("steps", "");
    w.begin(NOW);
    let line = w.answer("T1: FINE not told: no list\nT2: UNTOLD no sum", 5, false);
    assert_eq!(
        w.last()["answers"],
        json!({"T1": "UNTOLD no list", "T2": "UNTOLD no sum"})
    );
    assert!(line.contains(" 0 findings, "));
    assert!(line.contains("; not told by its report: T1, T2; skipped"));
    assert!(w
        .page()
        .contains("- not told by its report, so not passed: T1, T2\n"));
    let report = w.with(|p| crate::run::cli(&["report".to_owned()], p));
    assert!(report
        .stdout
        .ends_with("\nUNTOLD 2\nDROPPED 0\nASKINGS 0\n"));
}

// Catches a report made from an older form, or of which the opening alone was asked for, handed to its reader as whole.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn a_report_that_may_lack_parts_says_so_on_the_page() {
    let w = World::new("review-lacks");
    w.prints("steps", "");
    let older = ".settings/a.txt.jinja does not read (syntax error): the last one that did is used";
    w.prints(
        "tasks 2026-12-30T12:00:00Z",
        &format!("one\n\n{older}\n\nFor a model, never the page: make tasks TEXT=a-page"),
    );
    w.begin(NOW);
    let says = "Parts of that text may be missing: ";
    assert!(w.page().contains(&format!("{says}{older}\n")));
    // the whole text was asked for after its opening
    assert_eq!(w.page().matches(says).count(), 1);
    w.prints(
        "moves",
        "a move\n\nFor a model, never the page: make moves TEXT=b",
    );
    w.prints("tasks 2026-12-31T12:00:00Z", "TEXT=a-page");
    w.begin("2027-01-01T12:00:00Z");
    assert!(w
        .page()
        .contains(&format!("{says}this is its opening alone. For a model")));
}

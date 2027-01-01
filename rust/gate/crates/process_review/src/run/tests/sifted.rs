// What the readers are asked of and what they are not, and how the page parts the two from what an agent failed to answer.

use serde_json::json;

use super::{flag, rows, task, World, NOW};

// Catches a step that loses next to nothing put before a reader, one left out unseen, and a task left from the run before dropped since its step is now small.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn a_step_that_loses_little_is_named_and_nobody_is_asked_of_it() {
    let w = World::new("review-small");
    w.set(&json!({"worth-a-look": 0.02, "tasks": 0}));
    let flags = [("a", 9), ("b", 40), ("c", 3), ("d", 20)];
    let flags: String = flags.iter().map(|(s, l)| flag(s, "above", *l)).collect();
    w.prints("steps", &(flags + "TOTAL 1000\n"));
    w.begin(NOW);
    assert_eq!(w.last()["ask"]["of"], json!(["1", "2", "T1", "T2"]));
    let page = w.page();
    assert!(page.contains("1. `b`: 340 runs") && page.contains("2. `d`: 340 runs"));
    assert!(page.contains("\nNobody is asked of these 2 by themselves, as each loses under 20 s a day, 12 s in all; each with what a day loses and its median: `a` 9, 5.8; `c` 3, 5.8.\n"));
    w.answer("1: WRONG slow\nT1: FINE no\nT2: FINE no", 1, false);
    w.answer(&task("1", "B"), 1, false);
    assert_eq!(w.last()["left"][0]["title"], "B");
    // the step is small the next day, and its task is filed
    w.set(&json!({"worth-a-look": 0.02}));
    w.prints("tasks 2026-12-31T12:00:00Z", "TEXT=a-page");
    w.prints("steps", &(flag("b", "above", 5) + "TOTAL 1000\n"));
    w.begin("2027-01-01T12:00:00Z");
    w.answer("T1: FINE no\nT2: FINE no", 1, false);
    assert_eq!(w.filed(), ["B"]);
}

// Catches causes that nobody was asked for called not answered, where an agent that truly failed is lost among them, and one that failed left unsaid.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn what_nobody_was_asked_is_counted_apart_from_what_an_agent_failed_to_answer() {
    let w = World::new("review-unasked");
    w.set(&json!({"findings": 2}));
    let flags = [("a", 40), ("b", 30), ("c", 20), ("d", 10)];
    let flags: String = flags.iter().map(|(s, l)| flag(s, "above", *l)).collect();
    w.prints("steps", &flags);
    w.begin(NOW);
    let wrong =
        "1: WRONG slow\n2: WRONG slow\n3: WRONG slow\n4: WRONG slow\nT1: FINE no\nT2: FINE no";
    w.answer(wrong, 1, false);
    assert_eq!(w.last()["ask"]["of"], json!(["1", "2"]));
    // it says nothing of 2, and names 3 by itself
    let line = w.answer("1, 3: NOTHING one cause", 1, false);
    assert!(line.contains("; not answered: the cause of 2; called wrong and not asked about: 1;"));
    let page = w.page();
    assert!(page.contains("- not answered: the cause of 2\n- called wrong and not asked about: 1, since the reader of causes takes 2 at most, those that lose most\n"));
    assert_eq!(rows(&w.dir.path().join("git")).len(), 3);
}

// Catches a slow tail told by its last day's longest run beside a loss of several days' runs.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn a_slow_tail_is_told_with_its_slow_runs() {
    let w = World::new("review-slow-runs");
    let more = r#""slow": 3, "slow_of": 90, "slowest": ["74 s to 2026-12-30T10:00:00Z"], "step""#;
    let tail = flag("a", "tail", 10).replace(r#""step""#, more);
    w.prints("steps", &tail);
    w.begin(NOW);
    assert!(w.page().contains("expected some tenths; 3 of 90 runs were slow, one of them 74 s to 2026-12-30T10:00:00Z; the week before"));
}

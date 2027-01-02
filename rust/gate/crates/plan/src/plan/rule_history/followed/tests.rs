// The attempts an entry says it follows, on a scratch tree.

use karo_gate_core::ci::fixtures::put;

use super::super::tests::world;
use super::super::{report, Form};
use super::told;

// Would catch an attempt left out that only the later entry's words lead to, as S2462's was; one that an entry about another rule follows
// brought in; and a second step taken, to what the followed attempt itself followed.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn an_attempt_that_an_entry_at_the_rule_says_it_follows_is_read_first() {
    let dir = world("rule-history-followed");
    put(&dir, "docs/process/LATER/history.md", "## Again (2026-12-28, S40, `WOKEN.only_to_act`)\n\n- **Weighed**: a further\n  attempt after 470 T09,\n  T10 and S41, not enough because S42 was late.\n\n## Of another rule (2026-12-28, S43, `own`)\n\n- **Weighed**: a further attempt after S44, not enough. `WOKEN.only_to_act` stands.\n");
    put(&dir, "docs/process/TERSE/history.md", "## First (2026-12-27, S41)\n\n- **Weighed**: a further attempt after S45, not enough.\n- **Reopens**: its cost.\n\n## Listed (2026-12-27, 470 T10)\n\n## Late (2026-12-27, S42)\n\n## Of the other (2026-12-27, S44)\n\n## Two steps off (2026-12-27, S45)\n");
    let said = report(&dir, &dir, ("WOKEN", "only_to_act"), &[], Form::Headings);
    let (first, _) = said.split_once("\nNEAR").unwrap();
    let of_it: Vec<&str> = first.lines().filter(|l| l.contains("TERSE")).collect();
    let two = [
        "- TERSE: First (2026-12-27, S41) [followed by one that names the rule: S41] docs/process/TERSE/history.md:1",
        "- TERSE: Listed (2026-12-27, 470 T10) [followed by one that names the rule: 470 T10] docs/process/TERSE/history.md:6",
    ];
    assert_eq!(of_it, two);
    assert!(first.contains("  Reopens: its cost."));
}

// Would catch a form the histories use read as none, and a task named past the words that say what is followed.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn the_words_end_at_not_enough_the_clause_or_the_bullet() {
    let of = |text: &str| told(text).into_iter().collect::<Vec<_>>().join(" ");
    assert_eq!(
        of("A further attempt after F532.T03 and S1 (`a.md`), not enough: S2"),
        "532 T03 S1"
    );
    assert_eq!(
        of("a further attempt at S1's trouble after S2: S3"),
        "S1 S2"
    );
    assert_eq!(of("a further attempt after S1. S2 stands"), "S1");
    assert_eq!(of("a further attempt after S1\n- **Taken**: S2"), "S1");
    assert_eq!(of("a further attempt after S1"), "S1");
    assert_eq!(of("a first attempt, beside S1"), "");
}

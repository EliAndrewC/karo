// A task's file whose folded-in notes met its filled plan section.

use super::{is_task, merged};

const STUB: &str = "### S1 (<why>)\n";
const FILLED: &str = "### S1 (a cause)\n";

fn conflict(ours: &str, base: &str, theirs: &str) -> String {
    format!("---\n\n<<<<<<< a\n{ours}||||||| b\n{base}=======\n{theirs}>>>>>>> c\n\nrest\n")
}

fn done(ours: &str, base: &str, theirs: &str) -> Option<String> {
    let files = [base, ours, theirs].map(|side| format!("---\n\n{side}\nrest\n"));
    let text = merged(&conflict(ours, base, theirs), &files)?;
    Some(
        text.strip_prefix("---\n\n")?
            .strip_suffix("\nrest\n")?
            .to_owned(),
    )
}

fn note(words: &str) -> String {
    format!("      folded in: {words}\n")
}

// Catches a hand-in stopped by a note its task was given while it was built, and a note or the filled section lost.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn notes_and_a_filled_section_are_both_kept() {
    let (one, two) = (note("one"), note("two"));
    let noted = format!("{one}\n{STUB}");
    let want = Some(format!("{one}\n{FILLED}"));
    assert_eq!(done(&noted, STUB, FILLED), want);
    assert_eq!(done(FILLED, STUB, &noted), want);
    // the builder took the first note in already, and git shows its section as unchanged below
    let both = format!("{one}{two}\n{STUB}");
    let kept = Some(format!("{one}{two}"));
    assert_eq!(done(&both, STUB, &one), kept);
    // each side added a note, and one took the base's out
    assert_eq!(
        done(&two, &one, &format!("{one}{}", note("three"))),
        Some(two.clone() + &note("three"))
    );
    assert_eq!(done(&format!("{one}{two}"), &one, ""), Some(two));
}

// Catches a hand-in stopped by words filed above a plan section its builder filled meanwhile (F535.T28, F533.T13), or added to both sides
// alike (S3201, S3337).
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id.
#[test]
fn what_stands_above_the_plan_section_and_the_section_are_settled_apart() {
    let filed = format!("Filed words.\n\n{STUB}");
    let want = Some(format!("Filed words.\n\n{FILLED}"));
    assert_eq!(done(&filed, STUB, FILLED), want);
    assert_eq!(done(FILLED, STUB, &filed), want);
    let both = format!("Filed words.\n\n{FILLED}");
    assert_eq!(done(&filed, &format!("Old.\n\n{STUB}"), &both), want);
    // above it one side reworded, the other added a paragraph; the section filled by one
    assert_eq!(
        done(
            &format!("New.\n\n{STUB}"),
            &format!("Old.\n\n{STUB}"),
            &format!("Old.\n\nMore.\n\n{FILLED}")
        ),
        Some(format!("New.\n\nMore.\n\n{FILLED}"))
    );
    // the section changed by both
    assert_eq!(done("### S1 (x)\n", STUB, FILLED), None);
}

// Catches an added paragraph lost, or laid twice, beside one the other side changed (S2236, F535.T10, S2672).
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id.
#[test]
fn a_paragraph_one_side_added_is_kept_beside_one_the_other_changed() {
    for (adds, base, other, want) in [
        ("A\n\nGM\n", "A\n", "B\n", "B\n\nGM\n"),
        ("N\n\nA\n", "A\n", "B\n", "N\n\nB\n"),
        ("N\n\nA\n", "A\n", "N\n", "N\n"),
        ("A\n\nN\n", "A\n", "B\n\nN\n", "B\n\nN\n"),
        ("N\n\nA\n", "A\n", "A\n\nM\n", "N\n\nA\n\nM\n"),
        ("N\n\nA\n", "\nA\n", "\nB\n", "N\n\nB\n"),
        ("A\n\nN\n\n", "A\n\n", "B\n\n", "B\n\nN\n\n"),
    ] {
        let want = Some(want.to_owned());
        assert_eq!(done(adds, base, other), want, "{adds:?} on {other:?}");
        assert_eq!(done(other, base, adds), want, "{other:?} under {adds:?}");
    }
}

// Catches filed words laid twice where the builder had copied them to another place of the file (S2236), and a paragraph lost because the
// file has the same words elsewhere that no one added.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id.
#[test]
fn a_paragraph_is_left_out_only_where_the_other_side_put_it_in_too() {
    // the top of the file in the base and on the other side, the words filed under the passage, and what the passage becomes
    for (was, top, filed, want) in [
        ("", "GM\n\n", "GM\n", Some("B\n")),
        ("", "GM\n\n", "GM\n\nMore\n", None),
        ("GM\n\n", "GM\n\n", "GM\n", Some("B\n\nGM\n")),
        ("", "GM and more\n\n", "GM\n", Some("B\n\nGM\n")),
        ("", "So:\nGM\n\n", "GM\n", Some("B\n\nGM\n")),
    ] {
        let adds = format!("A\n\n{filed}");
        let [base, ours, theirs] = [(was, "A\n"), (was, &adds), (top, "B\n")]
            .map(|(above, passage)| format!("---\n\n{above}{passage}"));
        let text = |ours: &str, theirs: &str| {
            let text = conflict(ours, "A\n", theirs).replace("---\n\n", &format!("---\n\n{top}"));
            text.replace("\nrest\n", "")
        };
        let want = want.map(|passage| format!("---\n\n{top}{passage}"));
        let (one, two) = (text(&adds, "B\n"), text("B\n", &adds));
        let files = [base, ours, theirs];
        assert_eq!(merged(&one, &files), want, "{was:?} {top:?} {filed:?}");
        let [base, ours, theirs] = files;
        assert_eq!(merged(&two, &[base, theirs, ours]), want);
    }
}

// Catches two paragraphs added at one place put in an order nobody chose, a line added to a paragraph taken for one of its own, and words kept beside a passage the other side took out.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id.
#[test]
fn paragraphs_that_meet_stop() {
    assert_eq!(done("N\n\nA\n", "A\n", "M\n\nA\n"), None);
    assert_eq!(done("A\n\nN\n", "A\n", "A\n\nM\n"), None);
    assert_eq!(done("N\nA\n", "A\n", "B\n"), None);
    assert_eq!(done("A\nN\n", "A\n", "B\n"), None);
    assert_eq!(done("N\n\nA\n", "A\n", ""), None);
    assert_eq!(done("N\n", "", "M\n"), None);
}

// Catches words lost where the passage holds more than notes and one side's section.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn any_other_passage_is_left() {
    let one = note("one");
    assert_eq!(done("a\n", "b\n", "c\n"), None);
    assert_eq!(done(&format!("{one}\na\n"), "b\n", "c\n"), None);
    assert_eq!(done(&format!("a\n{one}"), "", ""), None);
}

#[test]
fn a_task_s_own_file_is_told_by_its_place() {
    assert!(is_task("specs/open/standalone-tasks/S1.md"));
    assert!(is_task("specs/open/features/451-x/tasks/F451.T01.md"));
    assert!(!is_task("specs/open/features/451-x/plan.md"));
    assert!(!is_task("docs/tasks/a.md"));
}

// Catches the other lines of a passage lost where every note of it was taken in.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn the_lines_left_once_every_note_is_taken_stand_alone() {
    let had = format!("{}x\n", note("one"));
    assert_eq!(done(&had, &had, "x\n").as_deref(), Some("x\n"));
}

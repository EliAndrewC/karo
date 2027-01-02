// The gates of a feature's shape and what a phase puts to its tasks, over the real pages.

use std::path::Path;

use karo_records::features::shape::{Now, SHAPES};

use super::super::tests::root;
use super::super::{answers, filed, set_aside, ANSWER, PROMPT};
use super::{added, block, cli, LISTS};

fn numbers(shape: usize, at: usize) -> Vec<String> {
    let text = block(
        &root(),
        "600",
        Now {
            shape: &SHAPES[shape],
            at,
        },
    )
    .unwrap();
    let titled = text.lines().filter_map(|l| l.split_once(". **"));
    titled.map(|(n, _)| n.to_owned()).collect()
}

// Would catch: a question of either page that no gate asks or two ask, one asked before a phase starts put off to its end, and a page whose
// phases are not those the reader knows.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn every_question_is_asked_at_one_gate() {
    let asked = |shape: usize| {
        (0..4)
            .map(|at| numbers(shape, at).join(" "))
            .collect::<Vec<_>>()
    };
    assert_eq!(asked(0), ["1 2", "3 4", "5 6 7 8 9", "10"]);
    assert_eq!(asked(1), ["1 2 3 4", "5 6 7", "8 9", "10"]);
    for (list, shape) in LISTS.iter().zip(&SHAPES) {
        assert_eq!((list.of, list.page), (shape.name, shape.page));
    }
}

// Would catch: a task asked its feature's ten questions, or nothing where its phase adds one, and one whose block the hand-in does not read.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn a_phase_adds_one_question_to_its_tasks() {
    let of = |shape: usize, at: usize| {
        added(
            &root(),
            Now {
                shape: &SHAPES[shape],
                at,
            },
        )
        .unwrap()
    };
    for (shape, at) in [(0, 0), (0, 1), (1, 0), (0, 4), (2, 0)] {
        assert_eq!(of(shape, at), None);
    }
    let trials = of(0, 2).unwrap();
    assert!(trials
        .contains("### {T} Questions: Overhaul, trials (docs/process/question-lists/overhaul.md)"));
    let held = trials.contains("1. **Of the trial itself: Which")
        && trials.contains("Of a fix between two trials: Is the cause");
    assert!(held, "{trials}");
    assert!(trials.contains("(when: after)"));
    assert!(of(0, 3).unwrap().contains("(when: after)"));
    for at in 1..4 {
        assert!(of(1, at).unwrap().contains("(when: before)"));
    }
    let own = trials.trim_start().replace("{T}", "T07");
    assert!(filed(&own, "T07"));
    assert!(set_aside(&own, "T07", false)
        .1
        .contains("not begun: Overhaul"));
    assert!(answers::judged_as(&own, "Overhaul", "trials").contains("1 not answered"));
}

// Would catch: a page changed so that its last table lacks a phase, taken for a phase that adds nothing.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn a_page_that_does_not_read_is_said() {
    let dir = karo_os::tempdir::TempDir::new("shape-page");
    let now = Now {
        shape: &SHAPES[0],
        at: 0,
    };
    assert!(added(dir.path(), now)
        .unwrap_err()
        .contains("overhaul.md: "));
    let page = dir.path().join(SHAPES[0].page);
    std::fs::create_dir_all(page.parent().unwrap()).unwrap();
    std::fs::write(&page, "| # | q | w |\n|---|---|---|\n| Phase |\n").unwrap();
    assert!(added(dir.path(), now)
        .unwrap_err()
        .contains("no row for `design`"));
    assert!(block(dir.path(), "600", now)
        .unwrap_err()
        .contains("no question reads as asked at the end of `design`"));
}

fn run(root: &Path, words: &[&str]) -> (i32, String) {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = cli(&words, root).unwrap();
    (r.code, r.stdout + &r.stderr)
}

// Would catch: a phase left with a question open, a gate that writes its questions twice, and a last gate that never ends.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn a_gate_holds_its_phase_until_each_question_is_answered() {
    let dir = karo_os::tempdir::TempDir::new("shape-gate");
    let at = dir.path();
    let d = at.join("specs/open/features/600-x");
    std::fs::create_dir_all(&d).unwrap();
    for shape in &SHAPES[..2] {
        let page = at.join(shape.page);
        std::fs::create_dir_all(page.parent().unwrap()).unwrap();
        std::fs::copy(root().join(shape.page), page).unwrap();
    }
    assert!(cli(&["other".to_owned()], at).is_none());
    assert_eq!(run(at, &["shape", "777"]).0, 2);
    std::fs::write(d.join("spec.md"), "**Shape**: none\n").unwrap();
    assert!(run(at, &["shape", "600"]).1.contains("has no shape"));
    assert_eq!(run(at, &["shape", "600", "end"]).0, 2);
    std::fs::write(d.join("spec.md"), "**Shape**: Sweep\n").unwrap();
    assert!(run(at, &["shape", "600"]).1.contains("names no shape"));
    std::fs::write(d.join("spec.md"), "**Shape**: Changeover\n").unwrap();
    let (code, said) = run(at, &["shape", "600"]);
    let held = code == 0 && said.contains("Changeover, settle - its questions are not written yet");
    assert!(held, "{said}");
    let kept = d.join("shape.md");
    assert!(!kept.exists());
    assert_eq!(run(at, &["shape", "600", "end"]).0, 2);
    for (phase, next) in [
        ("settle", "build"),
        ("build", "move"),
        ("move", "delete"),
        ("delete", "over"),
    ] {
        let (code, said) = run(at, &["shape", "600", "end"]);
        let held_2 = code == 2 && said.contains(&format!("stays in {phase} - Changeover: "));
        assert!(held_2, "{said}");
        let text = std::fs::read_to_string(&kept).unwrap();
        let heading = format!("### 600 Questions: Changeover, {phase} (");
        assert_eq!(text.matches(&heading).count(), 1, "{text}");
        let answered = text.replace(
            &format!("{ANSWER}{PROMPT}"),
            &format!("{ANSWER}`S12` shows it"),
        );
        std::fs::write(&kept, answered).unwrap();
        assert!(run(at, &["shape", "600"]).1.contains("all answered"));
        let (code, said) = run(at, &["shape", "600", "end"]);
        let held_3 = code == 0 && said.contains(&format!("now Changeover, {next}"));
        assert!(held_3, "{said}");
    }
    assert!(run(at, &["shape", "600"]).1.contains("no gate is left"));
}

// Would catch: the trials ended on their answers alone, with no judgment written; and a gate no judged trial opens, a slow one among them.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout.
#[test]
fn the_gate_that_ends_the_trials_looks_at_the_last_one() {
    let dir = karo_os::tempdir::TempDir::new("shape-gate-trials");
    let at = dir.path();
    let d = at.join("specs/open/features/600-x");
    std::fs::create_dir_all(&d).unwrap();
    let page = at.join(SHAPES[0].page);
    std::fs::create_dir_all(page.parent().unwrap()).unwrap();
    std::fs::copy(root().join(SHAPES[0].page), page).unwrap();
    std::fs::write(d.join("spec.md"), "**Shape**: Overhaul\n").unwrap();
    let kept = d.join("shape.md");
    let trial = "| trial | expected minutes | minutes | causes |\n|---|---|---|---|\n| 1 | 5 | 101 | none |\n";
    std::fs::write(&kept, format!("**Phase**: trials\n\n{trial}")).unwrap();
    let (code, said) = run(at, &["shape", "600", "end"]);
    let held = code == 2 && said.contains("its questions are now in");
    assert!(held, "{said}");
    let (_, said) = run(at, &["shape", "600"]);
    let held_2 = said.contains("not answered") && said.contains("; no judgment ends the trials");
    assert!(held_2, "{said}");
    let text = std::fs::read_to_string(&kept).unwrap();
    let answered = text.replace(
        &format!("{ANSWER}{PROMPT}"),
        &format!("{ANSWER}`S12` shows it"),
    );
    std::fs::write(&kept, &answered).unwrap();
    let (code, said) = run(at, &["shape", "600", "end"]);
    let held_3 = code == 2 && said.contains("600-x stays in trials - no judgment ends the trials");
    assert!(held_3, "{said}");
    let line = "**Ready to roll out**: 2027-01-02, after trial 1: no big general fault is left that would slow a fix-up; evidence: specs/open/features/600-x/spec.md";
    std::fs::write(&kept, format!("{line}\n{answered}")).unwrap();
    let (code, said) = run(at, &["shape", "600", "end"]);
    let held_4 = code == 0 && said.contains("now Overhaul, rollout");
    assert!(held_4, "{said}");
}

// Would catch a page with no `When` column read as one that says when, and a gate that cannot write its questions passing in silence.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn a_page_with_no_when_column_and_a_kept_file_that_cannot_be_written() {
    let dir = karo_os::tempdir::TempDir::new("shape-no-when");
    let now = Now {
        shape: &SHAPES[0],
        at: 0,
    };
    let page = dir.path().join(SHAPES[0].page);
    std::fs::create_dir_all(page.parent().unwrap()).unwrap();
    std::fs::write(
        &page,
        "| Phase | Question |\n|---|---|\n| design | is it so? |\n",
    )
    .unwrap();
    let asked = added(dir.path(), now).unwrap().unwrap();
    let held = asked.contains("is it so?") && !asked.contains("(when: ");
    assert!(held, "{asked}");

    std::fs::copy(root().join(SHAPES[0].page), &page).unwrap();
    let d = dir.path().join("specs/open/features/600-x");
    std::fs::create_dir_all(d.join("shape.md")).unwrap();
    std::fs::write(d.join("spec.md"), "**Shape**: Overhaul\n").unwrap();
    assert!(super::gate(dir.path(), &d, true)
        .unwrap_err()
        .contains("shape.md"));
}

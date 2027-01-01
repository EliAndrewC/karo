// What a hand-in asks of a task that runs a procedure: its opening check's questions, and nothing of its close-out.

use karo_gate_core::ci::fixtures::put;
use karo_gate_task_tick::tick::Section;
use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::procedure::unanswered;

// Would catch: a procedure task handed in with its questions open, which nobody is left to answer at its close-out.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
#[test]
fn a_procedure_task_s_questions_are_asked_at_its_hand_in() {
    let dir = TempDir::new("hand-in-procedure-questions");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    let home = "specs/open/features/9001-x";
    karo_gate_core::ci::fixtures::tasks(root, home, &["T01 [procedure: conv] a", "T02 b"]);
    let list = |task: &str, said: &str| {
        format!("### {task} Questions: Lane, new (docs/process/question-lists/lane.md)\n\n1. **Is it asked for?**\n   - **Answer**: {said}\n\n")
    };
    let both = ["T01".to_owned(), "T02".to_owned()];
    put(root, "specs/open/features/9001-x/plan.md", "# plan\n");
    for task in ["T01", "T02"] {
        karo_gate_core::ci::fixtures::task_text(root, home, task, &list(task, "Yes."));
    }
    let said = unanswered(root, "9001-x", &both);
    assert_eq!(said.len(), 1, "{said:?}");
    has(
        &said[0],
        "T01's questions are not all answered - Lane: 1 names nothing",
    );
    let own = karo_gate_core::ci::fixtures::task_file(home, "T01");
    let text = std::fs::read_to_string(root.join(&own)).unwrap();
    put(root, &own, &text.replace("Yes.", "RN-213."));
    assert!(unanswered(root, "9001-x", &both).is_empty());
}

// A hand-in that mixes a procedure task with a default one asks nothing of the procedure task's close-out, which runs after the
// hand-in, while a tick of that task, at `Section::Owed`, still holds it there.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_mixed_hand_in_asks_nothing_of_its_procedure_task_s_close_out() {
    let dir = TempDir::new("hand-in-procedure-mixed");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    karo_gate_core::ci::fixtures::tasks(
        root,
        "specs/open/features/9001-x",
        &["T01 [procedure: conv] a", "T02 b"],
    );
    put(root, "specs/open/features/9001-x/plan.md", "# plan\n");
    let d = root.join("specs/open/features/9001-x");
    let tree = root.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "KARO_GATE_TREE").then(|| tree.clone());
    let asked = |section: Section| {
        let one = ["T01".to_owned()];
        karo_gate_task_tick::tick::checks_of(root, &d, "n", (&one, &[]), false, &env, section)
            .unwrap()
            .remove(0)
            .refusal
    };
    let got = asked(Section::HandIn);
    assert!(!got.contains("close-out is unrecorded"), "{got}");
    let tick = asked(Section::Owed);
    assert!(tick.contains("close-out is unrecorded"), "{tick}");
}

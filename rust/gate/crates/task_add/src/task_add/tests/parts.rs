// A task filed in its three parts: what each goes to, and which of the filing's questions read which.

use karo_gate_core::ci::fixtures::put;
use karo_records::features::task_view;

use super::own_file::{changed, file, read, refused, world, KIND, STANDALONE};

const LANE: [(&str, &str); 3] = [KIND, ("TASK_TYPE", "Lane"), ("TASK_SORT", "changed")];
// [`LANE`] for a draft that has its own.
const DRAFTED: [(&str, &str); 4] = [KIND, LANE[1], LANE[2], ("TASK_DESCRIPTION", "")];

// Would catch a description or details lost, put into the title, or read as a research box; and a time to wait for written where the title is not.
// Asserts TASK_IS_ITS_OWN_FILE.three_parts.
#[test]
fn a_task_s_title_description_and_details_go_each_to_its_own_place() {
    let (_dir, root) = world("parts-three");
    let parts = [
        (
            "TASK_DESCRIPTION",
            "it goes round twice,\nso a batch is late",
        ),
        ("TASK_DETAILS", "| a | 1 |\n    - [ ] look at rust/a\n"),
        ("TASK_NOT_BEFORE", "2099-01-01T05:00Z"),
    ];
    let env = [&KIND_ONLY[..], &parts[..]].concat();
    let (said, _) = file(&root, &[], "the lane goes round", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let task = read(&root, &format!("{STANDALONE}/S1.md"));
    assert_eq!(task.title, "the lane goes round");
    assert_eq!(
        task.description,
        "it goes round twice, so a batch is late (waits: 2099-01-01T05:00Z)"
    );
    let details = "**Details.**\n\n| a | 1 |\n- [ ] look at rust/a\n\n### S1 ";
    assert!(task.text.starts_with(details), "{}", task.text);
    let files = task_view::of_dir(&root.join(STANDALONE));
    assert_eq!(task_view::boxes(&files[0]), "");
    // the one line that every reader by words takes has both, and no details
    let line = task_view::line(&files[0]);
    let both = "[description] it goes round twice, so a batch is late (waits: 2099-01-01T05:00Z)";
    assert!(line.contains(both) && !line.contains("rust/a"), "{line}");
}

const KIND_ONLY: [(&str, &str); 1] = [KIND];

// Would catch a question passed by moving its words out of the title, or the GM's into the details; a line to run again that lost a part; and details whose lines were run together there.
// Asserts TASK_IS_ITS_OWN_FILE.three_parts, TASK_IS_ITS_OWN_FILE.speed_up_asked, TASK_IS_ITS_OWN_FILE.purpose_asked and BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_filing_s_questions_read_the_description_and_the_gm_s_words_in_the_details() {
    let (_dir, root) = world("parts-asked");
    let before = changed(&root);
    let with = |more: &[(&'static str, &'static str)]| [&LANE[..], more].concat();
    let slow = with(&[
        ("TASK_DESCRIPTION", "it takes 40 seconds"),
        ("TASK_DETAILS", "one\ntwo"),
    ]);
    for why in [
        "does it make something faster",
        "DESCRIPTION='it takes 40 seconds' DETAILS='one\ntwo'",
        "TITLE='the lane'",
    ] {
        refused(&root, &[], "the lane", &slow, why);
    }
    let his = with(&[
        ("TASK_DETAILS", "the GM, 2026-09-22: 'too big'"),
        ("TASK_PURPOSE", ""),
    ]);
    refused(&root, &[], "the lane", &his, "says what it is for");
    // a word of priority in his words there is seen as one in the title is, wrapped, on the next line or in a list as well
    for his in [
        "the GM, 2026-09-22: 'this is urgent'",
        "the GM, 2026-09-22: 'this\nis urgent'",
        "the GM, 2026-09-22:\n'this is urgent'",
        "The GM, 2026-09-22:\n\n- \"this is\n  urgent\"",
    ] {
        let urgent = with(&[("TASK_DETAILS", his), ("TASK_PRIORITY", "no")]);
        refused(
            &root,
            &[],
            "the lane",
            &urgent,
            "words it quotes hold `urgent`",
        );
    }
    let today = karo_gate_core::record::repo::utc_now();
    let lately = format!("one\nthe GM, {}: 'why is it so'", &today[..10]);
    let env = [
        &LANE[..],
        &[("TASK_DETAILS", &*lately), ("TASK_PRIORITY", "no")],
    ]
    .concat();
    refused(
        &root,
        &[],
        "the lane",
        &env,
        "holds what the GM called out on",
    );
    // a small mend is told by the title alone, which says what the task is
    let mend = with(&[("TASK_DESCRIPTION", "a typo in the doc line")]);
    assert_eq!(changed(&root), before);
    assert_eq!(file(&root, &[], "the lane", &mend).0.code, 0);
}

// Would catch a draft's own description left out of the questions or written twice.
// Asserts TASK_IS_ITS_OWN_FILE.three_parts.
#[test]
fn a_draft_s_header_may_give_the_description_and_only_one_is_taken() {
    let (_dir, root) = world("parts-draft");
    put(
        &root,
        "d.md",
        "---\ndescription: it takes 40 seconds\n---\n\n### {T} Approach\n",
    );
    let draft = ["--section", "d.md"];
    refused(&root, &draft, "the lane", &DRAFTED, "make something faster");
    let twice = [&LANE[..], &[("TASK_DESCRIPTION", "x")]].concat();
    refused(&root, &draft, "the lane", &twice, "give one");
    let no = [&DRAFTED[..], &[("TASK_SPEEDUP", "no: it is only its cost")]].concat();
    let (said, _) = file(&root, &draft, "the lane", &no);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let task = read(&root, &format!("{STANDALONE}/S1.md"));
    assert_eq!(task.description, "it takes 40 seconds");
    // a filing with no title is none, whatever else it gives
    assert_eq!(file(&root, &[], "", &twice).0.code, 2);
}

// Would catch a note under another task that loses what it was given beside its title.
// Asserts TASK_IS_ITS_OWN_FILE.three_parts.
#[test]
fn a_note_has_its_parts_on_its_one_line() {
    let (_dir, root) = world("parts-note");
    assert_eq!(file(&root, &[], "the host", &KIND_ONLY).0.code, 0);
    let env = super::env_of(&[
        KIND,
        ("TASK_FOLD_INTO", "S1"),
        ("TASK_DESCRIPTION", "why"),
        ("TASK_DETAILS", "one\ntwo"),
    ]);
    let answered = super::answered("the note", &env);
    let mut wrote = super::super::wrote::Wrote::default();
    let words = super::words(&["standalone"]);
    let said = super::super::cli_into(&words, &root, "the note", &answered, &mut wrote, true);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let text = read(&root, &format!("{STANDALONE}/S1.md")).text;
    assert!(
        text.contains("the note [description] why one two\n"),
        "{text}"
    );
}

// Would catch a title or a description out of form filed, one fault told only after another is mended, tags or a wait counted in a title's
// length, and a refusal that writes something.
// Asserts TASK_IS_ITS_OWN_FILE.form_refused.
#[test]
fn a_filing_out_of_form_is_refused_with_every_fault_at_once() {
    let (_dir, root) = world("parts-form");
    let before = changed(&root);
    let long = format!("the lane: {}", "goes round ".repeat(12));
    let none = DRAFTED;
    for why in [
        "characters, 120 at most",
        "the title holds a colon",
        "it has no description",
        "DESCRIPTION='<enough",
    ] {
        refused(&root, &[], &long, &none, why);
    }
    let words = "goes round ".repeat(80);
    let over = [&LANE[..], &[("TASK_DESCRIPTION", &*words)]].concat();
    refused(&root, &[], "the lane", &over, "characters, 800 at most");
    assert_eq!(changed(&root), before);
    // what a tool reads at a title's head is no part of it
    let title = format!(
        "[kind: mechanism/map] (waits: 2099-01-01T05:00Z) {}",
        "x".repeat(120)
    );
    let env = [LANE[1], LANE[2]];
    let (said, _) = file(&root, &[], &title, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let task = read(&root, &format!("{STANDALONE}/S1.md"));
    assert_eq!(task.title, "x".repeat(120));
    assert_eq!(task.description, "why (waits: 2099-01-01T05:00Z)");
}

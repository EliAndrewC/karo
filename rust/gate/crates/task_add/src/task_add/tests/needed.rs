// `make task-add NEEDED=`: whether the step a speed-up makes faster is needed at all, and until when, asked at its filing.

use karo_gate_core::ci::fixtures::put;

use super::super::needed::asked;
use super::super::speed_up::CLOSE_OUT;
use super::own_file::{changed, file, put_lists, refused, world, KIND};
use crate::tests::env_of;

const WHOLE: &str = "new ties are built unseen; until F532.T40";

// Would catch S2816 filed again: a faster check whose need another task was about to end, with nobody asked.
// Asserts TASK_IS_ITS_OWN_FILE.need_asked.
#[test]
fn a_speed_up_says_what_needs_the_step_and_until_when_and_it_stands_in_its_header() {
    let (_dir, root) = world("task-needed");
    put_lists(&root);
    let before = changed(&root);
    let of = |needed| {
        let (types, sort) = (("TASK_TYPE", "Check, Speed-up"), ("TASK_SORT", "changed"));
        [KIND, types, sort, ("TASK_NEEDED", needed)]
    };
    let title = "check split-ties reads each old text once";
    let whether = "whether what it makes faster is needed at all, and until when";
    refused(&root, &[], title, &of(""), whether);
    refused(&root, &[], title, &of(""), "NEEDED='<what goes wrong");
    let removal = "file its removal and not its speed-up";
    refused(&root, &[], title, &of("nothing; for good"), removal);
    assert_eq!(changed(&root), before);
    let (said, wrote) = file(&root, &[], title, &of(WHOLE));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let text = wrote.moved[0].after.clone().unwrap();
    assert!(text.contains(&format!("\nneeded: {WHOLE}\n")), "{text}");
}

// Would catch the header of a SECTION= file held to less than `NEEDED=` is, its field written twice or called misspelled.
// Asserts TASK_IS_ITS_OWN_FILE.need_asked.
#[test]
fn a_draft_s_own_need_is_held_to_the_same() {
    let (_dir, root) = world("task-needed-draft");
    put_lists(&root);
    put(&root, "bad.md", "---\nneeded: it is\n---\ntext\n");
    put(
        &root,
        "good.md",
        &format!("---\nneeded: {WHOLE}\n---\ntext\n"),
    );
    let env = [
        KIND,
        ("TASK_TYPE", "Check, Speed-up"),
        ("TASK_SORT", "changed"),
        ("TASK_NEEDED", ""),
    ];
    refused(&root, &["--section", "bad.md"], "t", &env, "NEEDED=");
    let good = ["--section", "good.md"];
    let both = [&env[..3], &[("TASK_NEEDED", WHOLE)]].concat();
    refused(&root, &good, "t", &both, "has its own `needed`: give one");
    let (said, wrote) = file(&root, &good, "t", &env);
    assert!(
        said.code == 0 && !said.stderr.contains("misspelled"),
        "{}",
        said.stderr
    );
    let text = wrote.moved[0].after.clone().unwrap();
    assert_eq!(text.matches("needed: new ties").count(), 1, "{text}");
}

// Would catch a map's work, work that is no speed-up or a program's filing refused for it, and half an answer taken for a whole one.
// Asserts TASK_IS_ITS_OWN_FILE.need_asked.
#[test]
fn only_a_filer_s_speed_up_of_a_step_is_asked_and_both_halves_are_owed() {
    let said = |types: &str, needed: &str, no: &str, need: bool| {
        let env = [("TASK_NEEDED", needed), ("TASK_SPEEDUP", no)];
        asked(types, None, (&env_of(&env), need))
    };
    let speed = "Lane, speed-up";
    assert!(said(speed, "", "", true).is_err());
    let not_asked = [
        ("Lane", "", true),
        ("Map, Speed-up", "", true),
        (speed, "", false),
        (speed, CLOSE_OUT, true),
    ];
    for (types, no, need) in not_asked {
        assert_eq!(said(types, "", no, need), Ok(String::new()), "{types}");
    }
    for needed in [
        WHOLE,
        "no one sees a red batch; for good",
        "nothing would catch a broken link; for good",
    ] {
        assert_eq!(said(speed, needed, "", true), Ok(needed.to_owned()));
    }
    for odd in [
        "new ties are built unseen",
        "new ties are built unseen; until",
        "new ties are built unseen; soon",
        "bad; for good",
        "ties [a tag] go unseen; for good",
    ] {
        assert!(said(speed, odd, "", true).is_err(), "{odd}");
    }
    for none in ["none", "Nothing would go wrong; until F1.T1"] {
        let why = said(speed, none, "", true).unwrap_err();
        assert!(why.contains("file its removal"), "{why}");
    }
    // the watchdog's own filing of a slow hook is a speed-up, and answers
    let hook = karo_lane_facts::watch_filing::Filing {
        hook: "a-hooks/part".to_owned(),
        ..Default::default()
    };
    let answers = hook.answers();
    let env: Vec<(&str, &str)> = answers.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let own = asked("Hook, Speed-up", None, (&env_of(&env), true));
    assert!(own.unwrap().contains("; until its rule goes"));
}

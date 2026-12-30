// A `(waits:` clause no tool can read is refused at its filing: filed, it would be read as no wait, and the task would start with
// what it waits on still open.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::super::waits::dated;
use super::env_of;
use super::own_file::{file, refused, world, KIND};
use super::{landed, quick_repo, words};

// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_waits_clause_no_tool_can_read_is_refused_with_the_forms_and_a_list_is_filed() {
    let (_dir, root) = quick_repo("task-add-waits");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 one\n- [ ] T02 two\n",
    );
    put(&root, "specs/open/features/9001-x/plan.md", "");
    landed(&root);
    let add = |title: &str| {
        let env = [("TASK_KIND", "local/tooling")];
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&env))
    };
    let tasks = || super::listed(&root);
    let r = add("(waits: T01 and then T02) the third");
    assert_eq!(r.code, 2, "{}{}", r.stdout, r.stderr);
    for said in [
        "task-add: refused, nothing written - ",
        "`(waits: T01 and then T02)`",
        "(waits: T1, T3-T5 land)",
    ] {
        assert!(r.stderr.contains(said), "{said}: {}", r.stderr);
    }
    assert!(!tasks().contains("the third"), "{}", tasks());
    let r = add("(waits: T01, T02 land) the third");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let filed =
        "- [ ] T03 [kind: local/tooling] [rule: none: a test's own task] (waits: T01, T02 land) the third\n";
    assert!(tasks().contains(filed), "{}", tasks());
}

// A wait until a UTC time ahead is filed as written; one past, or on a performance task, is refused with the forms.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_wait_until_a_time_is_filed_and_one_past_or_on_a_performance_task_is_refused() {
    let (_dir, root) = quick_repo("task-add-waits-time");
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 one\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    landed(&root);
    let env = [
        ("TASK_KIND", "local/tooling"),
        ("TASK_BENEFIT", "5 min/day, GUESS"),
    ];
    let add = |args: &[&str], title: &str| {
        super::super::cli_with(&words(args), &root, title, &env_of(&env))
    };
    let far = "(waits: 2999-01-01T00:00Z) the cap";
    for (args, title, why) in [
        (
            &["9001"][..],
            "(waits: 2026-01-01T00:00Z) the cap",
            "its wait until 2026-01-01T00:00:00Z is past",
        ),
        (
            &["9001", "--performance"][..],
            far,
            "a PERF=1 task's line waits on no time",
        ),
        (
            &["9001"][..],
            "[perf] (waits: 2999-01-01T00:00Z) the cap",
            "no tool reads `(waits: 2999-01-01T00:00Z)`",
        ),
    ] {
        let r = add(args, title);
        assert!(r.code == 2 && r.stderr.contains(why), "{}", r.stderr);
        assert!(r.stderr.contains("make pool-hold TASKS= UNTIL="));
    }
    // a speed filing is tagged [perf] as it is filed, its time then no form
    let speed = [
        ("TASK_KIND", "speed/tooling"),
        ("TASK_BENEFIT", "5 min/day, GUESS"),
        ("TASK_BLOCKING", "0"),
        ("TASK_LANDS_CODE", "the page's reader"),
        ("TASK_DOCS_MINUTES", "0"),
    ];
    let r = super::super::cli_kind_with(&words(&["9001"]), &root, far, &env_of(&speed));
    assert!(
        r.code == 2 && r.stderr.contains("no tool reads"),
        "{}",
        r.stderr
    );
    let filed = super::super::cli_with(
        &words(&["9001"]),
        &root,
        far,
        &env_of(&[("TASK_KIND", "local/tooling")]),
    );
    assert_eq!(filed.code, 0, "{}", filed.stderr);
    let tasks = super::listed(&root);
    let line = "- [ ] T02 [kind: local/tooling] [rule: none: a test's own task] the cap (waits: 2999-01-01T00:00Z)\n".to_string();
    assert!(tasks.contains(&line), "{tasks}");
}

// Would catch S2931 filed again: `this waits till 2027-01-01` in its title, no hold, and a builder sent to it the same day.
// Asserts POOL_TREES_KEPT_BUSY.day_held_at_filing.
#[test]
fn a_title_that_speaks_of_a_day_to_come_is_asked_for_its_time_which_holds_the_task() {
    let (_dir, root) = world("task-add-not-before");
    let of = |given| [KIND, ("TASK_NOT_BEFORE", given)];
    for (title, says) in [
        ("this waits till the look", "`waits till`"),
        ("a look, Not before the day's end", "`Not before`"),
        ("the rows of 2026-01-01, read on 2999-01-01", "`2999-01-01`"),
    ] {
        refused(&root, &[], title, &of(""), says);
        refused(
            &root,
            &[],
            title,
            &of(""),
            "NOT_BEFORE='<a UTC time, or no>'",
        );
        let no = env_of(&[("TASK_NOT_BEFORE", "no")]);
        assert_eq!(dated(title, &no, true).unwrap(), title);
        // a program has nobody to ask
        assert_eq!(dated(title, &env_of(&[]), false).unwrap(), title);
    }
    let day = "read on 2999-01-01";
    refused(
        &root,
        &[],
        day,
        &of("2999-01-01"),
        "NOT_BEFORE=2999-01-01 is no UTC time",
    );
    refused(&root, &[], day, &of("2026-01-01T00:00Z"), "is past");
    let twice = "(waits: T01 lands) x";
    let both = env_of(&[("TASK_NOT_BEFORE", "2999-01-01T05:00Z")]);
    assert!(dated(twice, &both, true)
        .unwrap_err()
        .stderr
        .contains("one alone is read"));
    // a past day, one that is none, and a time the title gives itself are asked nothing
    for own in [
        "since 2026-01-01, 2999-42-01",
        "(waits: 2999-01-01T05:00Z) x",
    ] {
        assert_eq!(dated(own, &env_of(&[]), true).unwrap(), own);
    }
    let (said, wrote) = file(&root, &[], day, &of("2999-01-01T05:00Z"));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let text = wrote.moved[0].after.clone().unwrap();
    let about = "why (waits: 2999-01-01T05:00Z)";
    let head = format!("\ntitle: {day}\ndescription: {about}\n");
    assert!(text.contains(&head), "{text}");
    let line = format!("{day} [description] {about}");
    assert!(karo_queue::builder_queue::readings::until_waits(&line).is_some());
}

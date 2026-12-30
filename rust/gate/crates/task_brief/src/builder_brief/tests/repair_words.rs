// The REPAIR line's words by the kind of repair, and what a fix-up's and a lint repair's blocks say.

use super::*;

// An integrate entry's REPAIR line says how the lane could not land it - its push, its carry - and its several changes stand one
// over the other, handed in as one commit.
#[test]
fn an_integrate_repair_s_line_names_its_push_or_its_carry() {
    // the tree is looked for in a described world, which holds none there
    let (_told, _) = world("brief-integrate-line");
    let r = Repair {
        id: "r5".to_owned(),
        kind: "integrate".to_owned(),
        batch: "9001-2".to_owned(),
        why: "push".to_owned(),
        attempt: "/l/9001-2-2.log".to_owned(),
        changes: vec!["a".repeat(40), "b".repeat(40)],
        ..Repair::default()
    };
    let said = super::super::repair_line(&r, std::path::Path::new("/nowhere"));
    let push = format!("REPAIR r5 (batch 9001-2, integrate: push failed twice): the lane ejected {} {}, applied in your tree uncommitted in order, one over the other, handed in as ONE commit - resolve what stands unmerged, `git add` it, make it green. Read first: the push's output /l/9001-2-2.log", "a".repeat(10), "b".repeat(10));
    assert_eq!(said, push);
    let carry = Repair {
        why: "carry".to_owned(),
        ..r
    };
    let said = super::super::repair_line(&carry, std::path::Path::new("/nowhere"));
    assert!(said.contains("(batch 9001-2, integrate: carry failed): "));
    assert!(said.ends_with("Read first: the carry's log /l/9001-2-2.log"));
    // a carried batch's red that names no unit, read from the gate's output
    let unnamed = Repair {
        why: "unnamed".to_owned(),
        ..carry
    };
    let said = super::super::repair_line(&unnamed, std::path::Path::new("/nowhere"));
    assert!(said.contains("(batch 9001-2, integrate: red in no unit): "));
    assert!(said.ends_with("Read first: the gate's output /l/9001-2-2.log"));
}

// A develop red's ONE repair names every change ejected for it, and its builder fixes the cause, not their code.
#[test]
fn a_develop_red_s_line_names_every_change_and_fixes_the_cause() {
    let r = Repair {
        id: "r6".to_owned(),
        kind: "fix".to_owned(),
        batch: "check-192".to_owned(),
        why: "develop".to_owned(),
        attempt: "/l/check-192.log".to_owned(),
        changes: vec!["a".repeat(40), "b".repeat(40)],
        ..Repair::default()
    };
    let said = super::super::repair_line(&r, std::path::Path::new("/nowhere"));
    let line = format!("REPAIR r6 (batch check-192, develop red): the lane ejected {} {}, applied in your tree uncommitted in order, one over the other, handed in as ONE commit - the same red stands on develop alone: fix ITS cause, none of their own code. Read first: the gate's output /l/check-192.log", "a".repeat(10), "b".repeat(10));
    assert_eq!(said, line);
}

// A tier red repair a later ejection joined is handed in task by task, as the runner's restart line says, so its REPAIR line does
// not say "ONE commit"; that of an entry with a single task, or of a landing batch's, does.
#[test]
fn a_joined_tier_repair_s_line_hands_in_each_task_on_its_own() {
    let r = Repair {
        id: "r661".to_owned(),
        kind: "fix".to_owned(),
        batch: "check-3400".to_owned(),
        why: "red".to_owned(),
        tasks: vec!["T01".to_owned(), "T02".to_owned()],
        attempt: "/l/check-3400.log".to_owned(),
        changes: vec!["a".repeat(40), "b".repeat(40)],
        ..Repair::default()
    };
    let said = super::super::repair_line(&r, std::path::Path::new("/nowhere"));
    let line = format!("REPAIR r661 (batch check-3400, red): the lane ejected {} {}, applied in your tree uncommitted in order, one over the other, each task handed in on its own, `make builder-done T=<that task>` (468 T202) - fix it on top. Mend small things its output names in these files too, with tests; file only what one pass cannot. Read first: the gate's output /l/check-3400.log", "a".repeat(10), "b".repeat(10));
    assert_eq!(said, line);
    // a single task's two changes, and a landing batch's two tasks, are one commit
    let one_task = Repair {
        tasks: vec!["T01".to_owned()],
        ..r.clone()
    };
    let landing = Repair {
        batch: "9001-1".to_owned(),
        ..r.clone()
    };
    let other_why = Repair {
        why: "review".to_owned(),
        ..r
    };
    for r in [one_task, landing, other_why] {
        let said = super::super::repair_line(&r, std::path::Path::new("/nowhere"));
        assert!(said.contains("handed in as ONE commit - "), "{said}");
    }
}

// A review finding that a stale task line alone answers is the fix-up's to restate, so its block says so.
#[test]
fn a_fix_up_may_restate_a_task_line_a_finding_names() {
    let restated = super::super::FIXUP_STOP.contains("may be restated to match the code. No plan");
    assert!(restated);
}

// A fix-up's block lets it make a small behavior fix a finding names, with its test, runs the lane's lint fix first, and has it say
// why of what one pass cannot fix rather than file it - the fix-up check carries that as a task.
#[test]
fn a_fix_up_fixes_small_findings_and_behavior_and_says_why_of_the_rest() {
    for said in [
        "lint first by `make lint-fix CRATE=`",
        "each review finding",
        "a small behavior fix too, with its test",
        "One pass cannot: say why in Decisions, file nothing",
    ] {
        let stop = super::super::FIXUP_STOP;
        assert!(stop.contains(said), "{said}: {stop}");
    }
    assert!(!super::super::FIXUP_STOP.contains("no behavior changed"));
}

// Lint is not the builder's, since time spent on it there slows every task: a brief's CHECKS line runs `make builder-checks`
// without lint, but for a lint-repair brief, whose REPAIR line names a lint red: there the lint is the job.
#[test]
fn only_a_lint_repair_s_checks_line_turns_lint_on() {
    let (dir, root) = world("brief-lint");
    let at = |repair: Option<&[&str]>| {
        let r = repair.map(|units| Repair {
            kind: "fix".to_owned(),
            units: units.iter().map(|&u| u.to_owned()).collect(),
            ..Repair::default()
        });
        super::super::block(
            &ask_of("T01"),
            ("9001", "9001-x"),
            &root.with_file_name("b1"),
            (&dir, &dir.join("h.md"), None),
            (r.as_ref(), "", false, &[]),
        )
    };
    for plain in [
        at(None),
        at(Some(&["rust/x/src/f1.rs cover-run"])),
        at(Some(&["rust/x test"])),
    ] {
        assert!(!plain.contains("BUILDER_LINT"), "{plain}");
        let off = plain.contains("first tier only: `make builder-checks CRATE=");
        assert!(off, "{plain}");
    }
    // Asserts GUARD_MESSAGE_TERSE.review_owed.
    // Catches a changed guard's suite, promotion's to run, asked of every builder again, and a red suite's repair not told to run it.
    let suite = "and `make guard-messages SUITE=<the red suite>`";
    assert!(!at(None).contains("guard-messages"));
    assert!(!at(Some(&["rust/x test"])).contains("guard-messages"));
    assert!(at(Some(&["rust/x test", "hooks g.sh"])).contains(suite));
    let linted = at(Some(&["rust/x lint"]));
    let on = linted.contains("first tier only: `BUILDER_LINT=1 make builder-checks CRATE=");
    assert!(on, "{linted}");
}

// The entry of a red batch of develop's own commits alone, held under `main` with its id its task, stands at `staging`'s tip, which
// holds those commits, nothing kept, and is lined from its gate's output.
#[test]
fn a_red_alone_batch_s_repair_is_lined_and_taken_at_staging() {
    let red = Repair {
        id: "r5".to_owned(),
        key: "main".to_owned(),
        tasks: vec!["r5".to_owned()],
        kind: "integrate".to_owned(),
        batch: "lane-48".to_owned(),
        why: "red".to_owned(),
        attempt: "/l/lane-48-1.log".to_owned(),
        units: vec!["rust/gate/crates/lane test".to_owned()],
        ..Repair::default()
    };
    assert_eq!(super::super::repair_line(&red, std::path::Path::new("/nowhere")), "REPAIR r5 (batch lane-48, integrate: develop's own commits, red alone): your tree stands at staging's tip, which holds them - fix it on top, green; your hand-in is ONE commit there. Read first: the gate's output /l/lane-48-1.log");
    assert_eq!(
        super::super::take(&ask_of("r5"), "main", Some(&red), true),
        words(&["take", "r5", "main", "at=refs/heads/staging"])
    );
}

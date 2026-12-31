// `make decide` and `make plan-delta`: what they refuse, dispatch and owe.

use super::*;

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held and PLAN_LINTED_BEFORE_REVIEW.task_line_held.
#[test]
fn the_decide_commands_and_the_guard_that_waits_for_them() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    task_files(&dir, "- [ ] T05 the bath\n- [ ] T06 the wells\n");
    plan_files(&dir, PLAN_TASKS);
    let decided = run(&root, &["decide", "375", "T05"]);
    assert!(
        decided
            .stdout
            .contains("MODE 4: PLAN REVIEW of one task's section"),
        "{}",
        decided.stderr
    );
    let manifest = decided
        .stdout
        .split("read ")
        .nth(1)
        .unwrap()
        .split(" and the files")
        .next()
        .unwrap()
        .to_owned();
    assert!(std::fs::read_to_string(manifest)
        .unwrap()
        .contains("TASK=T05"));
    assert_eq!(run(&root, &["decide", "375", "T99"]).code, 2);
    // the dispatch says which later edits void the verdict it asks for
    for said in [
        "decide: the verdict will stand for THIS text of the section.",
        "It is kept across whitespace, re-wrapping, case, punctuation and up to 3 words respelled, none holding a digit, and across a leftover unfilled `make task-add` stub, or an unfilled line of one, removed;",
        "any other edit of the section VOIDS it and owes another round.",
        "An edit while the review runs gets its record refused.",
    ] {
        assert!(decided.stderr.contains(said), "{said}: {}", decided.stderr);
    }
    // the GM's words on the task's own line, in no request.md, refuse it before any dispatch
    task_files(&dir, "- [ ] T05 the bath (the GM, 2026-11-26: 'the bath should stand where the well is')\n- [ ] T06 the wells\n");
    let unheld = run(&root, &["decide", "375", "T05"]);
    assert_eq!(unheld.code, 2, "{}", unheld.stdout);
    assert!(
        unheld.stderr.contains(
            "\n  tasks/F375.T05.md:3: T05's line: 'the bath should stand where the well is'"
        ),
        "{}",
        unheld.stderr
    );
    task_files(&dir, "- [ ] T05 the bath\n- [ ] T06 the wells\n");
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/open/features/375-x\"}",
    )
    .unwrap();
    let waits = run(&root, &["decided", &root.display().to_string()]);
    assert_eq!(waits.code, 1);
    assert!(waits.stdout.contains("T05: its plan section"));
    let sha = run(&root, &["section-sha", "375", "T05"])
        .stdout
        .trim()
        .to_owned();
    let src = write_json(
        &root,
        "v.json",
        &json!({"section_sha256": sha, "decisions": []}),
    );
    assert_eq!(
        run(
            &root,
            &["record-task", "375", "T05", &src, "--as", "spec-fidelity"]
        )
        .code,
        0
    );
    assert_eq!(
        run(&root, &["decided", &root.display().to_string()]).code,
        0
    );
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.other_holds and PLAN_LINTED_BEFORE_REVIEW.before_review.
// Asserts TASK_APPROACH_ANSWERED.answered_before_tick.
#[test]
fn decide_refuses_on_the_lint_and_on_the_checklist_before_any_review() {
    let root = repo();
    feature_at(
        &root,
        Some("## T05 x\n\nthe GM said \"not in the request at all\".\n"),
        None,
        "375-x",
    );
    let linted = run(&root, &["decide", "375", "T05"]);
    assert_eq!(linted.code, 2);
    assert!(linted.stderr.contains("decide: refused - 1 finding - "));
    assert!(linted.stderr.contains("(1) the section quotes the GM"));
    feature_at(&root, Some(PLAN_TASKS), None, "376-y");
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(
        root.join("docs/process/approach-checklist.md"),
        "## A. x\n\n1. one\n",
    )
    .unwrap();
    let asked = run(&root, &["decide", "376", "T05"]);
    assert_eq!(asked.code, 2);
    assert!(asked
        .stderr
        .contains("(1) T05 has no `### T05 Approach` block"));
}

// A section with findings of three kinds is refused once with all three, each with its plan.md line and its fix, so that its builder mends
// them in one round and not one a run.
// Asserts PLAN_LINTED_BEFORE_REVIEW.all_at_once.
#[test]
fn decide_reports_every_finding_of_the_section_in_one_run() {
    let root = repo();
    let plan = "# plan\n\n## T05 x\n\n- **Approach**: the check takes 48 s on a landing.\n\nAs the GM put it, \"not in the request at all\".\n\n### T05 Approach (checklist part A)\n\n4. **World.** The ratio is 7.\n6. **The exits.** Red: ruled through `make arbiter-ask`.\n";
    feature_at(&root, Some(plan), None, "375-x");
    let got = run(&root, &["decide", "375", "T05"]);
    assert_eq!(got.code, 2);
    let told = &got.stderr;
    assert_eq!(told.matches("decide: refused").count(), 1, "{told}");
    assert!(told.contains("3 findings"), "{told}");
    for (line, words, fix) in [
        (5, "takes 48 s", "a figure with a unit"),
        (
            7,
            "not in the request at all",
            "add the GM's words to request.md",
        ),
        (11, "The ratio is 7", "Approach item 4"),
    ] {
        let at = format!("plan.md:{line}");
        let all = [at.as_str(), words, fix].iter().all(|w| told.contains(w));
        assert!(all, "{told}");
    }
}

#[test]
fn a_wording_only_section_is_named_and_a_missing_request_writes_no_bundle() {
    let root = repo();
    feature_at(
        &root,
        Some("## T05 x\n\n### T05 Decisions\n\n**Wording only.** a comment.\n"),
        None,
        "375-x",
    );
    assert!(run(&root, &["decide", "375", "T05"])
        .stdout
        .contains("wording only - no plan review is owed"));
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "376-y");
    std::fs::remove_file(dir.join("request.md")).unwrap();
    let refused = run(&root, &["decide", "376", "T05"]);
    assert_eq!(refused.code, 1);
    assert!(refused.stderr.contains("request.md is missing"));
    let delta = run(&root, &["delta", "376"]);
    assert_eq!(delta.code, 1);
    assert!(delta.stderr.contains("request.md is missing"));
}

// Would catch a builder sent to run `make plan-delta` to be told that nothing more is owed, and another block owed a review left unsaid.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn decide_says_what_plan_delta_would_answer() {
    let root = repo();
    feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let decide = || run(&root, &["decide", "375", "T05"]);
    let told = decide().stderr;
    // the plan's own preamble is a block beside the section, not one of its own
    assert!(told.contains("decide: beside this section 2 block(s) are owed a review, which make plan-delta dispatches: preamble; "), "{told}");
    assert!(told.contains("T06 the wells") && !told.contains("T05 the bath"),);
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN_TASKS));
    let words = ["record", "375", &src, "--as", "spec-fidelity"];
    assert_eq!(run(&root, &words).code, 0);
    let told = decide().stderr;
    assert!(told.contains("make plan-delta would add nothing: do not run it"),);
}

// Would catch: a section whose review stands sent to another, which plan-delta says nobody owes; and one that owes a review told that it
// owes none - never reviewed, changed since, a block of it taken out, ruled BLOCKED.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn decide_dispatches_no_review_of_a_section_whose_verdict_stands() {
    let root = repo();
    let part = "### T05 The door\n\n- a door 3 ft wide by the tub (GUESS)\n\n";
    let plan = PLAN_TASKS.replace("## T06", &format!("{part}## T06"));
    let dir = feature_at(&root, Some(&plan), None, "375-x");
    let asked = |plan: &str| {
        std::fs::write(dir.join("plan.md"), plan).unwrap();
        let said = run(&root, &["decide", "375", "T05"]);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let sent = said.stdout.contains("MODE 4: PLAN REVIEW");
        // the one or the other, and what voids a verdict told only to who asks for one
        assert_eq!(sent, !said.stdout.contains("T05's section stands"));
        assert_eq!(
            sent,
            said.stderr
                .contains("any other edit of the section VOIDS it")
        );
        sent
    };
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &plan));
    let words = ["record", "375", &src, "--as", "spec-fidelity"];
    assert!(asked(&plan), "never reviewed");
    assert_eq!(run(&root, &words).code, 0);
    assert!(!asked(&plan));
    // another task's block changed is none of this section's
    let elsewhere = plan.replace("a well by the kitchen", "two wells by the stable gate");
    assert!(!asked(&elsewhere));
    assert!(asked(&plan.replace("10 x 8 ft", "20 x 9 ft")));
    assert!(asked(&plan.replace(part, "")), "a block taken out");
    let src = json!({"decisions": [narrow_bad()], "plan_sha256": digest(plan.as_bytes())});
    let src = write_json(&root, "b.json", &src);
    std::fs::write(dir.join("plan.md"), &plan).unwrap();
    let words = ["record", "375", &src, "--as", "spec-fidelity"];
    assert_eq!(run(&root, &words).code, 0);
    assert!(asked(&plan), "ruled BLOCKED");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged and PLAN_LINTED_BEFORE_REVIEW.before_review.
// Asserts TASK_APPROACH_ANSWERED.stamp_not_ahead.
#[test]
fn the_delta_owes_changed_blocks_and_says_when_none_is() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let owed = run(&root, &["delta", "375"]);
    assert!(
        owed.stdout
            .contains("changed block(s) of feature 375-x's plan"),
        "{}",
        owed.stderr
    );
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN_TASKS));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    assert!(run(&root, &["delta", "375"])
        .stdout
        .contains("no block of 375-x's plan is owed"));
    plan_files(
        &dir,
        PLAN_TASKS.replace("**D1 - a decision.**", "(observed 2099-01-01T00:00Z)"),
    );
    assert_eq!(run(&root, &["delta", "375"]).code, 0);
    plan_files(
        &dir,
        format!("{PLAN_TASKS}\n### T07 part B (2099-01-01T00:00Z)\n\nx\n"),
    );
    let ahead = run(&root, &["delta", "375"]);
    assert_eq!(ahead.code, 1);
    assert!(ahead.stderr.contains("stamped after the clock"));
    plan_files(
        &dir,
        format!("{PLAN_TASKS}\n## T07 x\n\nthe GM said \"words nobody said\".\n"),
    );
    let linted = run(&root, &["delta", "375"]);
    assert_eq!(linted.code, 1);
    assert!(linted.stderr.contains("refused, no bundle written"));
    assert_eq!(run(&root, &["delta", "999"]).code, 2);
    let blocked = write_json(
        &root,
        "x.json",
        &json!({"blocks": {"## T07 x": super::super::sections::block_digest("## T07 x\n")}, "decisions": []}),
    );
    plan_files(&dir, format!("{PLAN_TASKS}\n## T07 x\n"));
    let bad = current(
        &[narrow_bad()],
        "BLOCKED",
        &format!("{PLAN_TASKS}\n## T07 x\n"),
    );
    let src = write_json(&root, "w.json", &bad);
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    assert!(run(&root, &["delta", "375"]).stdout.contains("MODE 4"));
    assert!(blocked.ends_with("x.json"));
}

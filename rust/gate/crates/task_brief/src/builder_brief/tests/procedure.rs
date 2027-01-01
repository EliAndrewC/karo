// The brief of a task whose line carries `[procedure: <name>]` carries that procedure in place of the default's opening steps (its plan
// section, `make decide` and plan review), and a tag or a file it cannot read is refused before the tree is taken; a default task's
// block holds nothing of it.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::{env, past, pool_of, real_length, run, words, world, HAND_IN};

// A procedure file, its three parts, its `replaces:` line and the close-out's recorder, cut to a step each.
const CONV: &str = "# The conv procedure\n\nPreamble.\n\n## Opening check\n\nreplaces: plan review\n\n- One subject.\n- Each path of files=.\n  - Pitfall: a wider scope.\n- The form read.\n\n## Working checklist\n\n- Source notes.\n  - Pitfall: rereading.\n- Cheap checks first.\n  - Pitfall: a slow red.\n- Reasons sourced.\n  - Pitfall: memory.\n\nThe builder hands in.\n\n## Close-out\n\n- The form.\n- The quiz.\n- The triage.\n- The record, by make procedure-close.\n";

const TASKS: &str = "# Tasks\n\n- [ ] T01 the reader misreads a quoted path\n- [ ] T20 [procedure: conv] bring the first page over\n- [ ] T25 [procedure: research] research the roads\n- [ ] T26 [procedure: conv] bring the next page over\n- [ ] T29 [procedure: Bad Name] a tag naming no procedure\n- [ ] T30 [procedure: no-such-kind] a tag naming neither a file nor a listed kind\n";

// The world's 9001 with the procedure and the tasks that name it.
fn filed(root: &Path) {
    put(root, "docs/process/procedures/conv.md", CONV);
    task_files(&root.join("specs/open/features/9001-x"), TASKS);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the tasks filed"]);
    karo_gate_task_tree::world::develops(root);
}

// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn a_tagged_task_s_brief_carries_its_procedure_and_a_default_task_s_is_unchanged() {
    // Asserts TESTS_WRITTEN_WITH_CODE.run_with_the_code.
    // Asserts TESTS_WRITTEN_WITH_CODE.unseen_fault_shown_first.
    let (dir, root) = world("brief-procedure");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 2;
    filed(&root);
    let said = past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let out = &said.stdout;
    assert!(out.contains("\nPROCEDURE conv (docs/process/procedures/conv.md, read it whole first; it replaces the plan review): its Opening check (3 items) is your first step; its Working checklist (3 steps, each with its pitfall) is your SHAPE; its Close-out (4 steps) is the session's, after your hand-in.\n"), "{out}");
    assert!(out.contains("\nSTOP POINT (fix, procedure conv): its Working checklist, then hand in; the close-out is the session's - no plan section, `make decide`, plan review or claims step.\n"), "{out}");
    assert!(out.contains("HAND IN last, the checks clean, your one commit: `make builder-done T=T20 F=9001 MSG=\"<subject>\"` [GUARD=\"<why>\"]."), "{out}");
    for gone in [
        "make plan-section",
        "make decide`, the plan review",
        "plan-delta",
        "review CLEAR",
        "SHAPE: ",
    ] {
        assert!(!out.contains(gone), "{gone}: {out}");
    }
    let n = real_length(out, &dir);
    assert!(n < 2000, "{n}");
    // the default: its plan-section, `make decide` and plan-review lines and its own STOP POINT, and none of a procedure's text
    let plain = past(&words(&["T01", "9001", "fix"]), &root, &e, "");
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    let out = &plain.stdout;
    assert!(
        out.contains("Read plan sections by `make plan-section T=T01` only"),
        "{out}"
    );
    assert!(out.contains("STOP POINT (fix): the approach known, the plan section, `make decide`, the plan review it dispatches (no `make plan-delta`); beside it, the work as SHAPE says - its tests run with the code, first only for a bug you have not seen happen. Small change: fix.md. No claims step"), "{out}");
    assert!(out.contains(HAND_IN), "{out}");
    // (the fixture's own path names "procedure")
    assert!(
        !out.contains("PROCEDURE") && !out.contains("Working checklist"),
        "{out}"
    );
}

// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
// Asserts PROCEDURE_BY_TASK_KIND.one_procedure_a_brief.
// Asserts PROCEDURE_BY_TASK_KIND.close_out_replaces_review.
#[test]
fn a_tag_with_no_file_runs_the_default_and_a_mixed_bundle_or_another_kind_is_refused() {
    let (dir, root) = world("brief-procedure-kinds");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    let research = past(&words(&["T25", "9001", "fix"]), &root, &e, "");
    assert_eq!(research.code, 0, "{}", research.stderr);
    assert!(research.stderr.contains("builder-brief: 9001 T25's [procedure: research] has no docs/process/procedures/research.md: it runs the default\n"), "{}", research.stderr);
    assert!(
        research
            .stdout
            .contains("Read plan sections by `make plan-section T=T25` only"),
        "{}",
        research.stdout
    );
    let mixed = past(&words(&["T20,T01", "9001", "fix"]), &root, &e, "");
    assert_eq!(mixed.code, 2, "{}", mixed.stdout);
    assert!(mixed.stderr.starts_with("builder-brief: refused - 9001 T20,T01 mixes procedures (T20 conv, T01 the default): a bundle runs one; brief each alone\n"), "{}", mixed.stderr);
    let led = past(&words(&["T01,T20", "9001", "fix"]), &root, &e, "");
    assert!(
        led.stderr.starts_with(
            "builder-brief: refused - 9001 T01,T20 mixes procedures (T01 the default, T20 conv): "
        ),
        "{}",
        led.stderr
    );
    let half = past(&words(&["T20", "9001", "build-half"]), &root, &e, "");
    assert_eq!(half.code, 2, "{}", half.stdout);
    assert!(half.stderr.starts_with("builder-brief: refused - 9001 T20 runs procedure conv, which replaces the plan review: brief it KIND=fix\n  make builder-brief T=T20 F=9001 KIND=fix\n"), "{}", half.stderr);
    // each is one no time clears, told by its first line
    for r in [&mixed, &half] {
        let first = r.stderr.lines().next().unwrap();
        assert!(karo_lane_facts::builder_brief::stands(first), "{first}");
    }
    // a procedure file missing one of its three parts is refused by the shared reader, naming its headings
    put(
        &root,
        "docs/process/procedures/conv.md",
        "# x\n\n## Opening check\n\n- a\n\n## Close-out\n\n- b\n",
    );
    let broken = past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    assert_eq!(broken.code, 2, "{}", broken.stdout);
    assert!(broken.stderr.starts_with("builder-brief: refused - docs/process/procedures/conv.md: its `## ` headings are Opening check, Close-out, not the three parts in order: Opening check, Working checklist, Close-out\n"), "{}", broken.stderr);
    // only T25, briefed on the default, holds a tree
    let held: Vec<Vec<String>> = pool_of(&root).into_iter().map(|t| t.tasks).collect();
    assert_eq!(held, vec![vec!["T25".to_owned()]]);
    // a procedure naming no replacing close-out keeps the plan review: its line beside the default's
    put(&root, "docs/process/procedures/research.md", "# r\n\n## Opening check\n\nreplaces: nothing\n\n- the question\n\n## Working checklist\n\n- a pass\n- a note\n\n## Close-out\n\n- the checks\n");
    let kept = past(&words(&["T25", "9001", "fix"]), &root, &e, "");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(kept.stdout.contains("Read plan sections by `make plan-section T=T25` only.\nPROCEDURE research (docs/process/procedures/research.md, read it whole first): it keeps the plan review as its opening check; its Working checklist (2 steps) is yours; its Close-out (1 step) is the session's.\n"), "{}", kept.stdout);
    assert!(
        kept.stdout
            .contains("the approach known, the plan section, `make decide`, the plan review"),
        "{}",
        kept.stdout
    );
    drop(dir);
}

// Where the clone has `staging` the procedure is read where the task's line is, on `staging`.
// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn at_staged_the_procedure_is_read_on_staging() {
    let (dir, root) = world("brief-procedure-staged");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 2;
    e.staged = true;
    filed(&root);
    git(&root, &["update-ref", *super::super::STAGING, "HEAD"]);
    git(&root, &["rm", "-rq", "docs/process"]);
    git(&root, &["commit", "-qm", "the clone's own files lack it"]);
    let said = past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("\nPROCEDURE conv ("),
        "{}",
        said.stdout
    );
    drop(dir);
}

// A lane repair's brief of a tagged task carries the procedure as its first brief does.
// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn a_repair_of_a_procedure_task_carries_its_procedure() {
    let (dir, root) = world("brief-procedure-repair");
    let mut e = env(&dir);
    e.cap = 3;
    filed(&root);
    put(
        &super::common_of(&root),
        "karo-lane/repairs.jsonl",
        "{\"repair\": \"r5\", \"feature\": \"9001-x\", \"tasks\": [\"T20\"], \"kind\": \"fix\", \"batch\": \"9001-0\", \"why\": \"red\", \"units\": [], \"attempt\": \"/l/a.log\"}\n",
    );
    put(
        &super::common_of(&root),
        "karo-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-11-30T06:40:00Z\", \"event\": \"eject\", \"batch\": \"9001-0\", \"change\": \"{}\", \"repair\": \"r5\"}}\n", "1".repeat(40)),
    );
    let said = run(
        &words(&["T20", "9001", "fix", "", "", "", "", "", "r5"]),
        &root,
        &e,
        "",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    for carried in ["\nPROCEDURE conv (", "\nSTOP POINT (fix, procedure conv): "] {
        assert!(said.stdout.contains(carried), "{}", said.stdout);
    }
    assert!(
        !said.stdout.contains("make plan-section"),
        "{}",
        said.stdout
    );
    let n = real_length(&said.stdout, &dir);
    assert!(n < 2000, "{n}");
    drop(dir);
}

// A batch's fix-up whose tasks run a procedure names it and its tasks, under the block's cap; a task of another feature with no
// spec here and one whose tag has no file add nothing.
// Asserts PROCEDURE_BY_TASK_KIND.opening_check_first.
#[test]
fn a_fix_up_of_a_batch_holding_a_procedure_task_names_its_procedure() {
    let (dir, root) = world("brief-procedure-fixup");
    let e = env(&dir);
    filed(&root);
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let base = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "as carried"],
    );
    let at = "refs/karo/batch/9001-1";
    git(&root, &["update-ref", at, &base]);
    let common = super::common_of(&root);
    put(
        &common,
        "karo-lane/repairs.jsonl",
        "{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"9001:T20\", \"9001:T25\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"9001-1\", \"why\": \"fixup\", \"units\": [\"rust/x lint\"], \"attempt\": \"/l/9001-1-1.log\"}\n",
    );
    put(
        &common,
        "karo-lane/lane.jsonl",
        &format!("{{\"event\": \"batch\", \"batch\": \"9001-1\", \"changes\": [\"aaa\"]}}\n{{\"event\": \"fixup\", \"batch\": \"9001-1\", \"n\": 1, \"repair\": \"r1\", \"base\": \"{base}\", \"ref\": \"{at}\", \"carried\": [\"aaa\"]}}\n"),
    );
    let tasks = "9001:T20,9001:T25";
    let a = [tasks, "9001", "fixup", "", "", "rust/x", "", "", "r1"];
    let r = past(&words(&a), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("\nPROCEDURE conv: 9001:T20.\n"),
        "{}",
        r.stdout
    );
    assert!(!r.stdout.contains("PROCEDURE research"), "{}", r.stdout);
    let n = real_length(&r.stdout, &dir);
    assert!(n < 2000, "{n}");
    // a task of another feature with no spec here, and an untagged one, add nothing
    let none =
        super::super::procedure::fixup_line(&root, false, "9001", &words(&["9002:T07", "T01"]));
    assert_eq!(none, "");
    // two tasks running one procedure share its one line, in the batch's order
    let both = super::super::procedure::fixup_line(
        &root,
        false,
        "9001",
        &words(&["T26", "9001:T20", "T25"]),
    );
    assert_eq!(both, "PROCEDURE conv: T26,9001:T20.\n");
    drop(dir);
}

// The brief reads the tag and the file by `karo_records::procedure`, the one reader `make task-add` and `make quick` read them by,
// so a tag not written as a name, a name with neither a file nor a place among the listed kinds, and a file `make quick` refuses
// (here, no `replaces:` line) are refused at the brief, before any tree is taken, and never run as the default.
// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn the_brief_reads_the_tag_and_the_file_by_the_shared_reader() {
    let (dir, root) = world("brief-procedure-shared");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    let ask = |t: &str| past(&words(&[t, "9001", "fix"]), &root, &e, "");
    let bad = ask("T29");
    assert_eq!((bad.code, bad.stdout.as_str()), (2, ""), "{}", bad.stderr);
    assert!(bad.stderr.starts_with("builder-brief: refused - 9001 T29's procedure tag: `Bad Name` is no procedure name (lowercase letters, digits and hyphens): re-file it naming a procedure, or without the tag to run the default\n"), "{}", bad.stderr);
    let unknown = ask("T30");
    assert_eq!(
        (unknown.code, unknown.stdout.as_str()),
        (2, ""),
        "{}",
        unknown.stderr
    );
    assert!(unknown.stderr.starts_with("builder-brief: refused - 9001 T30's procedure tag: `no-such-kind` has no procedure file (docs/process/procedures/no-such-kind.md) and is none of the kinds that run the default until theirs is written (research, implementation, tooling, documentation): re-file it naming a procedure, or without the tag to run the default\n"), "{}", unknown.stderr);
    put(&root, "docs/process/procedures/research.md", "# r\n\n## Opening check\n\n- the question\n\n## Working checklist\n\n- a pass\n\n## Close-out\n\n- the checks\n");
    let unsaid = ask("T25");
    assert_eq!(
        (unsaid.code, unsaid.stdout.as_str()),
        (2, ""),
        "{}",
        unsaid.stderr
    );
    assert!(unsaid.stderr.starts_with("builder-brief: refused - docs/process/procedures/research.md: no `replaces:` line under `## Opening check`: write `replaces: plan review` or `replaces: nothing`\n"), "{}", unsaid.stderr);
    assert!(pool_of(&root).is_empty());
    drop(dir);
}

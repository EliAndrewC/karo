// `make task-add PROCEDURE=<name>` writes `[procedure: <name>]` after the line's leading tags, its kind tag among them. It accepts
// a name with a procedure file, or one on the list of known kinds with no file yet, and refuses one that is neither.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::env_of;
use super::{landed, quick_repo, words};

// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn procedure_is_written_beside_the_kind_and_a_name_with_neither_file_nor_list_is_refused() {
    let (_dir, root) = quick_repo("task-add-procedure");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    put(
        &root,
        "docs/process/procedures/conversion.md",
        "## Opening check\n\nreplaces: nothing\n\n- a\n\n## Working checklist\n\n- b\n  - Pitfall: c\n\n## Close-out\n\n- d\n",
    );
    landed(&root);
    let add = |title: &str, env: &[(&str, &str)]| {
        super::cli_no_priority(&words(&["9001"]), &root, title, &env_of(env))
    };
    let tasks = || super::listed(&root);
    // neither a file nor the list: refused, nothing written, both named
    let r = add(
        "the gate refuses",
        &[
            ("TASK_KIND", "local/tooling"),
            ("TASK_PROCEDURE", "convert"),
        ],
    );
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr.contains("- PROCEDURE=: `convert` has no procedure file (docs/process/procedures/convert.md) and is none of the kinds"),
        "{}",
        r.stderr
    );
    assert!(!tasks().contains("T02"), "{}", tasks());
    // given beside a title carrying its own tag: refused, one asked for
    let r = add(
        "[procedure: tooling] x",
        &[
            ("TASK_KIND", "local/tooling"),
            ("TASK_PROCEDURE", "tooling"),
        ],
    );
    assert_eq!(r.code, 2);
    assert!(
        r.stderr
            .contains("PROCEDURE= given, and the title carries its own [procedure: ...]: give one"),
        "{}",
        r.stderr
    );
    // a title's own tag naming neither: refused too
    let r = add("[procedure: convert] x", &[("TASK_KIND", "local/tooling")]);
    assert_eq!(r.code, 2);
    assert!(
        r.stderr
            .contains("the title's procedure tag: `convert` has no procedure file"),
        "{}",
        r.stderr
    );
    // a name with a file: written after the kind tag
    let r = add(
        "[bugfix] the gate refuses",
        &[
            ("TASK_KIND", "local/tooling"),
            ("TASK_PROCEDURE", "conversion"),
            ("TASK_BUGFIX", "theoretical"),
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains(
            "- [ ] T02 [bugfix] [severity: theoretical] [kind: local/tooling] [procedure: conversion] [rule: none: a test's own task] the gate refuses\n"
        ),
        "{}",
        tasks()
    );
    // a name on the list with no file: written, its task running the default
    let r = add(
        "a research task",
        &[
            ("TASK_KIND", "docs/map"),
            ("TASK_PROCEDURE", "research"),
            ("TASK_FIGURES", "none asked"),
            ("TASK_POPULATION", "one page"),
            ("TASK_BEFORE", "nothing waits"),
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains("- [ ] T03 [kind: docs/map] [procedure: research] a research task\n"),
        "{}",
        tasks()
    );
}

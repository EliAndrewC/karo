// A task filed into a feature its spec's Status closes (Done, Superseded by, Withdrawn) is refused, nothing
// written, its successors named: `make builder-next` neither offers nor names a box in a closed feature, so one kept there would
// sit open unseen.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use std::fmt::Write as _;

use super::asks::{by_hand, laid, last, ANSWERS};
use super::env_of;
use super::own_file::changed;
use super::{landed, quick_repo, words};

// A feature 9001 whose tasks.md holds `n` boxes T01.. (every other one ticked) and whose spec reads `spec`, committed.
fn feature_of(
    tag: &str,
    n: usize,
    spec: &str,
) -> (karo_gate_task_tree::told::Told, std::path::PathBuf) {
    let (dir, root) = quick_repo(tag);
    let mut boxes = String::new();
    for i in 1..=n {
        let mark = if i % 2 == 0 { "x" } else { " " };
        let _ = writeln!(boxes, "- [{mark}] T{i:02} task {i}");
    }
    task_files(&root.join("specs/open/features/9001-x"), &boxes);
    put(&root, "specs/open/features/9001-x/plan.md", "");
    put(&root, "specs/open/features/9001-x/spec.md", spec);
    landed(&root);
    (dir, root)
}

fn add(root: &std::path::Path, title: &str) -> crate::Reply {
    super::super::cli_with(&words(&["9001"]), root, title, &env_of(&[]))
}

// Asserts FEATURE_TASK_CAP.closed_takes_none.
#[test]
fn a_task_filed_into_a_closed_feature_is_refused_its_successors_named() {
    let (_dir, root) = quick_repo("task-add-closed");
    task_files(&root.join("specs/open/features/9001-x"), "# Tasks\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Done 2026-12-04 - every task ticked or moved\n**Successors**: 9002\n",
    );
    landed(&root);
    let add = |title: &str| super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&[]));
    let said = add("a late finding");
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert_eq!(super::told(&said), "task-add: refused, nothing written - 9001-x's spec Status closes it (Done 2026-12-04 - every task ticked or moved): a Closed feature takes no task (489 FR-010). File it in a successor its spec's **Successors**: line names - 9002 - `make task-add F=9002` (the last one whose spec is not Closed, 489 D1)\n");
    let tasks = super::listed(&root);
    assert_eq!(tasks, "# Tasks\n");
    // none named: one claimed and recorded first
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Superseded by 9002\n",
    );
    let said = add("a late finding");
    assert!(super::told(&said).ends_with("(489 FR-010). Its spec names no **Successors**:, so claim one first (`make claim SLUG=<slug>`), record it on that line by a spec amendment and file there\n"), "{}", said.stderr);
    // an open feature's filing is kept and says nothing of it
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open - reopened for T02\n",
    );
    let said = add("another");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("closes it"), "{}", said.stdout);
}

// Would catch a feature whose folder stands among the closed ones asked for a TYPE= it cannot use, in place of being refused.
// Asserts FEATURE_TASK_CAP.closed_takes_none.
// SLOW: a whole filing in a repository
#[test]
fn a_feature_in_the_closed_folder_is_refused_with_no_type_asked() {
    let (_dir, root) = quick_repo("task-add-closed-folder");
    let d = "specs/closed/features/9004-w";
    put(&root, &format!("{d}/plan.md"), "");
    put(&root, &format!("{d}/spec.md"), "# W\n\n**Status**: Done\n");
    landed(&root);
    let env = env_of(&[("TASK_TYPE", "")]);
    let said = super::super::cli_with(&words(&["9004"]), &root, "a late finding", &env);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let why = super::told(&said);
    assert!(why.contains("9004-w's spec Status closes it"), "{why}");
    assert!(!why.contains("TYPE="), "{why}");
}

// Would catch a cap on how many tasks a feature holds: one of 99 files its 100th, one of 120 its 121st.
// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn an_open_feature_files_however_many_tasks_it_holds() {
    for (held, id) in [(99, "T100"), (120, "T121")] {
        let (_dir, root) = feature_of("task-add-many", held, "# X\n\n**Status**: Open\n");
        let said = add(&root, "one more");
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert!(super::listed(&root).contains(&format!("- [ ] {id} one more\n")));
    }
}

// Asserts FEATURE_TASK_CAP.closed_takes_none.
#[test]
fn a_closed_successor_is_passed_over_for_the_last_open_one() {
    let (_dir, root) = feature_of(
        "task-add-closed-succ",
        1,
        "# X\n\n**Status**: Done 2026-12-04\n**Successors**: 9002, 9003\n",
    );
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n",
    );
    put(
        &root,
        "specs/open/features/9003-z/spec.md",
        "# Z\n\n**Status**: Done 2026-12-17\n",
    );
    let said = add(&root, "a late finding");
    assert!(super::told(&said).ends_with(" - 9002, 9003 - `make task-add F=9002` (the last one whose spec is not Closed, 489 D1)\n"), "{}", said.stderr);
    // every successor closed: the line named, no command
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Withdrawn\n",
    );
    let said = add(&root, "a late finding");
    assert!(super::told(&said).ends_with(" - 9002, 9003 - every one of them Closed: claim a further successor (`make claim SLUG=<slug>`) and record it on that line by a spec amendment (489 D3)\n"), "{}", said.stderr);
}

// Would catch: a feature that takes no task leaving its filer with no command to run, one that loses a word given, and one refused in its
// turn for the bare wait of its title.
// Asserts FEATURE_TASK_CAP.standalone_named.
#[test]
fn a_feature_that_takes_no_task_prints_the_standalone_filing_and_it_files() {
    let (_dir, root) = laid("asks-closed");
    let spec = "# Z\n\n**Status**: Done 2026-12-17\n";
    put(&root, "specs/open/features/9003-z/spec.md", spec);
    task_files(
        &root.join("specs/open/features/9003-z"),
        "- [ ] T07 seven\n",
    );
    landed(&root);
    let before = changed(&root);
    let title = "(waits: T07 lands) mend the hook's refusal";
    let env = [
        &ANSWERS[..],
        &[
            ("TASK_WAITS", "F9002.T01"),
            ("TASK_BUGFIX", "minor 2026-12-01"),
        ],
    ]
    .concat();
    let said = by_hand(&root, &["9003", "--bugfix"], title, &env);
    assert_eq!(said.code, 2);
    let whole = "make task-add FORM='file' KIND='local/tooling' PRIORITY='no' BLOCKING='0' BUGFIX='minor 2026-12-01' RESEARCH='rendering' LANDS_CODE='the hook'\\''s code' DOCS_MINUTES='0' TYPE='Hook' SORT='changed' SPEEDUP='no: it tells what a fault cost' RULE='none: a test'\\''s own task' BENEFIT='no: it tells what a fault cost' DESCRIPTION='why' WAITS='F9003.T07 F9002.T01' ORIGIN='new' TITLE='mend the hook'\\''s refusal'";
    assert_eq!(last(&said), whole);
    let tail = format!("Or file it as a standalone task:\n{whole}\n");
    assert!(said.stderr.contains("a Closed feature takes no task"));
    assert!(said.stderr.contains("claim one first") && said.stderr.ends_with(&tail));
    // with no wait in its title the title and WAITS= stand as given
    let plain = by_hand(&root, &["9003"], "mend a hook", &env);
    assert!(last(&plain).ends_with(" WAITS='F9002.T01' ORIGIN='new' TITLE='mend a hook'"));
    assert_eq!(changed(&root), before);
    // the line as it was printed, run
    let waits = [
        ("TASK_WAITS", "F9003.T07 F9002.T01"),
        ("TASK_BUGFIX", "minor 2026-12-01"),
    ];
    let env = [&ANSWERS[..], &waits].concat();
    let title = "mend the hook's refusal";
    let filed = by_hand(&root, &["--form", "file", "--bugfix"], title, &env);
    assert_eq!(filed.code, 0, "{}", filed.stderr);
    assert!(filed.stdout.starts_with("task-add: S"), "{}", filed.stdout);
}

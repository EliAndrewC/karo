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

// A conversion's close-out is filed in its feature, or, where that is Closed, in the last successor that is open, and once only; with none
// open it is refused, nothing written, the claim of a successor named.
// Asserts FEATURE_TASK_CAP.closed_takes_none.
#[test]
fn a_close_out_is_filed_in_its_feature_or_in_the_last_open_successor() {
    let spec = "# X\n\n**Status**: Open\n**Successors**: 9002, 9003\n";
    let file = |root: &std::path::Path| {
        let of = ("9001", "T01", "X_Y");
        let utc = "2026-12-22T06:00:00Z";
        let d = root.join("specs/open/features/9001-x");
        super::super::close_out::filed((root, &d), of, utc, &env_of(&[]))
    };
    let (_dir, root) = feature_of("close-out-room", 120, spec);
    let own = file(&root).unwrap().0;
    assert_eq!(own, ("9001".to_owned(), "T121".to_owned()));

    let (_dir, root) = feature_of(
        "close-out-closed",
        1,
        &spec.replace("Open", "Done 2026-12-04"),
    );
    let before = super::listed(&root);
    let why = file(&root).unwrap_err();
    assert!(why.starts_with("the close-out of 9001 T01 has nowhere to be filed - task-add: refused, nothing written"), "{why}");
    put(&root, "specs/open/features/9002-y/spec.md", "# Y\n");
    task_files(&root.join("specs/open/features/9002-y"), "- [ ] T01 one\n");
    put(
        &root,
        "specs/open/features/9003-z/spec.md",
        "# Z\n\n**Status**: Withdrawn\n",
    );
    put(&root, "specs/open/features/9003-z/tasks.md", "");
    let (own, said) = file(&root).unwrap();
    assert_eq!(own, ("9002".to_owned(), "T02".to_owned()));
    let task = std::fs::read_to_string(root.join("specs/open/features/9002-y/tasks/F9002.T02.md"))
        .unwrap();
    let fields = "kind: docs/tooling\nprocedure: close-out\nresearch: rendering\n";
    let whole = task.contains(fields) && task.contains("title: the close-out of 9001 T01, ");
    assert!(whole, "{task}");
    assert!(
        said.contains("9002 T02 filed, the close-out of 9001 T01"),
        "{said}"
    );
    assert_eq!(file(&root).unwrap(), (own, String::new()));
    assert_eq!(super::listed(&root), before);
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
    let whole = "make task-add FORM='file' KIND='local/tooling' PRIORITY='no' BLOCKING='0' BUGFIX='minor 2026-12-01' RESEARCH='rendering' LANDS_CODE='the hook'\\''s code' DOCS_MINUTES='0' TYPE='Hook' SORT='changed' SPEEDUP='no: it tells what a fault cost' RULE='none: a test'\\''s own task' BENEFIT='no: it tells what a fault cost' DESCRIPTION='why' WAITS='F9003.T07 F9002.T01' TITLE='mend the hook'\\''s refusal'";
    assert_eq!(last(&said), whole);
    let tail = format!("Or file it as a standalone task:\n{whole}\n");
    assert!(said.stderr.contains("a Closed feature takes no task"));
    assert!(said.stderr.contains("claim one first") && said.stderr.ends_with(&tail));
    // with no wait in its title the title and WAITS= stand as given
    let plain = by_hand(&root, &["9003"], "mend a hook", &env);
    assert!(last(&plain).ends_with(" WAITS='F9002.T01' TITLE='mend a hook'"));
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

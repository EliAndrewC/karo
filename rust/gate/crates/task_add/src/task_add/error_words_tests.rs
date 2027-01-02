// What a step of a filing or a move says where the system refuses it: each reply on values, with no repository.

use std::path::Path;

use super::{lookups, own_file, questions, task_move};

// Catches a failed write, removal or rewrite that does not say which file it was, or a filing that raised told as a refusal.
#[test]
fn each_failure_says_the_file_or_the_words_it_was_handed() {
    let io = || std::io::Error::other("denied");
    assert_eq!(
        task_move::at_path(Path::new("/t/a.md"))(io()),
        "/t/a.md: denied"
    );
    let why = vec!["no id".to_owned(), "no title".to_owned()];
    assert_eq!(task_move::named("a.md")(why), "a.md: no id; no title");
    assert_eq!(lookups::said_of(io()), "denied");
    let refused = own_file::refused("taken".to_owned());
    assert!(refused.stderr.contains("taken"), "{}", refused.stderr);
    let words = refused.stderr.clone();
    assert_eq!(lookups::stderr_of(refused), words);
    let raised = own_file::raise_add("locked".to_owned());
    assert!(raised.stderr.contains("locked"), "{}", raised.stderr);
    let moved = task_move::answered(Err("no disk".to_owned()));
    assert!(moved.stderr.contains("no disk"), "{}", moved.stderr);
}

// Catches a task moved out of a feature counted in it still, in the question whether that feature needs a shape.
#[test]
fn a_task_moved_out_of_a_feature_is_not_counted_in_it() {
    let dir = karo_gate_core::ci::fixtures::no_repo("count-moved");
    let d = dir.join("specs/open/features/9001-x");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("tasks.md"), "- [ ] T01 one\n- [ ] T02 two\n").unwrap();
    let map = dir.join(karo_records::features::moved::MAP);
    let counted = |lines: &str| {
        std::fs::write(&map, lines).unwrap();
        super::id::count(&d)
    };
    assert_eq!(counted("9002 T01\t9003 T01\t2026-12-01\n"), Ok(2));
    assert_eq!(counted("9001 T01\t9002 T01\t2026-12-01\n"), Ok(1));
}

// Catches a note of another sort of work that names question pages where none is carried there to answer.
#[test]
fn words_that_show_another_sort_with_no_page_of_its_own_are_said_without_one() {
    let none = Path::new("/no/such/tree");
    let said = questions::also(none, "a test is flaky", "Bug", "");
    assert!(said.starts_with("task-add: its words also show "), "{said}");
    assert!(!said.contains("with the questions of"), "{said}");
}

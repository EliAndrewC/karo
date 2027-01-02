// The tick's corners that a whole tick of a feature passes by.

use crate::tests::env_of;

// Catches the standalone tasks' home, which no closing ends, asked the closing check; a task with no open file refused; and what a
// closing says or a failed reading said in other words.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_home_of_tasks_owes_no_closing_and_a_task_with_no_file_closes_none() {
    let dir = karo_os::tempdir::TempDir::new("tick-reached");
    let home = karo_records::features::spec_dir::dir(dir.path(), karo_text::names::STANDALONE);
    let env = env_of(&[]);
    let mut rows = Vec::new();
    super::super::close_owed(dir.path(), &home, ("", "n"), &env, &[], &mut rows).unwrap();
    assert!(rows.is_empty());
    super::super::file_closed(dir.path(), "T01", "n", None, None).unwrap();
    assert_eq!(
        super::super::held_said("T2 holds it".to_owned()),
        "tick: T2 holds it\n"
    );
    let failed = super::super::or_raised::<()>(Err("unreadable".to_owned()), "said\n", "");
    let reply = failed.unwrap_err();
    assert!(
        reply.code != 0 && reply.stdout.starts_with("said"),
        "{}",
        reply.stderr
    );
}

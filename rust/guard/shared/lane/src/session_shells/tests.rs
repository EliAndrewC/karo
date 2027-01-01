use karo_os::tempdir::TempDir;

use super::{session_of, shells};

// Would catch a shell that has hung for hours holding its item back for good, one whose start cannot be read left out, and a session
// read from no transcript.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn a_shell_holds_for_three_hours_of_its_run() {
    let t = TempDir::new("session-shells");
    let at = t.path().join("7");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), "bash\0-c\0make owed-done ID=1\0").unwrap();
    std::fs::write(at.join("environ"), "CLAUDE_CODE_SESSION_ID=s1\0").unwrap();
    let read = || shells(t.path(), "s1").len();
    assert_eq!(read(), 1);
    // started 10 s after boot, in ticks
    let stat = format!("7 (a ) b) S{} 1000 0", " 0".repeat(18));
    std::fs::write(at.join("stat"), stat).unwrap();
    for (up, held) in [("100.00 1.0", 1), ("20000.00 1.0", 0)] {
        std::fs::write(t.path().join("uptime"), up).unwrap();
        assert_eq!(read(), held, "{up}");
    }
    let named = std::path::Path::new("/p/s1.jsonl");
    assert_eq!((session_of(Some(named)), session_of(None)), ("s1", ""));
}

// Would catch the process table looked for elsewhere than where it is.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn the_process_table_is_proc_unless_named_otherwise() {
    karo_text::env::unset(karo_os::session::PROC_ENV);
    assert_eq!(super::proc(), std::path::PathBuf::from("/proc"));
}

// Would catch a shell whose work stands in a script read by its command line alone.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn a_shell_s_script_is_read_beside_its_words() {
    let t = TempDir::new("session-scripts");
    let at = t.path().join("7");
    std::fs::create_dir_all(&at).unwrap();
    let script = t.path().join("job.sh");
    std::fs::write(&script, "make owed-done ID=9").unwrap();
    std::fs::write(at.join("cmdline"), format!("bash\0{}\0", script.display())).unwrap();
    std::fs::write(at.join("environ"), "CLAUDE_CODE_SESSION_ID=s1\0").unwrap();
    let said = shells(t.path(), "s1");
    assert!(said.iter().any(|s| s.contains("ID=9")), "{said:?}");
}

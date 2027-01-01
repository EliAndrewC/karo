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

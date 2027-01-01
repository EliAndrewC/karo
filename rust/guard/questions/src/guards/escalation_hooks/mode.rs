// PROCESS: `POOL_TREES_KEPT_BUSY.mode_of_work_said`
// The mode of work (`karo_lane::pool_hold::mode`), told to the main session at each start, the one after a summary among them, and at the first
// prompt after it changed, whoever changed it: the GM, the soft cap or the week's reset.
//
// What was told last is kept by its hash in the session's file (`karo_base::once`). A session with none there, one begun before this was built,
// has the mode written down at its first prompt and is told it at its next start or change.

use std::path::Path;

use karo_base::once;
use karo_hooks::protocol::Event;
use karo_lane::pool_hold::mode;

// The name its words are kept under in the session's file.
const KEY: &str = "work-mode";

#[expect(clippy::cast_possible_truncation, reason = "epoch seconds")]
fn now() -> i64 {
    karo_os::iso::now() as i64
}

// The mode, at a start of the session.
pub(super) fn at_start(common: &Path, event: &Event) -> String {
    let said = mode::said(common);
    if let Some(file) = once::file(common, &event.input) {
        once::note(&file, KEY, &said, now());
    }
    said
}

// The mode at a prompt, where it is not what the session was told last; none for an event with no session, whose record nothing could hold.
pub(super) fn changed(common: &Path, event: &Event) -> Option<String> {
    let file = once::file(common, &event.input)?;
    let said = mode::said(common);
    let told = std::fs::read_to_string(&file).is_ok_and(|kept| kept.contains(KEY));
    let news = once::repeat(Some(&file), KEY, &said, now()).is_none();
    (told && news).then_some(said)
}

#[cfg(test)]
mod tests {
    use super::{at_start, changed};
    use karo_hooks::protocol::Event;
    use karo_lane::pool_hold::{pause, resume};
    use serde_json::json;

    // Catches a mode said at every prompt, a change of it that is never said, and one told at the start and again at the next prompt.
    // Asserts POOL_TREES_KEPT_BUSY.mode_of_work_said.
    #[test]
    fn the_mode_is_told_at_a_start_and_then_as_it_changes() {
        let dir = karo_os::tempdir::TempDir::new("guard-esc-mode");
        let common = dir.path();
        let event = |sid: &str| Event {
            name: "UserPromptSubmit".to_owned(),
            input: json!({"session_id": sid}),
        };
        let s = event("s1");
        assert!(at_start(common, &s).starts_with("MODE OF WORK: BACKLOG"));
        assert_eq!(changed(common, &s), None);
        pause(common, "the GM's stop", "t").unwrap();
        assert!(changed(common, &s).unwrap().contains("The pool is paused"));
        assert_eq!(changed(common, &s), None);
        resume(common).unwrap();
        assert!(changed(common, &s).is_some());
        assert!(at_start(common, &s).starts_with("MODE OF WORK"));
        // never told at a start: written down, and told as it changes
        assert_eq!(changed(common, &event("s2")), None);
        pause(common, "another stop", "t").unwrap();
        assert!(changed(common, &event("s2")).is_some());
        assert_eq!(changed(common, &event("")), None);
    }
}

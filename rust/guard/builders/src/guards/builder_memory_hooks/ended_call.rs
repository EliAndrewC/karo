// The sampler's word that it ended a Bash call for what its processes held together (`karo_lane_facts::ended_calls`): a call ended so comes
// back as a bare failure. The agent whose call it was reads it as that call ends. The hook of a call in the background came when it began, so
// its word is read at any later call of the session's, [`WAITS_S`] on.

use std::path::Path;

use serde_json::Value;

use karo_base::state::field;
use karo_lane_facts::ended_calls::{dir, squeezed};
use karo_text::layout;

// The seconds a word waits for the hook of its own call.
// PROCESS: NONE (which hook prints a word, no process decision)
const WAITS_S: u64 = 60;

// PROCESS: MEMORY_BOUGHT_WITH_TIME.call_bounded
// The word standing for the call behind `input`, or left unread in its session, taken away as it is read.
pub(super) fn told(input: &Value) -> Option<String> {
    let words = dir(&layout::common_dir(Path::new(field(input, "cwd")))?);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let command = squeezed(input.get("tool_input").map_or("", |t| field(t, "command")));
    let said = std::fs::read_dir(words).ok()?.flatten().find_map(|e| {
        let text = std::fs::read_to_string(e.path()).ok()?;
        let word: Value = serde_json::from_str(&text).ok()?;
        let own = !command.is_empty() && field(&word, "command").contains(&command);
        let old = now.saturating_sub(word["at"].as_u64()?) >= WAITS_S;
        if field(&word, "session") != field(input, "session_id") || !(own || old) {
            return None;
        }
        let _ = std::fs::remove_file(e.path());
        Some(word)
    })?;
    Some(format!(
        "call-memory: your Bash call `{}` was ended at {}: its processes held {} MiB together, past the {} one call may, and the memory is every \
         session's. The largest: `{}`. Run fewer at once. A grep with a long count: `grep -P`. A build: `make scratch-build` or plain `cargo`, \
         with `HOME` and the compiler places left as they are.",
        field(&said, "call"),
        field(&said, "utc"),
        said["mib"],
        said["most"],
        field(&said, "largest"),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::guards::builder_confine_hooks::tests::{put, world};
    use crate::guards::builder_memory_hooks::decide;
    use crate::guards::builder_memory_hooks::tests::noticed;
    use karo_hooks::protocol::Event;
    use karo_os::session::Session;

    // Asserts MEMORY_BOUGHT_WITH_TIME.call_bounded.
    // Would catch an agent left with a bare exit code, one told of another's call, and the word of a call in the background never read.
    #[test]
    fn an_ended_call_is_told_to_its_own_agent_once() {
        karo_os::log::quiet();
        let w = world("ended-call", &["T06"], "");
        let ask = |session: &str, command: &str| {
            let input = json!({"tool_name": "Bash", "cwd": w.tree, "session_id": session,
                "tool_input": {"command": command}});
            let e = Event {
                name: "PostToolUseFailure".to_owned(),
                input,
            };
            noticed(decide(&e, &Session::from_input(&e.input)))
        };
        let file = w
            .clone
            .join(".git/karo-events/samples/ended-calls/7-9.json");
        let word = |at: u64| {
            json!({"at": at, "utc": "2027-01-02T04:42:00Z", "session": "s1", "mib": 3200, "most": 2048,
                "largest": "grep -E x", "call": "xargs -P8 grep", "command": "sourcea&&evalxargs-P8grep-Exf&&pwd"})
        };
        assert!(ask("s1", "ls").is_empty());
        put(&file, &word(u64::MAX).to_string());
        assert!(ask("s2", "xargs -P8 grep -E 'x' f").is_empty());
        assert!(ask("s1", "ls").is_empty() && ask("s1", "").is_empty());
        let said = ask("s1", "xargs -P8 grep -E 'x' f");
        assert_eq!(said.len(), 1);
        assert!(said[0].starts_with(
            "call-memory: your Bash call `xargs -P8 grep` was ended at 2027-01-02T04:42:00Z: its processes held 3200 MiB together, past the 2048"
        ));
        assert!(ask("s1", "xargs -P8 grep -E 'x' f").is_empty());
        put(&file, &word(0).to_string());
        assert_eq!(ask("s1", "ls").len(), 1);
    }
}

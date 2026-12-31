// A CALL MOVED TO THE BACKGROUND ENDS IN THE TURN THAT SENT IT, where it soon ends: the move frees the turn for the GM's question, and with
// none asked the session closed its turn on calls about to end, the end of each opening a turn of its own on the GM's screen. From 2026-12-28 to
// 12-31T23Z 261 calls were moved, and the ends of 46 opened a turn, 31 of them within 45 s of the move.
//
// So the hook that follows the move waits for the call's end, [`MOST`] at most, and stops as soon as anyone writes to the session. Both stand
// in the session's transcript the moment they come, as a record of its queue: the end as a notice that names the call, a message as any
// other. The harness hands the session what is queued once the hook has ended.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn`

use std::fs::File;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use karo_base::state::field;
use karo_base::transcript::backward::lines_of;

// The longest wait. The hook's entry in `.claude/settings.json` ends it at 60 s, and the guards beside this one need some of that.
// PROCESS: GUESS
pub(super) const MOST: Duration = Duration::from_secs(45);
// How often the transcript is looked at, which is how long a message of the GM's may wait on it.
// PROCESS: GUESS
pub(super) const EVERY: Duration = Duration::from_millis(200);
// The most of the transcript's end that a look reads, and how much at a time: what is queued while a call runs stands at the end.
// PROCESS: NONE - a read's size
const READ: (u64, u64) = (64 << 10, 1 << 20);

// What has come since a call was sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Came {
    Nothing,
    // the call's end
    End,
    // a message, or a transcript that cannot be read, which would hide one
    Word,
}

// What has come since the call of the `PostToolUse` input `input` was sent.
pub(super) fn came(input: &Value) -> Came {
    let call = field(input, "tool_use_id");
    let mut came = Came::Nothing;
    let mut look = |raw: &[u8]| {
        let rec: Value = serde_json::from_slice(raw).unwrap_or_default();
        if field(&rec, "type") == "assistant" {
            let parts = rec.pointer("/message/content").and_then(Value::as_array);
            return parts.is_some_and(|p| p.iter().any(|b| field(b, "id") == call));
        }
        if field(&rec, "operation") == "enqueue" {
            let words = field(&rec, "content");
            if !words.starts_with("<task-notification>") {
                came = Came::Word;
            } else if words.contains(&format!("<tool-use-id>{call}<")) {
                came = Came::End;
            }
        }
        came != Came::Nothing
    };
    let path = Path::new(field(input, "transcript_path"));
    let read = File::open(path).and_then(|f| lines_of(f, READ.0, READ.1, &mut look));
    if call.is_empty() || read.is_err() {
        return Came::Word;
    }
    came
}

// Whether the moved call of `input` ended within `most`, looked for each `every`; false as soon as a message comes.
pub(super) fn waited(input: &Value, (most, every): (Duration, Duration)) -> bool {
    let mut last = Came::Nothing;
    karo_base::poll::until(most, every, || {
        last = came(input);
        last != Came::Nothing
    });
    last == Came::End
}

#[cfg(test)]
mod tests;

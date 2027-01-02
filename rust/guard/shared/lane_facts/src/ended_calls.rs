// The word to a session that the memory sampler ended a Bash call of its, whose processes together held more than one call may
// (`measure_sampler`'s `calls.rs`): a JSON file a call, `{"at", "utc", "session", "mib", "most", "largest", "call", "command"}`, `command`
// the call's whole command line squeezed. The hook after the call prints it and takes it away (`builder_memory_hooks/ended_call.rs`).

use std::path::{Path, PathBuf};

// Where the words stand, in the clone whose git common directory is `common`.
#[must_use]
pub fn dir(common: &Path) -> PathBuf {
    common.join("karo-events/samples/ended-calls")
}

// `text` without its quotes, backslashes and spaces: a command stands quoted once more in its shell's command line, and by these alone do
// the two differ.
#[must_use]
pub fn squeezed(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '\'' | '"' | '\\'))
        .collect()
}

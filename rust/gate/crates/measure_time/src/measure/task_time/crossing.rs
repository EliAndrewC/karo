// Which lines of the logs a task's wait on a landing (`cross.rs`) is read from, for `make tier-counts`, which asks a window for that figure
// alone.
//
// WHY. The figure asks of the runs only the main sessions' handouts, carries and landings: 86 of the 402 thousand calls of the nine days to
// 2026-12-29T23:00Z, in 28 sessions. Reading the rest to tie every run took all but a tenth of a week's `make tier-counts` (S899).
//
// A run is known by the targets its line names. `make task-time` also reads a call whose line names none by its command, which only its
// transcript holds; the log's writer and that reading find a command's targets by the same code (`karo_base::make::invoked`). It reads the
// agents' transcripts too, where an agent may have stopped a session's background run.

use super::super::events::{is, or_s, Event};
use super::super::where_time::columns::targets_of;
use super::prepared::Reading;

// The targets whose runs the figure asks for: the handouts it finds refused, the carries and the landings.
const TARGETS: [&str; 4] = ["builder-tree", "builder-brief", "carry", "land"];

// The reading that keeps those lines, and of the transcripts the sessions' that ran one of [`TARGETS`].
pub(super) const ONLY: Reading = Reading {
    keep,
    session: |e| is(e, "ev", "PreToolUse") && run(e),
};

// Whether `e` is a line of a main session's own run of one of [`TARGETS`]: its start's and its end's name the same targets.
fn run(e: &Event) -> bool {
    is(e, "tool", "Bash")
        && or_s(e, "by").is_empty()
        && targets_of(e, "")
            .iter()
            .any(|m| TARGETS.contains(&m.as_str()))
}

// Whether the figure reads `e`: a run's line, or one that says when a run ended (a background run's notice, a call that stopped it, a
// stop that lists what is in flight); a landing's phase, or the soft cap's.
fn keep(e: &Event) -> bool {
    match or_s(e, "ev").as_str() {
        "PreToolUse" => run(e) || is(e, "tool", "TaskStop") || is(e, "tool", "KillShell"),
        "PostToolUse" | "PostToolUseFailure" => run(e),
        "BgEnd" | "Stop" | "SubagentStop" => true,
        "Phase" => is(e, "src", "land") || is(e, "src", "soft-cap"),
        _ => false,
    }
}

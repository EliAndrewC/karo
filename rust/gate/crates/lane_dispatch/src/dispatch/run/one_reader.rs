// ONE READER AT A TIME, STARTED BY THE RUNNER AND FOLLOWED TO ITS END: what the look at finished tasks ([`super::pace`]) and the daily review
// ([`super::review`]) have in common. Each step is a `move` line of the lane's log, `asked` as a reader is started and `closed` once its answers
// are taken.

use serde_json::{json, Value};

use super::restart::{agent_command, is, At};
use crate::{log, moves};

// The reader started last, where nothing closed it yet.
pub(super) fn unclosed<'a>(lines: &'a [Value], (asked, closed): (&str, &str)) -> Option<&'a Value> {
    let last = |l: &&Value| is(l, asked) || is(l, closed);
    lines.iter().rfind(last).filter(|l| is(l, asked))
}

pub(super) fn wrote(at: At<'_>, mv: Value) -> Option<Value> {
    let written = log::append(at.common, at.now, moves::MOVE, &mv);
    written.ok().map(|()| mv)
}

// Starts `agent` by `program` in the coordinator's tree, whose filings then go the way the session's do, on `prompt`, with `flags` more; its move
// written, the fields of `mv` and how it is followed.
//
// # Errors
// It could not be started, or its line not be written.
pub(super) fn start(
    at: At<'_>,
    (program, agent): (&str, &str),
    (prompt, flags): (&str, &[&str]),
    mut mv: Value,
) -> Result<Value, String> {
    let tree = karo_text::layout::Layout::from_common(at.common).coordinator();
    let mut cmd = agent_command(at, &tree, (program, agent));
    cmd.extend(flags.iter().map(|f| (*f).to_owned()));
    let sent = crate::dispatch::start_asked(at.common, &tree, agent, &cmd, (prompt, &[]))?;
    mv["pid"] = json!(sent.pid);
    mv["marker"] = json!(agent);
    mv["agent_log"] = json!(sent.log.to_string_lossy());
    log::append(at.common, at.now, moves::MOVE, &mv).map_err(crate::failed::said)?;
    Ok(mv)
}

// The program that starts a reader now; none where the runner starts none, or has no memory for one.
pub(super) fn program(at: At<'_>) -> Option<String> {
    let program = crate::dispatch::program(at.env, crate::gate::exe().is_none())?;
    let may = karo_lane::tiers::run_dispatches(at.common) && super::room(at.common, at.env);
    may.then_some(program)
}

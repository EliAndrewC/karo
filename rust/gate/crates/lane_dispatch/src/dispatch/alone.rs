// One launched builder to a tree. The runner launches a builder into a pool tree by two paths: a batch's fix-up or the
// correctness tier's repair (`super::builder::send_as`), and the run list's sweep (`super::run`, its resume too). Each runs `make
// builder-brief`, which hands back the tree a task already holds, so two paths that brief the same repair would put two builders
// to work in one tree. Each launch therefore takes the pool's turn (`karo_gate_task_tree::builder_tree::lock`) and, holding it,
// reads the launches recorded in [`FILE`]. Where one into the same tree still lives ([`agent::lives`]: its pid, its marker in its
// environment) the launch is refused, saying which; else the builder is started and recorded before the turn is given back, so
// the second of two launches always reads the first.
//
// DECISION: the record is a file of the runner's own, not the lane's log. The log's dispatch line is written after the start,
// outside the turn, and a fix-up's after its `owed` line, so reading that would leave the race open. A builder the session
// dispatched as a subagent has no process of its own to read; `make builder-brief` refuses that case.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use karo_lane_facts::launched;
use serde_json::json;

use super::Sent;

// The runner's record of the builders it launched into pool trees, one JSON line a launch, in the agents' directory. Its reader,
// `karo_lane_facts::launched`, also serves `make builder-brief` and the builder dispatch guard.
pub const FILE: &str = launched::FILE;

// GUESS knob: the tenths of a second a launch waits for the pool's turn before it says it waits (it waits on, `turn::lock`).
// PROCESS: GUESS
pub const TRIES: u32 = 50;

// The flag by which a session begun on an API key is resumed on the login; without it `claude` ends at once, saying [`NOT_RESUMED`].
pub const SWITCH: &str = "--allow-account-switch";
// The first words of the stderr of a `claude` that could not go on with the session it was given.
pub const NOT_RESUMED: &str = "Failed to resume session";

// Why a launch started no builder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unstarted {
    // A live builder the runner launched already works the tree: which, in words, and when it was launched (its record's `utc`,
    // by which `super::run::launch` tells whose hold the tree's is).
    Worked(String, String),
    // The start itself failed (`super::start_said`'s words).
    Failed(String),
}

// Starts `cmd` in the pool tree `tree` with marker `marker` under the pool's turn, unless a builder the runner launched there
// still lives (see the module's comment). `prompt` is its input (`super::start_fed`). `account` is its account; a key account's
// name is recorded on the launch's line, by which `super::account::spend` counts its spend.
//
// # Errors
//
// [`Unstarted::Worked`] where one does; [`Unstarted::Failed`] where the start failed.
pub fn start(
    common: &Path,
    tree: &Path,
    marker: &str,
    cmd: &[String],
    (prompt, account): (&str, &super::account::Chosen),
) -> Result<Sent, Unstarted> {
    resume(common, (tree, marker), (cmd, None), (prompt, account))
}

// The file beside output file `out` that holds the builder's command as first started, for its resume (`super::account::refused`).
#[must_use]
pub fn cmd_of(out: &Path) -> PathBuf {
    let mut name = out.as_os_str().to_owned();
    name.push(".cmd");
    PathBuf::from(name)
}

// [`start`] with `cmd` going on with a session, where `session` gives its id and the time of the refusal that ended it; its launch line
// then names both, so that the same refusal is not read again as the new builder's.
//
// # Errors
//
// [`start`]'s.
pub fn resume(
    common: &Path,
    (tree, marker): (&Path, &str),
    (cmd, session): (&[String], Option<(&str, &str)>),
    (prompt, account): (&str, &super::account::Chosen),
) -> Result<Sent, Unstarted> {
    let _turn = karo_gate_task_tree::builder_tree::lock(common, TRIES);
    let file = launched::path(common);
    if let Some((w, at)) = working(&file, &super::proc(), tree) {
        return Err(Unstarted::Worked(w, at));
    }
    let mut argv = cmd.to_vec();
    let goes_on = session.map(|(id, _)| ["--resume".to_owned(), id.to_owned()]);
    argv.extend(goes_on.into_iter().flatten());
    // the login goes on with a session that a key began only where it is told that it may (claude 2.1.358)
    if session.is_some() && !account.keyed() {
        argv.push(SWITCH.to_owned());
    }
    let sent = super::start_fed(common, tree, marker, &argv, (prompt, account))
        .map_err(Unstarted::Failed)?;
    let now = karo_gate_core::record::repo::utc_now();
    let mut line = json!({"utc": now, "tree": tree.to_string_lossy(), "pid": sent.pid, "marker": marker, "agent_log": sent.log.to_string_lossy()});
    if account.keyed() {
        line["account"] = json!(account.name);
    }
    if let Some((id, refused)) = session {
        line["session"] = json!(id);
        line["after_refusal"] = json!(refused);
    }
    // one that cannot be written leaves the builder no resume on another account, but it works
    let _ = std::fs::write(cmd_of(&sent.log), json!(cmd).to_string());
    // the start made the agents' directory; a record that cannot be written leaves this launch unguarded, but the builder works
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()));
    Ok(sent)
}

// The words naming the last launch [`FILE`] at `file` records into `tree` whose builder still lives under `proc`, and its `utc`;
// none where none does.
#[must_use]
pub fn working(file: &Path, proc: &Path, tree: &Path) -> Option<(String, String)> {
    let l = launched::working(file, proc, tree)?;
    let said = format!(
        "a builder already works {}: pid {} ({}, launched {}, its output {}) - a second there is the double launch of 477 T556",
        tree.display(),
        l.pid,
        l.marker,
        l.utc,
        l.agent_log
    );
    Some((said, l.utc))
}

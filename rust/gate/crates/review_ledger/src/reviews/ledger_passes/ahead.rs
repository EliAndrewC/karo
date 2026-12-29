// The part of `ledger-owed` that reads nothing of the tree: the pass log, the kept costs and the transcripts. A hand-in reads it on a
// thread beside its apply (`karo_gate_land_hand_in`'s `hand_in/rows.rs`), and its rows alone wait for the tree.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{costed_log, settle, Env, Opts, Pass};

// What was read, and the log as it stood when the reading began.
pub struct Ahead {
    log: PathBuf,
    stood: Vec<Value>,
    found: settle::Transcripts<'static>,
    passes: Vec<Pass>,
}

// The default log's passes, costed from the default transcripts; none where they cannot be read, which the run that asks then says.
#[must_use]
pub fn read_ahead(env: &Env) -> Option<Ahead> {
    let log = env.default_log();
    let stood = settle::stat(&log);
    let kept = env.kept_file();
    let root = super::py_path(&env.default_root());
    let mut found = settle::Transcripts::owned(root, kept.clone());
    let passes = costed_log(&log, kept.as_deref(), &mut found).ok()?;
    Some(Ahead {
        log,
        stood,
        found,
        passes,
    })
}

impl Ahead {
    // What was read, for a run that asks of the same log and transcripts; none where the log has been written since, so that a pass
    // logged meanwhile is not left out.
    pub(super) fn taken(
        self,
        o: &Opts,
        env: &Env,
        transcripts: &Path,
    ) -> Option<(settle::Transcripts<'static>, Vec<Pass>)> {
        let same = o.log.is_empty()
            && self.found.is_under(transcripts)
            && self.log == env.default_log()
            && self.stood == settle::stat(&self.log);
        same.then_some((self.found, self.passes))
    }
}

#[cfg(test)]
mod tests;

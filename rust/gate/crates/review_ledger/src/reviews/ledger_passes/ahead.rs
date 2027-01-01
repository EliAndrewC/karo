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

// Where the reading finds the log, the kept costs and the transcripts: all of it that git is asked, on the thread of whoever asks for the
// reading. A test's repository in memory answers its own thread alone, so a reader that asked from its thread started the real git once for
// each hand-in of the tests, was told of no repository, and read a log that is not there.
pub struct Places {
    log: PathBuf,
    kept: Option<PathBuf>,
    root: PathBuf,
}

impl Places {
    #[must_use]
    pub fn of(env: &Env) -> Self {
        Self {
            log: env.default_log(),
            kept: env.kept_file(),
            root: super::py_path(&env.default_root()),
        }
    }
}

// The default log's passes, costed from the default transcripts; none where they cannot be read, which the run that asks then says.
#[must_use]
pub fn read_ahead(at: Places) -> Option<Ahead> {
    let Places { log, kept, root } = at;
    let stood = settle::stat(&log);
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

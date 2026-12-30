// AN ANSWER THE LANE'S RUNNER ASKS AT EVERY POLL, from several of its threads, kept while what it is read from stands. A [`super::memo`]
// lasts one ranking, so each ask of the next made the same answer again: the designated set eight times a pass of the picks, half of
// that thread's processor time, and the open repairs four times a pass of the builders' ends (S850, 2026-12-29).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use super::facts::git_ok;
use super::policy::kept::{stat, HELD_SECS};

// What is kept of one place: when it was made, its print and the answer.
type Made<T> = (Instant, String, T);

// The answers of one question, by the place each was asked of.
pub struct Lasting<T>(Mutex<BTreeMap<PathBuf, Made<T>>>);

impl<T: Clone> Default for Lasting<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> Lasting<T> {
    // None kept yet.
    #[must_use]
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    // The answer for `at`: `read` afresh where `held` is false (a process that soon ends) or no print can be taken, else the one kept, for
    // [`HELD_SECS`] at most, while `print` reads as it did before that answer was made.
    pub fn get(
        &self,
        (at, held): (&Path, bool),
        print: impl FnOnce() -> Option<String>,
        read: impl FnOnce() -> T,
    ) -> T {
        let Some(print) = held.then(print).flatten() else {
            return read();
        };
        let made = Instant::now();
        let kept = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let stands = |m: &&Made<T>| m.1 == print && made.duration_since(m.0).as_secs() < HELD_SECS;
        let last = kept().get(at).filter(stands).map(|m| m.2.clone());
        // read with nothing locked: another thread asks another place, or this one, meanwhile
        last.unwrap_or_else(|| {
            let v = read();
            kept().insert(at.to_path_buf(), (made, print, v.clone()));
            v
        })
    }
}

// The print of the repository `at`: its `HEAD`, those of its refs that `refs` match (every one where it is empty) and the `files`, each by
// its size and times. None where git gives no answer, which is no print to keep by.
#[must_use]
pub fn print(at: &Path, refs: &[&str], files: &[PathBuf]) -> Option<String> {
    let each = ["for-each-ref", "--format=%(refname) %(objectname)"];
    let refs = git_ok(at, &[&each[..], refs].concat())?;
    let head = git_ok(at, &["rev-parse", "HEAD"])?;
    let files: Vec<_> = files.iter().map(|f| stat(f)).collect();
    Some(format!("{head}{refs}{files:?}"))
}

#[cfg(test)]
mod tests;

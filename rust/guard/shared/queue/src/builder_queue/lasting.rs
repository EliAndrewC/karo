// AN ANSWER THE LANE'S RUNNER ASKS AT EVERY POLL, from several of its threads, kept while what it is read from stands. A [`super::memo`]
// lasts one ranking, so each ask of the next made the same answer again: the designated set eight times a pass of the picks, half of
// that thread's processor time, and the open repairs four times a pass of the builders' ends (S850, 2026-12-29).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use super::facts::git_ok;
use super::policy::kept::{stat, HELD_SECS};
use super::staging_start::{DEVELOP, STAGING};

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
    // [`HELD_SECS`] at most, while `print` reads as it did before that answer was made. It is made with nothing a memo of the asker kept,
    // which may be older than the print.
    pub fn get(
        &self,
        (at, held): (&Path, bool),
        print: impl FnOnce() -> Option<String>,
        read: impl FnOnce() -> T,
    ) -> T {
        self.get_or((at, held), print, || None, read)
    }

    // [`Lasting::get`], where a kept answer that no longer stands is first asked of `given`: one made from another, with when that other was
    // begun, from which its own time runs.
    pub fn get_or(
        &self,
        (at, held): (&Path, bool),
        print: impl FnOnce() -> Option<String>,
        given: impl FnOnce() -> Option<(Instant, T)>,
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
            let (made, v) = super::memo::afresh(|| given().unwrap_or_else(|| (made, read())));
            kept().insert(at.to_path_buf(), (made, print, v.clone()));
            v
        })
    }
}

// ANSWERS KEPT BY WHAT THEY WERE READ FROM, IN THE LANE'S RUNNER, with no bound of time: for one read from a revision alone, whose print
// names the very objects read, so that it cannot go stale and a move of the branch that touches none of them makes it no anew (S3538).
pub struct Stamped<T>(Mutex<Stamps<T>>);

// By the place asked of: the print, and the answer made under it.
type Stamps<T> = BTreeMap<PathBuf, (String, Arc<T>)>;

impl<T> Stamped<T> {
    // None kept yet.
    #[must_use]
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    // The answer for `at`: the one kept under what `stamp` prints, else `read`'s, kept where git answered each of its readings. No `stamp` is
    // asked and nothing kept outside the runner.
    pub fn get(
        &self,
        at: &Path,
        stamp: impl FnOnce() -> Option<String>,
        read: impl FnOnce() -> T,
    ) -> Arc<T> {
        let Some(stamp) = held().then(stamp).flatten() else {
            return Arc::new(read());
        };
        let kept = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let last = kept().get(at).filter(|m| m.0 == stamp).map(|m| m.1.clone());
        last.unwrap_or_else(|| {
            let (v, whole) = karo_records::features::spec_dir::answered(read);
            let v = Arc::new(v);
            if whole {
                kept().insert(at.to_path_buf(), (stamp, v.clone()));
            }
            v
        })
    }
}

// Whether this process keeps its answers: the lane's runner, which keeps its logs too, does.
#[must_use]
pub fn held() -> bool {
    #[cfg(test)]
    if RUNNER.get() {
        return true;
    }
    karo_lane::lane_log::tail::on()
}

#[cfg(test)]
thread_local! {
    // Whether this test's thread reads as the lane's runner does: `tail::enable` is the whole process's, the tests beside it too.
    pub static RUNNER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// The print of `files` alone, each by its size and times.
#[must_use]
pub fn stats(files: &[&Path]) -> String {
    let files: Vec<_> = files.iter().map(|f| stat(f)).collect();
    format!("{files:?}")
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

// The print of where `staging` and `develop` stand in the repository `at`, for an answer read there alone. None where either is no branch:
// the files are then read from a tree, which no commit tells of.
#[must_use]
pub fn tips(at: &Path) -> Option<String> {
    let _now = karo_os::ref_tips::Reading::begin();
    let id = |r: &str| karo_os::ref_tips::id(at, r);
    Some(format!("{} {}", id(*STAGING)?, id(*DEVELOP)?))
}

#[cfg(test)]
mod tests;

// PROCESS: `POOL_TREES_KEPT_BUSY.mode_of_work_said`
// THE MODE OF WORK, in one of three names, and what the main session may do in it. No record holds the mode: it is read from what
// decides what starts ([`read`]) - the pool's pause, the designated work and the run list - so it can never say something else than they do.
// `make work-mode` prints it and, on the GM's word, sets those (`karo_gate_task_brief::pool_hold::mode`); the main session is told it at its
// start, after a summary and when it changes (the guard's `escalation_hooks/mode.rs`).
//
// The weekly soft cap moves BACKLOG and DESIGNATED to ONE BY ONE by itself, since its pause is what that mode is read from, and the mode
// beneath comes back as the pause lifts.
//
// ONE BY ONE SET BY THE GM stands in a file of its own ([`FILE`]) and is read as a pause wherever no other stands (`super::paused_at`). So no pause
// writes over it and it writes over none: the cap's pause and the GM's own stop come and go above it, and only another mode ends it.

use std::path::Path;

use super::{category, designated, lock, pause_of, pause_value, paused, run, Pause};

// The GM's ONE BY ONE, in the git common directory: why, when, and the tasks he started under it.
pub const FILE: &str = "pool-one-by-one.json";

// The GM's ONE BY ONE as a pause; none where he has not set it, or its file does not read.
#[must_use]
pub fn by_word(common: &Path) -> Option<Pause> {
    let text = std::fs::read_to_string(common.join(FILE)).ok()?;
    let z = pause_of(&serde_json::from_str(&text).ok()?)?;
    Some(Pause {
        one_by_one: true,
        ..z
    })
}

// `z` written as it, under the lists' lock the caller holds.
pub(super) fn put(common: &Path, z: &Pause) -> Result<(), String> {
    let p = common.join(FILE);
    karo_os::file_swap::put(&p, pause_value(z).to_string().as_bytes())
        .map_err(|e| format!("{}: {e}", p.display()))
}

// ONE BY ONE set for `reason` at `utc`; the tasks the GM started under the pause that stands are kept.
//
// # Errors
// The lock not had, or the file's path and the write's error.
pub fn set(common: &Path, reason: &str, utc: &str) -> Result<(), String> {
    let _lists = lock::taken(common)?;
    let start = paused(common).map(|z| z.start).unwrap_or_default();
    let z = Pause {
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        soft_cap: None,
        start,
        one_by_one: true,
    };
    put(common, &z)
}

// ONE BY ONE ended, where the GM had set it; every pause stands as it did.
//
// # Errors
// The lock not had, or the file's path and why it could not be removed.
pub fn clear(common: &Path) -> Result<(), String> {
    let _lists = lock::taken(common)?;
    let p = common.join(FILE);
    match std::fs::remove_file(&p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", p.display())),
        _ => Ok(()),
    }
}

// A mode of work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    // The whole queue, by its order.
    Backlog,
    // The named work alone.
    Designated,
    // Each task the GM names, and no other.
    OneByOne,
}

impl Mode {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Backlog => "BACKLOG",
            Self::Designated => "DESIGNATED",
            Self::OneByOne => "ONE BY ONE",
        }
    }

    // The mode `word` names, in any case, its words parted by spaces, `-` or `_`.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        let word = word.trim().to_uppercase().replace(['-', '_'], " ");
        let all = [Self::Backlog, Self::Designated, Self::OneByOne];
        all.into_iter().find(|m| m.name() == word)
    }
}

// The mode that stands under `common`.
#[must_use]
pub fn read(common: &Path) -> Mode {
    if paused(common).is_some_and(|z| z.names_start()) {
        return Mode::OneByOne;
    }
    beneath(common)
}

// The mode the GM's word has set, whatever pause stands over it.
fn beneath(common: &Path) -> Mode {
    if by_word(common).is_some() {
        Mode::OneByOne
    } else if run::read(common).is_some() {
        Mode::Designated
    } else {
        Mode::Backlog
    }
}

// The mode under `common` and what the session may do in it, as it is said. Nothing that changes from hour to hour is in it, a count or a
// task's name, since the session is told it again whenever a word of it changes.
#[must_use]
pub fn said(common: &Path) -> String {
    let z = paused(common);
    let mode = read(common);
    let may = match mode {
        Mode::Backlog => "the whole queue is worked, by its order. You file, add and put first follow-ups and fixes yourself.".to_owned(),
        Mode::Designated if designated::read(common).is_some() => "only the designated work is handed out (make designate lists it). You add a follow-up or a fix of it yourself (make designate ADD=), without asking the GM; any other work waits for them to name it.".to_owned(),
        Mode::Designated => "only the run list's tasks are handed out (make pool-run lists them). A tooling task or bug you file joins its end by itself; any other work waits for the GM to name it.".to_owned(),
        Mode::OneByOne => {
            let why = match beneath(common) {
                Mode::OneByOne => "the GM set it".to_owned(),
                other => format!("the weekly soft cap is reached; {} comes back by itself once the GM raises the cap or the week resets", other.name()),
            };
            format!("only tasks the GM names start, each on its own, by make pool-start TASKS= GM=\"<their words>\" ({why}). You start and add nothing yourself, a follow-up or a fix neither: file it, and it waits. Builders at work, repairs and landings go on.")
        }
    };
    let mut out = format!("MODE OF WORK: {} - {may}\n", mode.name());
    if let Some(z) = z.filter(|z| !z.names_start()) {
        out += &format!(
            "The pool is paused ({}): no task starts, in any mode, until make pool-resume.\n",
            z.reason
        );
    }
    let mut held: Vec<String> = category::standing(common)
        .into_iter()
        .map(|c| c.name)
        .collect();
    if crate::validation::off(common) {
        held.insert(0, "validation".to_owned());
    }
    if !held.is_empty() {
        out += &format!(
            "On hold in every mode, till the GM says: {}.\n",
            held.join(", ")
        );
    }
    out + "Only the GM's word changes the mode (make work-mode SET= GM=), but for the soft cap, which makes it ONE BY ONE."
}

#[cfg(test)]
mod tests;

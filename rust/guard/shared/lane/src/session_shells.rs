// What the session's own background shells run, read from the process table. A job that is to wake the session is no quiet job, so the
// lane keeps nothing of it: the Stop, the wake and the prompt line each ask this before they say an owed item ([`crate::owed_due::AtWork`]).

use std::path::{Path, PathBuf};

// The variable a session's processes carry its id in.
const SESSION: &str = "CLAUDE_CODE_SESSION_ID";

// The kernel's clock ticks a second, in which `/proc/<pid>/stat` counts a start (`USER_HZ`, 100 on every Linux we run on).
// PROCESS: NONE
const TICKS: f64 = 100.0;

// Where the processes are read: a test's own table, else `/proc`.
#[must_use]
pub fn proc() -> PathBuf {
    PathBuf::from(
        karo_text::env::opt(karo_os::session::PROC_ENV).unwrap_or_else(|| "/proc".to_owned()),
    )
}

// The files of each process under `proc`: its directory, and its command line's words.
pub fn commands(proc: &Path) -> impl Iterator<Item = (PathBuf, Vec<String>)> {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let argv = std::fs::read(e.path().join("cmdline")).ok()?;
            let words = String::from_utf8_lossy(&argv);
            let words: Vec<String> = words.split('\0').map(str::to_owned).collect();
            Some((e.path(), words))
        })
}

// The name of the program that the command line `words` runs.
#[must_use]
pub fn program(words: &[String]) -> &str {
    let first = words.first().map_or("", String::as_str);
    first.rsplit('/').next().unwrap_or_default()
}

// Whether the process at `at` carries the session `sid`.
#[must_use]
pub fn of_session(at: &Path, sid: &str) -> bool {
    let mark = format!("{SESSION}={sid}");
    let env = std::fs::read(at.join("environ")).unwrap_or_default();
    env.split(|b| *b == 0).any(|v| v == mark.as_bytes())
}

// The session whose transcript is at `transcript`, which is named by its id; "" for no transcript.
#[must_use]
pub fn session_of(transcript: Option<&Path>) -> &str {
    let stem = transcript.and_then(Path::file_stem);
    stem.and_then(|s| s.to_str()).unwrap_or_default()
}

// Whether the process at `at` under `proc` has run past [`crate::quiet_job::KEEPS`], and hangs perhaps. One whose start cannot be read has not.
fn overdue(proc: &Path, at: &Path) -> bool {
    let first = |s: &str| s.split_whitespace().next()?.parse::<f64>().ok();
    let up = std::fs::read_to_string(proc.join("uptime")).ok();
    // the fields after the name, which may hold spaces: the start is the 22nd of the line, the 20th of these
    let stat = std::fs::read_to_string(at.join("stat")).ok();
    let began =
        stat.and_then(|s| first(&s.rsplit_once(')')?.1.split_whitespace().nth(19)?.to_owned()));
    let age = up
        .and_then(|u| first(&u))
        .zip(began)
        .map(|(u, b)| u - b / TICKS);
    age.is_some_and(|a| a > crate::quiet_job::KEEPS.as_secs_f64())
}

// What the session `sid`'s own shells now run under `proc`, each its command line and the text of each script it names; none for a
// session with no id, and nothing of a shell that has run for hours ([`overdue`]). The process is read and not the Stop's list, whose
// command may name the script by a variable.
// PROCESS: `COORDINATOR_KEPT_AWAKE.reminder_taken_on`
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
#[must_use]
pub fn shells(proc: &Path, sid: &str) -> Vec<String> {
    let of_shell = |w: &[String]| ["bash", "sh"].contains(&program(w));
    let mine = commands(proc).filter(|(at, w)| {
        !sid.is_empty() && of_shell(w) && of_session(at, sid) && !overdue(proc, at)
    });
    mine.flat_map(|(_, words)| {
        let named = words
            .iter()
            .filter(|w| w.starts_with('/') && w.ends_with(".sh"));
        let mut texts: Vec<String> = named
            .filter_map(|w| std::fs::read_to_string(w).ok())
            .collect();
        texts.push(words.join(" "));
        texts
    })
    .collect()
}

#[cfg(test)]
mod tests;

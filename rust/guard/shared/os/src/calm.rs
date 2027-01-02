// How much slower the machine runs now than when it is calm, so that a time taken beside other work can be judged by what was timed and
// not by the load. A fixed piece of work, a counted loop and some starts of a program, is timed; its time over the least it ever took on this
// machine is the ratio. It is a shell's work, so the build that asks makes no difference to it.
//
// Used for a guard suite past its bar (F535, plan D2). A unit test's own time needs the same piece (F536, D1).

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

// The piece of work, as the shell's words: 66 to 83 ms of the processor on a machine at a load of 51 (5 runs, 2026-12-31).
// PROCESS: GUESS
pub const PIECE: [&str; 2] = ["-c", "i=0; while [ $i -lt 20000 ]; do i=$((i+1)); done; for n in 1 2 3 4 5 6 7 8 9 10; do /bin/true; done"];
// The times kept before the least of them is taken for a calm machine's: the first few may all be a busy one's.
// PROCESS: GUESS
const FEW: usize = 10;

// The seconds a shell given `words` ([`PIECE`], to time the piece of work now) takes, none where it cannot be started or it fails.
#[must_use]
pub fn timed(words: &[&str]) -> Option<f64> {
    let from = Instant::now();
    let mut sh = Command::new("/bin/sh");
    sh.args(words).stdin(Stdio::null());
    let done = crate::spawn::retried(
        crate::spawn::SPAWN_TRIES,
        std::time::Duration::from_millis(crate::spawn::SPAWN_PAUSE_MS),
        || sh.status(),
    );
    done.ok()
        .filter(std::process::ExitStatus::success)
        .map(|_| from.elapsed().as_secs_f64())
}

// What the record at `record` holds, `<least seconds> <times kept>`, with the time `took` added to it.
fn with(record: &str, took: f64) -> (f64, usize) {
    let mut words = record.split_whitespace();
    let least = words.next().and_then(|w| w.parse::<f64>().ok());
    let least = least.filter(|s| s.is_finite() && *s > 0.0);
    let kept = words.next().and_then(|w| w.parse().ok()).unwrap_or(0);
    least.map_or((took, 1), |s| (s.min(took), kept + 1))
}

// How many times its calm time the piece of work took, the longer of `before` and `after`, each kept in the record at `record`. Never under
// 1. None while the record holds too few times to know a calm one, or where a time could not be had.
#[must_use]
pub fn ratio(record: &Path, before: Option<f64>, after: Option<f64>) -> Option<f64> {
    let mut text = std::fs::read_to_string(record).unwrap_or_default();
    let (mut least, mut kept) = (0.0, 0);
    for took in [before, after].into_iter().flatten() {
        (least, kept) = with(&text, took);
        text = format!("{least:.6} {kept}\n");
    }
    // a record that cannot be written only leaves this time out of it
    let _ = crate::file_swap::put(record, text.as_bytes());
    (kept > FEW).then(|| (before.unwrap_or(0.0).max(after.unwrap_or(0.0)) / least).max(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a ratio told from too few times, the shorter of the two taken, one under 1, and a calm time that a busy one raises.
    #[test]
    fn the_ratio_is_the_longer_time_over_the_least_ever_kept() {
        let dir = crate::tempdir::TempDir::new("os-calm");
        let at = dir.join("calm");
        assert_eq!(ratio(&at, Some(0.02), Some(0.04)), None);
        assert_eq!(ratio(&at, None, None), None);
        std::fs::write(&at, "0.020000 10\n").unwrap();
        assert_eq!(ratio(&at, Some(0.03), Some(0.06)), Some(3.0));
        assert_eq!(std::fs::read_to_string(&at).unwrap(), "0.020000 12\n");
        assert_eq!(ratio(&at, Some(0.01), None), Some(1.0));
        assert_eq!(std::fs::read_to_string(&at).unwrap(), "0.010000 13\n");
        std::fs::write(&at, "no number\n").unwrap();
        assert_eq!(ratio(&at, Some(0.05), Some(0.05)), None);
        assert_eq!(std::fs::read_to_string(&at).unwrap(), "0.050000 2\n");
    }

    // Would catch a piece of work that the shell refuses, which would give every suite no ratio, and a refused one timed.
    #[test]
    fn the_piece_of_work_is_one_the_shell_takes() {
        assert!(timed(&["-n", PIECE[0], PIECE[1]]).is_some_and(|s| s > 0.0));
        assert_eq!(timed(&["-c", "exit 1"]), None);
    }
}

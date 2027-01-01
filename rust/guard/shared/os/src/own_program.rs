// THE RUNNING PROGRAM, TO BE STARTED AGAIN. Some of our code starts a second copy of the program it runs in, to do a side job. In a test
// that program is the test binary, which takes the job's words for the names of tests and runs those again, and each copy starts the next:
// 456 of them filled the containers' memory on 2026-12-31 (S3351, S3423). So whoever starts the running program asks here, and a test binary
// is given none. `check tree-scans` (`own-program`) refuses the bare `current_exe`. A test that starts itself on purpose names one test by
// `--exact` and sets a variable that tells the copy to start no other.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

// What [`path`] and [`running`] give where there is no program to start: a path that is not there, so that the start fails at once and the
// failure says why.
pub const NONE: &str = "/nowhere/no-program-of-ours-to-start-again";

// The running program's file by the kernel's link, which opens even once the path it was started from is gone.
const RUNNING: &str = "/proc/self/exe";

// The running program; none in a test.
#[must_use]
pub fn exe() -> Option<PathBuf> {
    startable(std::env::current_exe().ok())
}

// `exe` where it is no test binary: cargo keeps those in a folder `deps`.
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started
#[must_use]
pub fn startable(exe: Option<PathBuf>) -> Option<PathBuf> {
    exe.filter(|e| e.parent().and_then(Path::file_name) != Some(OsStr::new("deps")))
}

// [`exe`] as the path of a command, [`NONE`] in a test.
#[must_use]
pub fn path() -> PathBuf {
    exe().unwrap_or_else(|| NONE.into())
}

// [`path`] for a process that outlives its build: the kernel's link in place of the file's path.
#[must_use]
pub fn running() -> &'static Path {
    running_of(exe().as_deref())
}

// [`running`] of the program `exe`.
fn running_of(exe: Option<&Path>) -> &'static Path {
    Path::new(exe.map_or(NONE, |_| RUNNING))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a test binary handed out to be started, by any of the three, and a real program held back, one whose file a newer build
    // replaced among them. Nothing is started but the path that is not there.
    // Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
    #[test]
    fn a_test_binary_is_never_given_to_be_started_and_a_program_is() {
        assert_eq!(exe(), None, "this very test binary");
        assert_eq!((path(), running()), (NONE.into(), Path::new(NONE)));
        let started = std::process::Command::new(path()).spawn();
        assert_eq!(started.unwrap_err().kind(), std::io::ErrorKind::NotFound);
        let of = |p: &str| startable(Some(p.into()));
        assert_eq!(of("/x/debug/deps/karo_gate_lane_dispatch-be36"), None);
        assert_eq!(of("/x/debug/deps/karo_os-be36 (deleted)"), None);
        for program in ["/x/tool/karo-gate", "/x/good.1/karo-gate-lane (deleted)"] {
            assert_eq!(of(program), Some(program.into()));
        }
        assert_eq!(startable(None), None);
        assert_eq!(running_of(Some(Path::new("/x/tool"))), Path::new(RUNNING));
    }
}

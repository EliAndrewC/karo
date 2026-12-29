// Whether an open snapshot's checks have come to a test, by the snapshot's attempt log: a batch of documents picks no crate, and to say
// that it is testing told the GM of tests that never ran.

use std::path::Path;

use serde_json::Value;

// The words between the crates picked and what they were picked for (`rustc/changed.rs`): `rust-checks: test RUST_OWN=develop: 4 of 88
// crate(s) whose own files changed since its merge base`.
const PICKED: &str = " crate(s) whose own files changed";

// Whether the line `l` tells of tests: crates picked for them, or the result of a run.
fn tells(l: &str) -> bool {
    let picked = || {
        let (n, _) = l
            .strip_prefix("rust-checks: test ")?
            .split_once(PICKED)?
            .0
            .rsplit_once(" of ")?;
        Some(n.rsplit(' ').next()? != "0")
    };
    l.contains("test result:") || picked().unwrap_or(false)
}

// Whether the checks of snapshot `id` have come to a test.
// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.testing_where_a_test_runs
pub(super) fn seen(common: &Path, id: &Value) -> bool {
    let log = format!("{}.log", id.as_str().unwrap_or_default());
    let at = karo_text::names::lane_dir(common)
        .join(karo_gate_lane_base::ask::ATTEMPTS)
        .join(log);
    std::fs::read(at).is_ok_and(|t| String::from_utf8_lossy(&t).lines().any(tells))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches `testing` said of a batch that picks no crate, or of one whose lint alone picked some.
    // Asserts STATUS_LINE_SAYS_EACH_ONCE.testing_where_a_test_runs.
    #[test]
    fn a_batch_tests_once_its_log_tells_of_a_crate_picked_or_a_run() {
        let dir = karo_os::tempdir::TempDir::new("segment-tests-run");
        let id = Value::from("check-7");
        assert!(!seen(dir.path(), &id), "no log yet");
        let at = karo_text::names::lane_dir(dir.path()).join(karo_gate_lane_base::ask::ATTEMPTS);
        std::fs::create_dir_all(&at).unwrap();
        let of = |cmd: &str, n: &str| {
            format!("== make check-tier rust-changed ==\nrust-checks: {cmd} RUST_OWN=develop: {n} of 88 crate(s) whose own files changed since its merge base; the rest\n")
        };
        for (text, tests) in [
            (of("test", "0"), false),
            (of("lint", "3"), false),
            (of("test", "4"), true),
            (of("test", "10"), true),
            ("test result: ok. 7 passed\n".to_owned(), true),
        ] {
            std::fs::write(at.join("check-7.log"), &text).unwrap();
            assert_eq!(seen(dir.path(), &id), tests, "{text}");
        }
    }
}

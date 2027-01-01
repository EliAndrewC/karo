// The reading made ahead of a write, and when a write takes it.

use serde_json::json;

use super::super::tests::{args, pass, world};
use super::super::{cli_ahead, Env};
use super::{read_ahead, Places};

// The listing of a run given `read`.
fn listed(env: &Env, read: Option<super::Ahead>) -> String {
    let said = cli_ahead(
        &args(&["--ledger", ".tooling/logs/review-ledger.md"]),
        env,
        read,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    said.stdout
}

#[test]
fn a_run_takes_the_passes_read_ahead_and_reads_a_log_written_since_again() {
    let one = pass("spec-fidelity", "a1", "first subject", &json!({}));
    let (d, env) = world("ahead", std::slice::from_ref(&one));
    let read = read_ahead(Places::of(&env));
    assert!(read.is_some());
    assert!(listed(&env, read).contains("first subject"));
    // a pass logged after the reading is not left out
    let read = read_ahead(Places::of(&env));
    let two = pass("spec-fidelity", "a2", "second subject", &json!({}));
    std::fs::write(env.default_log(), format!("{one}\n{two}\n")).unwrap();
    assert!(listed(&env, read).contains("second subject"));
    // a log that is no text is not read ahead, and the run itself says so
    std::fs::write(env.default_log(), [0xff, 0xfe]).unwrap();
    assert!(read_ahead(Places::of(&env)).is_none());
    drop(d);
}

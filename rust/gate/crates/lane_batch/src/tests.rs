// The step's end-to-end tests (`karo_gate_lane_snapshot`) run here as well, their files read where they stand: what they drive is this
// crate's run, and a crate's lines count as covered only by its own tests. The step is that crate's library, built on this one's, so
// the run is named by the library's path too (`karo_gate_lane_batch::run`, not `crate::run`). The end-to-end tests of a row no change
// wrote are this crate's own, run here alone. All of them stand here on the git in memory (`held.rs`): the real one is asked by the
// step's crate, so that no question is put to it twice.
#[path = "../../lane_snapshot/src/run"]
mod whole_run {
    use karo_gate_lane_batch::run::*;
    use karo_gate_lane_snapshot::run::{resume, step};

    // both grounds of the step's worlds are this one here
    mod ground {
        pub(super) use super::held_ground::ground;
    }
    #[path = "../../../lane_batch/src/tests/held.rs"]
    mod held_ground;
    mod tests;
    #[path = "../../../lane_batch/src/tests/unowned.rs"]
    mod unowned;
}

// SLOW: starts a detached shell that takes a lock and sleeps, and ends it
#[test]
fn the_stand_in_runner_holds_its_lock_under_its_pid() {
    let dir = karo_gate_core::ci::fixtures::no_repo("lane-bare-fake");
    crate::run::bare::fake(dir.path(), "a.lock");
    let at = dir.path().join(crate::log::DIR).join("a.lock");
    let pid = karo_lane_facts::runner::holder_at(&at).unwrap();
    // its own child, by its own pid
    let ended = std::process::Command::new("kill")
        .arg(pid.to_string())
        .status()
        .unwrap();
    assert!(ended.success());
}

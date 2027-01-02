// The filings onto `staging` and `develop`: see `Cargo.toml`.

pub mod fast_track;
pub mod file_staged;
pub mod guides;
pub mod process_refs;
pub mod step_judged;
mod tree_edit;

// `done`, its failure said after `of`, what it was done to. One function for the failures no test can bring about at their call.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
fn named<T>(of: &dyn std::fmt::Display, done: std::io::Result<T>) -> Result<T, String> {
    done.map_err(|e| format!("{of}: {e}"))
}

#[cfg(test)]
mod tests_of_named {
    // Would catch a failure said without what it was done to.
    // Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests
    #[test]
    fn a_failure_is_said_after_what_it_was_done_to() {
        let failed = Err::<(), _>(std::io::Error::other("gone"));
        assert_eq!(super::named(&"a/b", failed), Err("a/b: gone".to_owned()));
        assert_eq!(super::named(&"a/b", Ok(1)), Ok(1));
    }
}

#[cfg(test)]
use karo_gate_land_base::testkit::{self as tests, held};
use karo_gate_land_base::{
    branches, common_dir, io, lay, must, scratch_tree, taken_ids, task_forms, unfinished,
    wait_rounds,
};
use karo_gate_land_carry::{carry, take_main};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

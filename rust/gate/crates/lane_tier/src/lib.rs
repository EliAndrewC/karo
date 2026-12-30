// The correctness tier: a snapshot of `staging` checked and `develop` moved to it ([`snapshot`]), a fix put onto `develop` at once ([`develop_fix`]), a red promotion mended whole
// ([`promotion_fix`]), and the settings of the three branches with the switch between them ([`tiers`]).
// NAMES MAIN: the validation tier, which lands develop on main

pub mod develop_fix;
pub mod mend;
pub mod promotion_fix;
pub mod snapshot;
pub mod tiers;

use karo_gate_lane_base::{ask, attribute, drive, git, log, place, repairs, tier};
use karo_gate_lane_dispatch::{dispatch, review};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

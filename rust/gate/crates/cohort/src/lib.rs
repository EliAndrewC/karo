// The push (`push-checks` and `push-gate`: its checks, and what each push gate judges).
//
// Four more commands are here because the push runs them: `sync-plan`, which answers the push script's own choices, `open-features` for its `--check`, `close-check` for its `--push` over
// the reasons in `reviews::closing`, and `make-docs`, which the landing also asks in process.

pub mod close_check;
pub mod make_docs;
pub mod open_features;
pub mod push;
pub mod sync_plan;

use karo_gate_core::{codeid, Reply};
use karo_gate_plan::plan;
use karo_gate_tree::{checks, stamp};

#[cfg(test)]
use karo_gate_core::write_executable;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod fixture;

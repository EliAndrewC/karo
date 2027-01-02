// The clock of a feature's own time (`feature_clock`), which the map project's reviews ask for the hour of its glyph checks.
//
// The names it reads by `super::` - `git`, `gitdir`, `write_json` and the rest - are `karo_gate_reviews`', read here and re-exported to no
// crate.

pub mod feature_clock;

use karo_gate_reviews::reviews::{git, gitdir, iso_seconds, read_object, write_json};

#[cfg(test)]
use karo_gate_review_worlds as tests;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

// A `[blocking]` hand-in goes first in the snapshot order. Before the tier freezes `staging`'s whole tip, it takes the first
// blocking hand-in of the chain `develop`..S that stands before the tip, and runs the prefix through it as a snapshot. Where that
// is green, `develop` moves to it and the direct route (`direct.rs`) puts it on main at once; then the step runs the whole tip,
// every prefix of which holds the fix.
//
// Without this the fix may never arrive. The direct route fires only when `develop` moves over the hand-in, and one red change behind it
// holds the whole tip until that red's repair is done.
//
// `develop` may hold a mend that the prefix was cut without (`make promotion-fix` moves it, and `staging` takes it in at its tip). Run so,
// the prefix goes red again on what was mended, and a green one could not be promoted. The prefix then runs on to the first commit of
// the chain that holds what `develop` does, spec-only filings aside (`fast_track::promotable`).
//
// Not taken first:
//
// - a blocking hand-in whose prefix ends at the tip, where the whole snapshot is that prefix;
// - one ejected, or one whose prefix holds a change that a later commit takes out (`red.rs`);
// - one whose prefix already ran red, so that its red is read once and the step goes on to the whole tip;
// - one whose green is kept (`kept.rs`);
//
// The prefix still carries the changes handed in before the blocking one. Where it is red, the red is given whole to one builder with the
// rest of `staging`, as any snapshot's is (`whole.rs`).

use std::path::Path;

use karo_gate_land_filing::fast_track::promotable;
use serde_json::Value;

use super::{chain, direct, kept, ran_red, red};
use crate::log;

// The last commit of the prefix to take first of `develop` `d`..`s` (the module's doc), and its blocking hand-in's `<feature> <tasks>`.
//
// # Errors
//
// A git call that fails.
pub(super) fn blocking(
    common: &Path,
    tree: &Path,
    own: &[&Value],
    d: &str,
    s: &str,
) -> Result<Option<(String, String)>, String> {
    let chain = chain(tree, d, s);
    let pool = crate::log::pool(common);
    let hand_ins = log::hand_ins(&pool);
    let lane = log::read(common);
    let tried = |c: &str| ran_red(own, c) || kept::standing(own, c).is_some();
    for (tasks, c) in direct::blocking(tree, s, &chain, &hand_ins) {
        if karo_lane::lane_log::ejected(&c, &lane) || tried(&c) {
            continue;
        }
        let from = chain.iter().position(|x| *x == c).unwrap_or(chain.len());
        // the tip is left out: the whole snapshot is run where no commit before it will do
        let before_tip = chain.len().saturating_sub(1);
        for (at, end) in chain.iter().enumerate().take(before_tip).skip(from) {
            if promotable(tree, end, d)? {
                if !red::taken_out_after(&chain, &lane, at) && !tried(end) {
                    return Ok(Some((end.clone(), tasks)));
                }
                break;
            }
        }
    }
    Ok(None)
}

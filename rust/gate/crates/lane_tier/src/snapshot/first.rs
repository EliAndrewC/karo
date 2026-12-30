// A `[blocking]` hand-in goes first in the snapshot order. Before the tier freezes `staging`'s whole tip, it takes the first
// blocking hand-in of the chain `develop`..S that stands before the tip, and runs the prefix through it as a snapshot. Where that
// is green, `develop` moves to it and the direct route (`direct.rs`) puts it on main at once; then the step runs the whole tip,
// every prefix of which holds the fix.
//
// Without this the fix may never arrive. The direct route fires only when `develop` moves over the hand-in, and one red change behind it
// holds the whole tip until that red's repair is done.
//
// Not taken first:
//
// - a blocking hand-in at the tip, where the whole snapshot is that prefix;
// - one ejected, or one whose prefix holds a change that a later commit takes out (`red.rs`);
// - one whose prefix already ran red, so that its red is read once and the step goes on to the whole tip;
// - one whose green is kept (`kept.rs`);
//
// The prefix still carries the changes handed in before the blocking one. Where it is red, the red is given whole to one builder with the
// rest of `staging`, as any snapshot's is (`whole.rs`).

use std::path::Path;

use serde_json::Value;

use super::{chain, direct, kept, ran_red, red};
use crate::log;

// The commit of the first blocking hand-in of `develop` `d`..`s` to take first (the module's doc), and its `<feature> <tasks>`.
pub(super) fn blocking(
    common: &Path,
    tree: &Path,
    own: &[Value],
    d: &str,
    s: &str,
) -> Option<(String, String)> {
    let chain = chain(tree, d, s);
    let pool = crate::log::pool(common);
    let hand_ins = log::hand_ins(&pool);
    let lane = log::read(common);
    direct::blocking(tree, s, &chain, &hand_ins)
        .into_iter()
        .find_map(|(tasks, c)| {
            let at = chain.iter().position(|x| *x == c)?;
            let taken = at + 1 < chain.len()
                && !karo_lane::lane_log::ejected(&c, &lane)
                && !red::taken_out_after(&chain, &lane, at)
                && !ran_red(own, &c)
                && kept::standing(own, &c).is_none();
            taken.then_some((c, tasks))
        })
}

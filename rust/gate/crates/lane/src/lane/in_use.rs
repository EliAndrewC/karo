// A HAND-IN ON `develop` IS NOT YET IN USE: the hooks and commands run one kept build of the tools, which stands behind `develop` until the
// next one is built, and for as long as somebody holds it there. `make lane` names those that build lacks. WHY: on 2026-12-29 the GM was
// told that a change was in effect whose build stood unused (S2946).
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named

use std::collections::BTreeSet;

use super::Asks;
use crate::log::HandIn;

// PROCESS: GUESS - the newest named; a build held back for days lacks hundreds, which no reader needs by name
const NAMED: usize = 10;

// The line, over the hand-ins `on_develop` of `hand_ins`; "" where there are none, or no build's commit is known.
pub(super) fn line(hand_ins: &[HandIn], on_develop: &BTreeSet<String>, asks: &dyn Asks) -> String {
    let running = asks.running().unwrap_or_default();
    let running = running.trim();
    if running.is_empty() || on_develop.is_empty() {
        return String::new();
    }
    let commits: Vec<String> = on_develop.iter().cloned().collect();
    let held = asks.held(running, &commits).0;
    let short = |sha: &str| sha.get(..10).unwrap_or(sha).to_owned();
    let lacks: Vec<String> = hand_ins
        .iter()
        .filter(|h| on_develop.contains(&h.commit) && !held.contains(&h.commit))
        .map(|h| format!("{} {} ({})", h.feature, h.tasks.join(","), short(&h.commit)))
        .collect();
    let build = short(running);
    if lacks.is_empty() {
        format!(
            "lane: every waiting hand-in on develop is in use, by the tools' build of {build}\n"
        )
    } else {
        let newest = &lacks[lacks.len().saturating_sub(NAMED)..];
        format!(
            "lane: ON DEVELOP, NOT IN USE: {} hand-in(s), the newest {} - every hook and command runs the tools' build of {build}, which lacks them (make running-build)\n",
            lacks.len(),
            newest.join(", ")
        )
    }
}

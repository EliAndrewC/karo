// THE BUILDERS' PLACES TAKEN, AS THE RUNNER COUNTS THEM. The handout leaves a tree held idle out of the count
// (`karo_queue::handout::idle`), since its builder has ended and may wait hours for an answer. But a stopped builder's task that the
// runner is to brief again ([`super::stopped`]) needs its place: with it left out, a new task would take the place while the stopped one
// waits for its turn, for room in memory or for the pause to lift, and the count would be one past the recorded one once it went on.
//
// A START UNDER WAY HAS ITS PLACE, whatever its tree reads as (538 T20). A stopped builder's tree is held before its start, so the next pick
// of the sweep is made beside it, and that pick reads the trees held idle, the processes and the lane's log one after another: a builder
// that came between two of them was read as idle by the first and as at work by the last, and its place given away. So the sweep names
// its starts under way, and each is counted by its name.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`

use std::path::Path;

use karo_lane::lane_wake::Reading;
use karo_queue::builder_queue::held_at;
use karo_queue::handout::idle::stopped::Stopped;
use karo_text::builder_pool::Tree;

use super::{several, stopped};

// The builders' trees of `trees` that are taken where they reach the builder count `builders`, else 0, as `held_at` reads it. The stopped
// ones the runner is to brief again are added only where the others, the sweep's starts `under` way among them, do not reach it.
#[must_use]
pub fn taken(read: &Reading, trees: &[Tree], builders: usize, under: &[String]) -> usize {
    let held = trees.iter().filter(|t| !t.free() && !t.light()).count();
    if held < builders {
        return 0;
    }
    let (trees, started) = apart_from(trees, under);
    let builders = builders.saturating_sub(started);
    if let Some(n) = held_at(read, &trees, builders) {
        return n + started;
    }
    let mut due = stopped::due(read.common());
    // a start under way may still read as stopped, and has its place already
    due.retain(|s| !apart(s) && trees.iter().any(|t| t.tree == s.tree.tree));
    let rest = without(&trees, &due);
    held_at(read, &rest, builders.saturating_sub(due.len())).map_or(0, |n| n + due.len() + started)
}

// `trees` less those held for a start of `under`, and how many of the builders' places those have: a repair and a light builder none.
fn apart_from(trees: &[Tree], under: &[String]) -> (Vec<Tree>, usize) {
    let start = |t: &Tree| under.iter().find(|n| several::is_for(t, n));
    let rest = trees.iter().filter(|t| start(t).is_none()).cloned();
    let counted = |t: &&Tree| !t.light() && start(t).is_some_and(|n| !n.contains(" (repair "));
    (rest.collect(), trees.iter().filter(counted).count())
}

// How many of the builders' places are filled: the trees at work, and the stopped ones the runner is to brief again.
pub(super) fn filled(read: &Reading, trees: &[Tree]) -> usize {
    let mut due = stopped::due(read.common());
    due.retain(|s| !apart(s));
    karo_queue::builder_queue::at_work(read, &without(trees, &due)) + due.len()
}

// [`filled`] of the project of `common` as its registry stands.
pub(super) fn at_work(common: &Path) -> usize {
    let trees = karo_text::builder_pool::read(common);
    filled(&Reading::new(common.to_path_buf()), &trees)
}

// How many of the builders' places under `common` stand open now; none in a clone with no pool, which has no
// builder's place, as `fix_room` reads it.
pub(super) fn open(common: &Path) -> usize {
    open_of(
        common,
        &karo_text::builder_pool::read(common),
        count(common),
    )
}

// The recorded builder count under `common`.
pub(super) fn count(common: &Path) -> usize {
    karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)))
}

// [`open`] by the registry as it read `trees`, and the recorded count as it read `builders`.
pub(super) fn open_of(common: &Path, trees: &[Tree], builders: usize) -> usize {
    if karo_queue::builder_queue::poolless(common, trees) {
        return 0;
    }
    builders.saturating_sub(filled(&Reading::new(common.to_path_buf()), trees))
}

// How many of the light builders' places stand open to the project of `common`.
pub(super) fn lights_open(common: &Path) -> usize {
    let trees = karo_text::builder_pool::read(common);
    let held = trees.iter().filter(|t| t.light() && !t.free()).count();
    karo_lane::tiers::lights(common).saturating_sub(held)
}

// Whether the first of the stopped builders `rest` has a place at the recorded count, the starts `under` way
// beside it having theirs. The ones after it are counted out: they have no builder yet, and each asks for itself once those before it are
// started.
pub(super) fn has(common: &Path, rest: &[Stopped], under: &[String]) -> bool {
    if rest.first().is_none_or(apart) {
        return true;
    }
    let trees = without(&karo_text::builder_pool::read(common), rest);
    let (trees, started) = apart_from(&trees, under);
    let builders = karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    held_at(
        &Reading::new(common.to_path_buf()),
        &trees,
        builders.saturating_sub(started),
    )
    .is_none()
}

// Whether `s` stands outside the builders' count: a repair, or a light builder's tree.
fn apart(s: &Stopped) -> bool {
    s.brief["repair"].is_string() || s.tree.light()
}

// `trees` less those of `stopped`.
fn without(trees: &[Tree], stopped: &[Stopped]) -> Vec<Tree> {
    let theirs = |t: &&Tree| !stopped.iter().any(|s| s.tree.tree == t.tree);
    trees.iter().filter(theirs).cloned().collect()
}

#[cfg(test)]
mod tests;

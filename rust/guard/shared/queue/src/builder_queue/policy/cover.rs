// THE ONE TREE WHOSE COVERAGE BUILD IS KEPT, AND THE TASKS THAT GO TO IT. A coverage build stands beside the ordinary one in each tree's
// build folder, and a tree that never made one compiles every crate and library for it. So the setting [`TREE`] names one tree of the
// pool, and a task tagged [`TAG`] (`coverage: yes` in its header) is handed that tree and no other, one such task after another; any
// other task is handed it only where no other tree is free. Nothing is compiled ahead: the tree keeps what its tasks built.
//
// Where the setting names no tree of the pool that stands on disk, a tagged task is handed out as any other is.
// PROCESS: BUILDER_TREES_FROM_POOL.coverage_kept_in_one

use std::path::{Path, PathBuf};

use karo_records::features::line_tags;
use karo_text::builder_pool::Tree;

use super::super::light::Lights;
use super::super::Reads;
use super::{dir_of, open_boxes, Passed, Source, Work};

// The setting naming the tree.
pub const TREE: &str = "coverage-tree";
// The tag of coverage work, among the bracketed tags its line opens with.
pub const TAG: &str = "[coverage]";

// The tree of `trees` that the setting of the clone whose git common directory is `common` names; none where it names none that stands.
#[must_use]
pub fn kept(common: &Path, trees: &[Tree]) -> Option<PathBuf> {
    let clone = karo_lane_facts::knobs::clone_of(common);
    let name = karo_lane_facts::knobs::value(&clone, TREE).ok()?;
    let named = |t: &&Tree| t.tree.file_name().is_some_and(|n| *n == *name);
    let found = trees.iter().find(named)?.tree.clone();
    found.is_dir().then_some(found)
}

impl Lights {
    // Whether any of `tasks` of feature `key` is coverage work.
    #[must_use]
    pub fn covers(&self, key: &str, tasks: &[String]) -> bool {
        tasks.iter().any(|t| {
            let (key, t) = karo_text::names::own(key, t);
            self.line_of(key, t)
                .and_then(|l| l.split_once(t).map(|(_, title)| title.to_owned()))
                .is_some_and(|title| line_tags::tagged(title.trim_start(), TAG))
        })
    }
}

// The places in `trees` a handout asks, in order, where `kept` is the coverage tree: that one alone for coverage work (`covers`), and
// for any other it comes last.
#[must_use]
pub fn order(trees: &[Tree], kept: Option<&Path>, covers: bool) -> Vec<usize> {
    let is = |i: &usize| kept == Some(trees[*i].tree.as_path());
    let (own, mut rest): (Vec<usize>, Vec<usize>) = (0..trees.len()).partition(is);
    if covers && !own.is_empty() {
        return own;
    }
    rest.extend(own);
    rest
}

// Each piece of `out` that is coverage work, dropped and said in `passed`, while the coverage tree is among the `held`: its handout would
// be refused. A lane repair is never held back, and its handout takes another tree.
pub(super) fn held_back(
    out: &mut Vec<Work>,
    clone: &Path,
    reads: &Reads,
    held: &[Tree],
    passed: &mut Vec<Passed>,
) {
    let kept = kept(&super::super::common_of(clone), held);
    let Some(by) = held
        .iter()
        .find(|t| !t.free() && kept.as_ref() == Some(&t.tree))
    else {
        return;
    };
    let covers = |w: &Work| {
        let lines = dir_of(clone, &w.key).map(|d| open_boxes(&d, reads));
        let mut ours = lines.into_iter().flatten();
        ours.any(|(id, title)| w.tasks.contains(&id) && line_tags::tagged(&title, TAG))
    };
    out.retain(|w| {
        if matches!(w.source, Source::Repair(_)) || !covers(w) {
            return true;
        }
        // in the words of an overlap, which the readers of a reason know (`super::awaits`)
        let why = format!(
            "overlaps {} {}'s held tree at {}, the one kept for coverage work, which goes there one task at a time ({TREE}, make tiers)",
            by.feature,
            by.tasks.join(","),
            by.tree.display()
        );
        passed.push(Passed {
            name: w.name(),
            why,
        });
        false
    });
}

#[cfg(test)]
mod tests;

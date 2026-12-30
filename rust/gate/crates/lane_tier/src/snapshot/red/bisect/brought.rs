// Which change brought the red of a prefix that is red with a cure whose base it lacks and without it (`red.rs`'s doc, step 2a).
//
// The search ends on such a prefix where the prefix that holds the cures' base is red too. The red is then brought by its last change
// or by one after it up to that base, since the prefix before it was passed. So the longer prefix is run once more with one change
// reverted, each of them in turn, until a run says that its change brought the red: a run that is not red, or one that names fewer of
// the same failing cases (`judged.rs`'s `fewer`).
//
// No run says so where two changes bring one red, where the cure or a later change needs the red change's code, or where a revert does
// not apply. Then no change is charged, and the red is filed as the hand-ins' (`hand_ins.rs`'s `untold`).

use std::path::Path;

use karo_gate_land_carry::eject_revert::alone::alone;

use super::judged::first_less;
use super::{
    apply_revert, ejectable, git, prefix, rooted, said_by, within, End, Run, Snap, Span, Tier, With,
};
use crate::attribute;
use crate::place::Place;

// The chain index of the change that brought the red, where the search ended on the prefix whose last change is at `found`, one that lacks
// a cure's base; none where no run tells.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.absence_not_charged
pub(super) fn by(t: &Tier, snap: &Snap, with: &With, found: usize) -> Result<Option<usize>, End> {
    let base = rooted(with.cures, found + 1);
    let red_units = |now: &str| -> Vec<String> {
        let reds = attribute::reds(&[], ("", ""), &Place::read(snap.tree, &[]), now);
        reds.into_iter().map(|r| r.unit).collect()
    };
    let mut without = |i: usize| {
        let tree = (t.tree)(&snap.chain[base - 1])?;
        let Some(without) = without(&tree, snap.chain, with.spans, (i, base))? else {
            return Ok(None);
        };
        let spans = [with.spans, &[without]].concat();
        let less = With {
            spans: &spans,
            ..*with
        };
        let came = prefix(t, snap, &less, base, Run::Without(i))?.0;
        Ok(Some((came, said_by(snap, base, Run::Without(i)))))
    };
    let among = (found..base).filter(|i| ejectable(snap.tree, &snap.chain[*i], with.lane));
    let whole = said_by(snap, base, Run::Search);
    first_less(among, &whole, &mut without, &red_units)
}

// The change at chain index `i` taken out of the prefix of length `base`, as a span whose revert is a commit on no branch, made on that
// prefix with its own spans' reverts. None where it does not come out.
fn without(
    tree: &Path,
    chain: &[String],
    spans: &[Span],
    (i, base): (usize, usize),
) -> Result<Option<Span>, String> {
    let c = &chain[i];
    for (_, e, _, r) in within(spans, base) {
        apply_revert(tree, e, r)?;
    }
    let saved = |on: &str| {
        let id = git(tree, &["write-tree"])?;
        let said = "the prefix without one change";
        let made = git(tree, &["commit-tree", id.trim(), "-p", on, "-m", said])?;
        Some(made.trim().to_owned())
    };
    let revert = saved("HEAD").and_then(|held| {
        let _ = git(tree, &["reset", "-q", "--hard", &held]);
        let out = alone(tree, c, false) == Ok(true);
        out.then(|| saved(&held)).flatten()
    });
    let _ = git(tree, &["reset", "-q", "--hard"]);
    Ok(revert.map(|r| (i, c.clone(), base, r)))
}

#[cfg(test)]
mod tests;

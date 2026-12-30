// What the runs of a prefix that lacks a cure's base say of it, and which change of the chain a search that ended is charged to (`red.rs`'s
// doc, step 2a): the rules alone, over runs that the caller makes, so that a test tries a chain on values, with no tree and no step of the
// tier.

use super::{lacking, rooted, rootless, Cure, Found, Ran, Run};
use crate::attribute::{cases, Case};
use crate::snapshot::red::cures::apart;

// The runs of a search: the prefix of a length run a way, what it came to.
pub(super) type Runner<'a, E> = &'a mut dyn FnMut(usize, Run) -> Result<Ran, E>;

// The prefix of length `k` as the search asks it of `run`, and the run it is judged by; `said` gives a run's output once it was made. One
// red with a cure whose base it lacks (step 2a, `cures.rs`) is run once more without its cures: not red then, the red is no change's of the
// prefix, and the search goes on past it. A cure that is red itself is found at its own place in the chain.
//
// Red then too, it may be red for two reasons, neither a change's of the prefix: the absent base with the cures, and without them the
// red they mend. The shortest prefix that holds the cures' base has neither. So this one is passed over as well where that one is not
// red, or where two of the three runs share no failing case ([`two_reds`]). Else it is red for the search, and which change brought the
// red is asked before the charge (`bisect/brought.rs`).
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.absence_not_charged
pub(super) fn judged<E>(
    cures: &[Cure],
    (k, units): (usize, &[String]),
    run: Runner<E>,
    said: &dyn Fn(usize, Run) -> String,
) -> Result<(Ran, Run), E> {
    let cured = run(k, Run::Search)?;
    if cured != Ran::Red || !rootless(cures, k) {
        return Ok((cured, Run::Search));
    }
    let alone = run(k, Run::Alone)?;
    if alone != Ran::Red {
        return Ok((alone, Run::Alone));
    }
    let (with, bare) = (said(k, Run::Search), said(k, Run::Alone));
    if two_reds(&with, &bare, units) {
        return Ok((Ran::Another, Run::Alone));
    }
    let base = rooted(cures, k);
    let there = run(base, Run::Search)?;
    let at_base = said(base, Run::Search);
    let passed =
        there != Ran::Red || two_reds(&with, &at_base, units) || two_reds(&bare, &at_base, units);
    let came = if passed { Ran::Another } else { Ran::Red };
    Ok((came, Run::Alone))
}

// Whether the outputs `one` and `other` are red for two reasons in each of `units` ([`apart`]).
pub(super) fn two_reds(one: &str, other: &str, units: &[String]) -> bool {
    !units.is_empty() && units.iter().all(|u| apart(one, other, u))
}

// The `suites` red just before the change they are charged to, where `run` gives a run's output there, none where a fix ended it. Where a
// cure the prefix lacks is `rootless` there, it is run once more without the cures, and a suite counts only where it is red both times and
// not for two reasons.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.absence_not_charged
pub(super) fn before<E>(
    suites: &[String],
    rootless: bool,
    run: &mut dyn FnMut(Run) -> Result<Option<String>, E>,
) -> Result<Vec<String>, E> {
    let red = |said: &str, of: &[String]| -> Vec<String> {
        let named = crate::attribute::suites(said);
        of.iter().filter(|u| named.contains(u)).cloned().collect()
    };
    let with = run(Run::Before)?.unwrap_or_default();
    let own = red(&with, suites);
    if own.is_empty() || !rootless {
        return Ok(own);
    }
    let bare = run(Run::Alone)?.unwrap_or_default();
    let mut own = red(&bare, &own);
    own.retain(|u| !two_reds(&with, &bare, std::slice::from_ref(u)));
    Ok(own)
}

// Whom the red of the search's first red prefix, whose last change is at `found`, is charged to. One that lacks what a cure was built on was run
// alone already, red ([`judged`]): `brought` tells which change up to that base brought it, and none is charged where it cannot. One that
// ran with a cure is run alone, and is the cure's own red where it is not red then.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.absence_not_charged
pub(super) fn charged<E>(
    cures: &[Cure],
    found: usize,
    run: Runner<E>,
    brought: &mut dyn FnMut() -> Result<Option<usize>, E>,
) -> Result<Found, E> {
    let among = found..rooted(cures, found + 1);
    if among.end > found + 1 {
        return Ok(brought()?.map_or(Found::Untold(among), |i| Found::Red(i, None)));
    }
    if let Some(cure) = lacking(cures, found + 1).first() {
        if run(found + 1, Run::Alone)? != Ran::Red {
            return Ok(Found::Red(found, Some(cure.commit.clone())));
        }
    }
    Ok(Found::Red(found, None))
}

// The first of the changes at the chain indexes `among` that brought the red whose output is `whole`: with it reverted the run is not red, or
// names fewer of the same failing cases ([`fewer`]). `without` gives that run and its output, none where the change does not come out;
// `red_units` reads an output's red units.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.absence_not_charged
pub(super) fn first_less<E>(
    among: impl Iterator<Item = usize>,
    whole: &str,
    without: &mut dyn FnMut(usize) -> Result<Option<(Ran, String)>, E>,
    red_units: &dyn Fn(&str) -> Vec<String>,
) -> Result<Option<usize>, E> {
    let whole = cases(whole);
    for i in among {
        let Some((came, now)) = without(i)? else {
            continue;
        };
        if came != Ran::Red || fewer(&whole, &cases(&now), &red_units(&now)) {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

// Whether a run red in `units` and in the cases `now` shows less red than the one with the cases `whole`: `now` is some of them and not
// all, so the change left out of it brought the rest. A unit red with no case may hide one, as where a crate no longer builds.
pub(super) fn fewer(whole: &[Case], now: &[Case], units: &[String]) -> bool {
    !now.is_empty()
        && units.iter().all(|u| now.iter().any(|c| c.is_of(u)))
        && now.iter().all(|c| whole.contains(c))
        && now.len() < whole.len()
}

#[cfg(test)]
mod tests;

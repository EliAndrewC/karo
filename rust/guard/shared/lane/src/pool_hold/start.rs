// PROCESS: `POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing`
// THE TASKS THE GM STARTS UNDER THE WEEKLY SOFT CAP'S PAUSE (`make pool-start`), kept in the pause's own record as `"start"`, so that they end
// with it: once it lifts, the ranking hands everything out again. The runner's walk takes them as it takes a lane repair
// (`offer.rs` of the runner's crate) and passes every other task over. A pause for any other reason starts none: the GM has stopped the run.

use std::path::Path;

use super::{filings, lock, mode, paused, recorded, sound, write_all, Pause};

// Whether the pause `z` is the weekly soft cap's and starts every one of `tasks` of the feature keyed `key`.
#[must_use]
pub fn starts(z: &Pause, key: &str, tasks: &[String]) -> bool {
    let named = |t: &String| z.start.contains(&format!("{key} {t}"));
    z.names_start() && !tasks.is_empty() && tasks.iter().all(named)
}

// The names the soft cap's pause standing under `common` starts changed by `turn`: the names as they then stand.
//
// # Errors
// No such pause stands, or the hold's file cannot be read or written: nothing is changed then.
pub fn change(common: &Path, turn: &dyn Fn(&mut Vec<String>)) -> Result<Vec<String>, String> {
    let _lists = lock::taken(common)?;
    sound(common)?;
    let standing = paused(common).filter(|z| z.names_start());
    let mut z = standing.ok_or("no pause of the weekly soft cap stands")?;
    turn(&mut z.start);
    // the mode ONE BY ONE keeps them too, for when a pause of the cap above it ends
    if let Some(mut his) = mode::by_word(common) {
        turn(&mut his.start);
        mode::put(common, &his)?;
    }
    if z.one_by_one {
        return Ok(z.start);
    }
    write_all(
        common,
        Some(&z),
        filings(common).as_ref(),
        &recorded(common),
    )?;
    Ok(z.start)
}

// `z` as it is written over the pause that stands: the soft cap's pause made again keeps what the GM started under it.
pub(super) fn kept(common: &Path, z: &Pause) -> Pause {
    let mut z = z.clone();
    if z.names_start() && z.start.is_empty() {
        z.start = paused(common).map(|s| s.start).unwrap_or_default();
    }
    z
}

#[cfg(test)]
mod tests;

// `develop`'s present code in what promotion runs, so that a fault already mended there is met by no snapshot and by no builder.
//
// - Before a snapshot is taken, `staging` takes in the code that `develop` holds and it lacks ([`held`]). What moves `develop` puts its
//   commit onto `staging` too; this is for a move that did not, as one by hand. Where the two do not merge, `staging` stands, and
//   the snapshot is held for its builder with no check run (`questions.rs`). A prefix run first is chosen to hold it (`first.rs`).
// - Where a check is red and `develop` took code during the run, the red checks are run once more on the snapshot merged with it
//   ([`mended`]). All green: no repair is filed, and the next snapshot, which holds that code, is run whole.

use std::path::Path;

use karo_gate_land_base::branches::{self, short, Swap, DEVELOP, STAGING};
use karo_gate_land_carry::take_main::{merge_as, Sides, TAKE_TRIES};
use karo_gate_land_filing::fast_track::lacks_code;
use serde_json::json;

use super::red::Snap;
use super::{minutes_since, tip_of, untested, waited, Tier};
use crate::log;
use crate::tier::{line, lines};

// The event of a red asked again with `develop`'s present code.
const EVENT: &str = "asked-mended";

// `taken` put into `staging`, moved onto it where it holds the tip and else by a merge, made again where the swap is lost: `staging`'s
// tip then, or what stops the merge, the tree back at the tip.
//
// # Errors
//
// Git, a missing branch, a merge whose end did not verify, or the swap lost [`TAKE_TRIES`] times.
pub(crate) fn into_staging(
    tree: &Path,
    taken: &str,
    sides: Sides,
    subject: &dyn Fn(&str) -> String,
) -> Result<Result<String, Vec<String>>, String> {
    for _ in 0..TAKE_TRIES {
        let tip =
            branches::tip(tree, *STAGING)?.ok_or_else(|| format!("{} does not exist", *STAGING))?;
        if holds(tree, &tip, taken) {
            return Ok(Ok(tip));
        }
        let to = if holds(tree, taken, &tip) {
            taken.to_owned()
        } else {
            match merge_as(tree, taken, &tip, &subject(&tip), sides)? {
                Ok((to, _)) => to,
                Err(stops) => return Ok(Err(stops)),
            }
        };
        if branches::advance(tree, *STAGING, &to, &tip)? == Swap::Moved {
            return Ok(Ok(to));
        }
    }
    Err(format!("staging moved under each of {TAKE_TRIES} merges"))
}

// Whether `rev`'s history holds `commit`.
fn holds(tree: &Path, rev: &str, commit: &str) -> bool {
    crate::git::git(tree, &["merge-base", "--is-ancestor", commit, rev]).is_some()
}

fn sides(onto: &str) -> Sides<'_> {
    Sides {
        taken: karo_project::text("{branches.develop}"),
        onto,
        way_on: "",
    }
}

// `staging`'s tip `s`, or the one that holds the code of `develop` `d` too, where `s` lacked it and the two merge.
//
// # Errors
//
// [`into_staging`]'s.
pub(super) fn held(tree: &Path, s: String, d: &str) -> Result<String, String> {
    if !lacks_code(tree, &s, d)? {
        return Ok(s);
    }
    let onto = sides(karo_project::text("{branches.staging}"));
    let subject = |tip: &str| {
        format!(
            "take develop: {} merged into staging {} before a snapshot is taken",
            short(d),
            short(tip)
        )
    };
    Ok(into_staging(tree, d, onto, &subject)?.unwrap_or(s))
}

// Whether every red check of `snap` passes with the code `develop` took since the snapshot, asked where it took any and the two merge.
//
// # Errors
//
// The tree that could not be brought, git, or a row that could not be written.
// PROCESS: RED_BATCH_SEARCH.red_promotion_given_whole
pub(super) fn mended(t: &Tier, snap: &Snap) -> Result<bool, String> {
    let now = tip_of(snap.tree, *DEVELOP)?;
    if !lacks_code(snap.tree, snap.s, &now)? {
        return Ok(false);
    }
    let began = (t.now)();
    let tree = (t.tree)(snap.s)?;
    let subject = format!("{} with develop's {}, asked again", snap.id, short(&now));
    // a merge that stops, or whose end does not verify, answers nothing: the red is its builder's
    let Ok(Ok(_)) = merge_as(&tree, &now, snap.s, &subject, sides("the red snapshot")) else {
        return Ok(false);
    };
    let attempt = snap
        .attempt
        .with_file_name(format!("{}-mended.log", snap.id));
    let since = untested::since(&lines(&log::read(t.common)));
    let passes =
        |c: &String| waited(t, &tree, &untested::words(c, since.as_deref()), &attempt) == 0;
    let passed = snap.red.iter().all(passes);
    line(
        t.common,
        EVENT,
        &json!({"id": snap.id, "snapshot": snap.s, "develop": now, "checks": snap.red, "passed": passed,
                "minutes": minutes_since(t, began), "attempt": attempt.to_string_lossy()}),
    )?;
    Ok(passed)
}

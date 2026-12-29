// `staging` ahead of `develop` by records alone: `develop` is moved onto its tip with no batch, since no check of a batch reads them. The
// commits so taken are the merges that follow a filing already on `develop`, the filings that waited (`fast_track`) and the lists written
// after them. Taken as snapshots, each held the promotion's place for no answer (check-4926 to check-4929, 2026-12-29).
//
// A batch is made all the same where one has something to say:
// - a hand-in or a repair's commit is among them, whose promotion is told of and may owe a review;
// - each snapshot owes a tier review (`review.rs`);
// - the last snapshot did not reach `develop`: what is filed may be its cure, and only a green run ends its hold;
// - the runner's own questions of the tip find something: a task id used twice, or a feature closed with work owed. The snapshot says it.

use std::path::Path;

use karo_gate_land_base::branches::short;
use karo_gate_land_filing::fast_track::{promote, records_alone};
use serde_json::{json, Value};

use super::{chain, closes, promoted, review, Tier};
use crate::log;
use crate::tier::line;

// The lane log's event of such a move.
pub(super) const EVENT: &str = "laid";

// Whether the last snapshot of the tier's lines `own` stands without its move of `develop`.
fn held(own: &[Value]) -> bool {
    let Some(last) = own.iter().rposition(|l| l["event"] == "snapshot") else {
        return false;
    };
    let moved =
        |l: &Value| l["event"] == "moved" && l["prefix"].is_null() && l["id"] == own[last]["id"];
    !own[last..].iter().any(moved)
}

// `develop` at `d` moved onto `staging`'s tip `s` where records alone part them: whether it was.
//
// # Errors
//
// A git call that fails, or a line that cannot be written.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.records_start_no_batch
pub(super) fn laid(
    t: &Tier,
    tree: &Path,
    own: &[Value],
    (s, d): (&str, &str),
) -> Result<bool, String> {
    if held(own) || review::asked_here(t.common) || !records_alone(tree, d, s)? {
        return Ok(false);
    }
    let changes = chain(tree, d, s);
    let handed = karo_lane::lane_log::hand_ins_and_fix_ups(&log::pool(t.common));
    let owned = |c: &String| handed.iter().any(|h| log::names(&h.commit, c));
    if changes.iter().any(owned)
        || !karo_gate_land_base::taken_ids::introduced(tree, d, s)?.is_empty()
        || !closes::owing(tree, d, s, &changes).is_empty()
    {
        return Ok(false);
    }
    // a `develop` moved meanwhile is read anew at the next step
    let Ok(to) = promote(tree, s, d, d)? else {
        return Ok(false);
    };
    line(
        t.common,
        EVENT,
        &json!({"snapshot": s, "from": d, "to": to, "changes": changes}),
    )?;
    (t.refresh)(t.common);
    promoted::said(t, tree, &format!("filing-{}", short(s)), (d, &to))?;
    Ok(true)
}

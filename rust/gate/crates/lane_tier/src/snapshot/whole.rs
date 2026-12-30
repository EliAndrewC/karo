// A red promotion given whole to one builder. Where a snapshot's checks end red, or it is held by the runner's own questions, one repair is
// filed and its builder started at `staging`'s tip. Nothing is searched, probed or ejected, whatever `develop` shows.
//
// - The repair is an `integrate` entry whose `why` is `promotion`, its batch the red snapshot's id. Its builder checks the tree and puts it
//   onto `develop` by `make promotion-fix` (`promotion_fix.rs`), which answers the entry once `staging` holds `develop` again.
// - A quick check that is red ends the run, with `develop` not asked (`early.rs`): the builder runs the rest.
// - A test that failed twice, that `develop` passed while the run went on, is run once more alone, and counts as passed where it then passes.
// - While the repair is open no snapshot is taken, whatever lands on `staging` ([`held`]), `make develop-fix`'s left check among it. The
//   runner goes on living, so the next promotion begins by itself.
// - A repair still open [`LATE_S`] after its filing is told to the session on one line. That line names it under `late` and never under
//   `repair`: the last `owed` line of a repair is the one its builder is known by.
//
// The setting [`KNOB`] at `search` leaves a red to `red.rs`, as before.

use std::path::Path;

use karo_gate_land_base::branches::short;
use karo_lane::lane_log::write;
use karo_lane::repair_type::{Repair, INTEGRATE, WHY_PROMOTION};
use karo_lane_facts::knobs::{clone_of, value};
use karo_queue::builder_queue::repairs;
use serde_json::json;

use super::red::{self, Snap};
use super::{asked, leftover, Tier, RED};
use crate::tier::{line, lines};

// The setting's name, and its value that searches a red for its change.
pub const KNOB: &str = "red-promotion";
const SEARCH: &str = "search";

// The seconds after which a repair still open is told to the session.
// PROCESS: GUESS - 45 minutes; the middle red took 40.4 to reach `develop` before (533 R1)
const LATE_S: f64 = 2700.0;

// Whether a red is one builder's in the clone of `common`; so too where the setting does not read, its default.
pub(super) fn on(common: &Path) -> bool {
    !value(&clone_of(common), KNOB).is_ok_and(|v| v == SEARCH)
}

// Whether a red promotion's repair is open, and if so when, by the tier's clock, it is to be told as late: never again once it was.
//
// # Errors
//
// A check left running that could not be ended, or a line that could not be written.
// PROCESS: RED_BATCH_SEARCH.red_promotion_given_whole
pub(super) fn held(t: &Tier) -> Result<Option<f64>, String> {
    let open = repairs::open(t.common);
    let Some(id) = open.into_iter().find(Repair::promotion).map(|r| r.id) else {
        return Ok(None);
    };
    // a killed runner's check would run beside the builder's
    leftover::ended(t.common)?;
    if lines(t.common).iter().any(|l| l["late"] == id.as_str()) {
        return Ok(Some(f64::INFINITY));
    }
    let entries = crate::repairs::read(t.common);
    let filed = entries.iter().rfind(|e| e["repair"] == id.as_str());
    let filed = filed.and_then(|e| karo_os::iso::parse(e["utc"].as_str()?));
    let due = filed.unwrap_or_default() + LATE_S;
    if (t.now)() < due {
        return Ok(Some(due));
    }
    let said = format!("lane: the repair of a red promotion, {id}, is still open {} min after it was filed - no promotion starts until it is done, and nothing is ejected for it; make lane says whether its builder works", LATE_S / 60.0);
    line(t.common, "owed", &json!({"late": id, "line": said}))?;
    Ok(Some(f64::INFINITY))
}

// The red snapshot `snap` given to its builder, or promoted where every failed test passed at last. Always false: nothing is run again.
//
// # Errors
//
// A tree that could not be brought, a line or entry that could not be written, or the promotion's own.
// PROCESS: RED_BATCH_SEARCH.red_promotion_given_whole
pub(super) fn red(t: &Tier, snap: &Snap) -> Result<bool, String> {
    let left = asked::left(t, snap, snap.asked, &[])?;
    if left.as_ref().is_some_and(|l| l.red.is_empty()) {
        return red::shared::moves(t, snap);
    }
    let units = red::units(t, snap, left.as_ref());
    let units = if units.is_empty() { snap.red } else { &units };
    owe(t, (snap.id, snap.s, snap.d), snap.attempt, units)
}

// The one repair of the snapshot `id` (`s`, over `develop` `d`), red in `units`, filed and its builder started. Always false, as [`red`].
//
// # Errors
//
// A line or entry that could not be written.
// PROCESS: RED_BATCH_SEARCH.red_promotion_given_whole
pub(super) fn owe(
    t: &Tier,
    (id, s, d): (&str, &str, &str),
    attempt: &Path,
    units: &[String],
) -> Result<bool, String> {
    let entry = write::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: id.to_owned(),
        why: WHY_PROMOTION.to_owned(),
        units: units.to_vec(),
        attempt: attempt.to_string_lossy().into_owned(),
    };
    let now = karo_gate_core::record::repo::utc_now();
    let repair = write::file(t.common, &now, &entry)?;
    let said = format!(
        "lane: the correctness tier's snapshot {id} ({}) is red in {} - filed as the promotion's ONE repair {repair}: its builder takes the whole of staging, mends every red and puts it onto develop by make promotion-fix; nothing is ejected, and no snapshot is taken until staging holds develop again; develop stays at {}; its output {}",
        short(s),
        units.join(", "),
        short(d),
        attempt.display()
    );
    let owed = json!({"id": id, "snapshot": s, "why": RED, "repair": repair, "line": said});
    crate::dispatch::builder::tier::owe(t.common, t.env, &owed).map(|_| false)
}

// What the plan gate owes at a review tier past the builder's.

use super::*;

// What the plan gate owes at a review tier past the builder's - each row, its rule and its reason, as [`task::push_owed`]'s rows. A
// builder's task owes no plan section there; the tier's one batched review is owed in its place, and this asks it of the push the lane
// makes for a batch (`KARO_LANE_BATCH`, which the lane's landing is given): [`tier_review_owed_for`].
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
#[must_use]
pub fn tier_review_owed(
    root: &Path,
    _range: &str,
    tier: karo_lane_facts::knobs::ReviewTier,
) -> Vec<(String, &'static str, String)> {
    tier_review_owed_for(root, tier, environment("KARO_LANE_BATCH").as_deref())
}

// [`tier_review_owed`] for the lane's `batch`: where `review-tier` is `develop-to-main` and the lane's log
// reads `batch` a snapshot batch (`"mode": "snapshot"`, the develop-to-main tier's), one row while its review is owed (`tier-review-owed`)
// or has findings open (`tier-review-red`, its units named), since `main` moves only on a green batch, the review included. Nothing
// otherwise: no batch named (a push by hand, a tooling landing), a batch of no snapshot, another tier. The lane's runner asks the same state
// before it gates (`lane_snapshot::run::snapshot::review`), so this refuses only a push that went round it. At `staged-to-develop` the
// review is that of the correctness tier's snapshot that moved `develop` to the batch's tip ([`staged_review_owed`]).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
#[must_use]
pub fn tier_review_owed_for(
    root: &Path,
    tier: karo_lane_facts::knobs::ReviewTier,
    batch: Option<&str>,
) -> Vec<(String, &'static str, String)> {
    use karo_gate_reviews::reviews::tier_review::{self, State};
    if tier == karo_lane_facts::knobs::ReviewTier::Builder {
        return Vec::new();
    }
    let (Some(batch), Some(common)) = (batch, karo_lane_facts::knobs::common_of(root)) else {
        return Vec::new();
    };
    let lane = karo_lane::lane_log::lines_of(&karo_lane::lane_log::write::path(&common));
    let batches = karo_lane::lane_log::batches(&lane);
    let Some(first) = batches
        .iter()
        .find(|b| b.id == batch)
        .and_then(|b| b.lines.first())
        .filter(|x| x["mode"] == "snapshot")
    else {
        return Vec::new();
    };
    let row = format!("lane batch {batch}");
    if tier == karo_lane_facts::knobs::ReviewTier::StagedToDevelop {
        return staged_review_owed(&common, &lane, &first["snapshot"], row);
    }
    match tier_review::standing(&common, batch) {
        State::Green => Vec::new(),
        State::Owed => vec![(row, "tier-review-owed", format!("the develop-to-main tier's review of batch {batch} is owed - make tier-review DO=bundle BATCH={batch}, dispatch the one spec-fidelity agent it names, then make tier-review DO=record BATCH={batch} REPLY=<its reply>"))],
        red @ State::Red(_) => vec![(row, "tier-review-red", format!("batch {batch} has tier review findings open ({}) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH={batch} COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28)", red.units().join("; ")))],
    }
}

// [`tier_review_owed_for`] at `staged-to-develop`: the snapshot batch's `develop` tip `snapshot` was moved there by a correctness tier
// `moved` line of the lane's log `lane` that carried a review (its `review`, the snapshot's id). One row `row` while that review is not
// green, since the move then went round the tier's own ask. A tip no reviewed move names (a move made at another review tier, a filing)
// owes nothing.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
fn staged_review_owed(
    common: &Path,
    lane: &[serde_json::Value],
    snapshot: &serde_json::Value,
    row: String,
) -> Vec<(String, &'static str, String)> {
    use karo_gate_reviews::reviews::tier_review::{self, State};
    let moved = lane.iter().rev().find(|l| {
        l["event"] == "moved"
            && l["tier"] == "check"
            && (if l["to"].is_string() {
                &l["to"]
            } else {
                &l["snapshot"]
            }) == snapshot
    });
    let Some(id) = moved.and_then(|l| l["review"].as_str()) else {
        return Vec::new();
    };
    match tier_review::standing(common, id) {
        State::Green => Vec::new(),
        State::Owed => vec![(row, "tier-review-owed", format!("develop was moved to this batch's tip by the correctness tier's snapshot {id}, whose tier review is owed (review-tier staged-to-develop, 483 T55) - dispatch the one tier-cycle agent its owed line names, which records it with make tier-review DO=record BATCH={id} REPLY=<its reply>"))],
        red @ State::Red(_) => vec![(row, "tier-review-red", format!("develop was moved to this batch's tip by the correctness tier's snapshot {id}, whose tier review has findings open ({}) - the correctness tier answers them at its next step, by one repair's builder or, where red-promotion is search, by ejecting the changes they name (483 T55, 533 T11)", red.units().join("; ")))],
    }
}

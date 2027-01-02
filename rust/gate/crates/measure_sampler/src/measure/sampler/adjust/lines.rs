// The wait of the sampler's rule that is a setting: a row of `.settings/knobs.json`, read from the record at every sample, so that a change
// takes effect at the next one. The constant is its row's default, kept where the record does not read.
//
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler

use std::path::Path;

// The fewest seconds between two steps. The GM's start (2026-12-21): "five minutes instead of 10".
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
pub const STEP_GAP_S: u64 = 300;

// The wait as set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lines {
    // [`STEP_GAP_S`]: `step-gap-s`.
    pub gap_s: u64,
}

impl Lines {
    // At its default.
    pub const UNSET: Self = Self { gap_s: STEP_GAP_S };

    // The record's in the clone whose git common directory is `common`.
    #[must_use]
    pub fn of(common: &Path) -> Self {
        let gap_s = karo_lane::tiers::seconds(common, "step-gap-s").unwrap_or(STEP_GAP_S);
        Self { gap_s }
    }
}

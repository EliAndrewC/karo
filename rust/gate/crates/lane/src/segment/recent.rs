// The end of the lane's log, as much of it as each part of the line reads. The log holds every line since the lane began, and all the line
// asks of its text is near the end: the newest snapshot, batch and take of main, and what was written since. Read whole, the text and the
// correctness tier's lines parsed out of it held over 50 MB at every refresh (2026-12-24).
//
// PROCESS: STATUS_SEGMENT_KEPT.refresh_beside
// Each part reads its own lines, by an index that holds where they stand ([`karo_base::kept_file`]), and goes back only as far as its own
// newest line. One text for all three went back to the oldest of them: with validation held, 28 MB read at each making and the
// last 16 searched line by line several times over (S3349).

use std::path::Path;

use karo_base::kept_file::text_kept_back;

// The least of the log's end read, in bytes. A GUESS, a knob: some days of the lane's lines, so that a change's first entry into a
// snapshot or a batch, which the line's `since` gives, stands in it; one that entered before reads as entered later.
// PROCESS: GUESS
const LOG_END: u64 = 4 * 1024 * 1024;

const BATCH: &str = "\"event\":\"batch\"";
const TAKE_MAIN: &str = "\"event\":\"take-main\"";
const SNAPSHOT: &str = "\"event\":\"snapshot\"";

// What each part reads, by a text each of its lines holds.
//
// Promotion's: those [`super::promotion_line`] takes.
const PROMOTION: [&str; 2] = ["\"tier\":\"check\"", "\"event\":\"eject\""];
// Validation's: its batches' lines, and those a rebuild is told by ([`super::rebuild::MARKS`]).
// PROCESS: STATUS_SEGMENT_KEPT.refresh_beside
const VALIDATION: [&str; 4] = [
    "\"batch\":",
    super::rebuild::MARKS[0],
    super::rebuild::MARKS[1],
    super::rebuild::MARKS[2],
];
// A conflict of main's merge ([`super::stuck::Repairs::conflict`]).
const CONFLICT: [&str; 3] = [TAKE_MAIN, BATCH, "\"event\":\"declines\""];

// The lines of the log's end that each part of the line reads, oldest first.
pub(super) struct Recent {
    pub(super) promotion: String,
    pub(super) validation: String,
    pub(super) conflict: String,
}

impl Recent {
    // Those of the lane's log under `common`; nothing for a missing log.
    pub(super) fn of(common: &Path) -> Self {
        Self::back(common, LOG_END)
    }

    // [`Recent::of`] with `least` bytes of the log's end read at least: more only while a part's newest snapshot, batch or take of main,
    // which it asks for however old it is, stands further back. A batch may stand open for as long as validation is off.
    fn back(common: &Path, least: u64) -> Self {
        let log = crate::log::path(common);
        let read = |tokens: &[&str], holds: fn(&str) -> bool| {
            text_kept_back(&log, common, tokens, least, holds)
        };
        let batch = |t: &str| {
            t.lines()
                .any(|l| l.contains(BATCH) && !l.contains("\"tier\":"))
        };
        Self {
            promotion: read(&PROMOTION, |t| t.contains(SNAPSHOT)),
            validation: read(&VALIDATION, batch),
            conflict: read(&CONFLICT, |t| t.contains(TAKE_MAIN)),
        }
    }
}

// The lines of `text`, newest first.
pub(super) fn newest(text: &str) -> Vec<&str> {
    text.lines().rev().collect()
}

#[cfg(test)]
mod tests;

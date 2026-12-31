// The record of the work that stands outside `specs/`: rows that tools and the coordinating session add all day, and lists written from the
// tree. A filing of them goes onto `develop` at once, and no crate's test is run for one, so no test reads the live copy: it is given a
// fixture, or what it asks is a check of the filing.

use crate::{logs_dir, settings_dir, settings_file};

// The looks at a process decision's changes, in the decision's directory.
pub const LOOKS: &str = "measurements/looks.jsonl";

// The old and new commit ids of a rewrite of `main`'s history. They stand among the logs, but nothing adds to them: a landing reads
// them, so a project's test holds their form, and a change to one is checked as any other file's is.
const REWRITES: &str = ".tooling/logs/history-rewrite-";

// Whether `path`, from the tree's top, is such a record: a decision's looks or its `refs.json`, a log of `.tooling/logs/` (the review
// ledger among them), or the switches.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.records_laid_at_once
#[must_use]
pub fn holds(path: &str) -> bool {
    of_decision(path).is_some_and(|(_, file)| file == LOOKS || file == "refs.json")
        || (logs_dir::holds(path) && !path.starts_with(REWRITES))
        || settings_dir::named(path) == settings_file::SWITCHES
}

// The decision whose directory holds `path`, and the path within it.
#[must_use]
pub fn of_decision(path: &str) -> Option<(&str, &str)> {
    path.strip_prefix("docs/process/")?.split_once('/')
}

#[cfg(test)]
mod tests {
    use super::holds;

    // Catches a record that waits for a batch, and a file that a test does read taken for one.
    // Asserts FILING_STRAIGHT_TO_DEVELOP.records_laid_at_once.
    #[test]
    fn the_records_and_nothing_beside_them() {
        for path in [
            "docs/process/SOME_RULE/measurements/looks.jsonl",
            "docs/process/SOME_RULE/refs.json",
            ".tooling/logs/review-ledger/2026-12.md",
            ".tooling/logs/setting-trials.jsonl",
            ".settings/switches.toml",
            "docs/settings/switches.toml",
        ] {
            assert!(holds(path), "{path}");
        }
        for path in [
            "docs/process/SOME_RULE/measurements/2026-12-29/x/results.md",
            "docs/process/SOME_RULE/ident.json",
            "docs/process/SOME_RULE/x/refs.json",
            "docs/process/refs.json",
            ".tooling/templates/spec-template.md",
            ".settings/knobs.json",
            "rust/refs.json",
            ".tooling/logs/history-rewrite-301.md",
            ".tooling/logs/history-rewrite-301/00-06.md",
        ] {
            assert!(!holds(path), "{path}");
        }
    }
}

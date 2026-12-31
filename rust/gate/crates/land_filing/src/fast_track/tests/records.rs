// The records that stand outside `specs/` go onto `develop` at once as task files do: rows of looks, the review ledger, the switches.

use karo_gate_core::ci::fixtures::git;

use super::super::{records_alone, Track};
use super::{filed, on, tiers, track, DEVELOP, STAGING};

const LOOKS: &str = "docs/process/HELD_RULE/measurements/looks.jsonl";
const IDENT: &str = "docs/process/HELD_RULE/ident.json";
const LEDGER: &str = ".tooling/logs/review-ledger/2026-12.md";
const SWITCHES: &str = ".settings/switches.toml";

// The fault of check-4929: three rows of looks waited for a batch. Would catch code that `staging` is ahead by going with them.
// Asserts FILING_STRAIGHT_TO_DEVELOP.records_laid_at_once, FILING_STRAIGHT_TO_DEVELOP.own_change_alone.
#[test]
fn a_filing_of_records_goes_at_once_and_one_that_conflicts_waits() {
    let (_d, root) = tiers("fast-track-records");
    let stood = [
        (LOOKS, "{\"n\":1}\n"),
        (LEDGER, "| one |\n"),
        (SWITCHES, "a = 1\n"),
    ];
    let start = on(&root, *STAGING, &stood);
    for r in [*STAGING, *DEVELOP] {
        git(&root, &["update-ref", r, &start]);
    }
    let tip = on(&root, &start, &[("rust/x.rs", "fn x() {}\n")]);
    let rows = [
        (LOOKS, "{\"n\":1}\n{\"n\":2}\n"),
        (LEDGER, "| one |\n| two |\n"),
        (SWITCHES, "a = 2\n"),
    ];
    let said = track(&root, &tip, &rows);
    assert!(
        matches!(&said, Track::Moved { held, .. } if held.is_empty()),
        "{said:?}"
    );
    for (path, text) in rows {
        let there = git(
            &root,
            &["show", &format!("{DEVELOP}:{path}", DEVELOP = *DEVELOP)],
        );
        assert_eq!(there, text.trim_end());
    }
    assert_eq!(git(&root, &["ls-tree", *DEVELOP, "rust/x.rs"]), "");
    assert!(records_alone(&root, &start, *DEVELOP).unwrap());
    assert!(!records_alone(&root, *DEVELOP, *STAGING).unwrap());
    // `staging` ahead by a row of a hand-in's: the next row there does not merge, and waits
    let ahead = on(
        &root,
        *STAGING,
        &[(LOOKS, "{\"n\":1}\n{\"n\":2}\n{\"n\":3}\n")],
    );
    let more = "{\"n\":1}\n{\"n\":2}\n{\"n\":3}\n{\"n\":4}\n";
    let said = track(&root, &ahead, &[(LOOKS, more)]).said();
    assert!(
        said.contains("do not merge with develop's copies cleanly"),
        "{said}"
    );
}

// Would catch a decision's directory made on `develop` by its records alone, which the check of the decisions refuses.
// Asserts FILING_STRAIGHT_TO_DEVELOP.records_laid_at_once.
#[test]
fn a_record_of_a_decision_develop_lacks_waits_for_it() {
    let (_d, root) = tiers("fast-track-records-new");
    let start = git(&root, &["rev-parse", *DEVELOP]);
    let tip = on(&root, &start, &[(IDENT, "{}\n")]);
    let said = track(&root, &tip, &[(LOOKS, "{\"n\":1}\n")]).said();
    assert!(
        said.contains(&format!("develop holds no {IDENT} for {LOOKS}")),
        "{said}"
    );
    assert_eq!(git(&root, &["rev-parse", *DEVELOP]), start);
}

// The correctness tier may move `develop` over a filing before its own door does. Would catch the filing then said to wait.
// Asserts FILING_STRAIGHT_TO_DEVELOP.records_start_no_batch.
#[test]
fn a_filing_the_tier_took_first_is_said_to_be_there() {
    let (_d, root) = tiers("fast-track-records-taken");
    let start = git(&root, &["rev-parse", *DEVELOP]);
    let to = on(&root, &start, &[(LEDGER, "| one |\n")]);
    for r in [*STAGING, *DEVELOP] {
        git(&root, &["update-ref", r, &to]);
    }
    let said = filed(&root, &start, &to).unwrap();
    assert!(
        matches!(&said, Track::Moved { to: at, .. } if *at == to),
        "{said:?}"
    );
}

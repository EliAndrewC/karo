// Which crates are probed for a red unit, and which units their probes show.

use serde_json::json;

use super::*;
use crate::attribute;
use crate::place::Place;

const CRATE: &str = "rust/crate_b";

// The reds of a run whose crate `CRATE` is red in its tests, and whose output names a failing test in each of `files`.
fn reds(files: &[&str]) -> Vec<Red> {
    let at = "2026-12-30T00:00:00Z";
    let phase = json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at, "clone": "/no/tree", "crates": [CRATE]});
    let said: String = files
        .iter()
        .map(|f| format!("thread 't::one' panicked at {f}:9:5:\n"))
        .collect();
    let place = Place::read(Path::new("/no/tree"), std::slice::from_ref(&phase));
    attribute::reds(&[phase], (at, at), &place, &said)
}

// A crate's own unit and a failing test's file in it are answered by that crate, probed once; a file in no red crate by none.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_unit_is_answered_by_the_red_crate_it_names_or_lies_in() {
    let all = reds(&["crate_b/src/t.rs", "crate_c/src/t.rs"]);
    let of = |unit: &str| all.iter().find(|r| r.unit == unit).unwrap();
    let own = of("rust/crate_b test");
    let file = of("rust/crate_b/src/t.rs test");
    let other = of("rust/crate_c/src/t.rs test");
    assert_eq!(dirs(&all, &[own]), [CRATE]);
    assert_eq!(dirs(&all, &[file]), [CRATE]);
    assert_eq!(dirs(&all, &[own, file]), [CRATE]);
    assert!(dirs(&all, &[other]).is_empty());
}

// A crate's own unit stands before the change where its probe there is red in a case the snapshot is red in too, or names none; one red in
// another test alone does not, nor does one whose crate was not red.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_crate_s_unit_is_shown_by_its_probe_red_in_the_snapshot_s_own_case() {
    let said = |test: &str| format!("thread '{test}' panicked at crate_b/src/t.rs:9:5:\n");
    let all = reds(&["crate_b/src/t.rs"]);
    let own = all.iter().find(|r| r.unit == "rust/crate_b test").unwrap();
    let there = |dir: &str, now: &str| shows(own, &said("t::one"), &[(dir.into(), now.into())]);
    assert!(there(CRATE, &said("t::one")));
    assert!(there(CRATE, ""));
    assert!(!there(CRATE, &said("t::two")));
    assert!(!there("rust/crate_c", &said("t::one")));
}

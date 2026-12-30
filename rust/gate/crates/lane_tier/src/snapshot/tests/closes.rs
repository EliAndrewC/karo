// A snapshot that closes a feature with no report is held red with one owed line naming the feature and the change that closed it,
// `develop` unmoved and nothing ejected; the report filed onto `staging` moves it. No check of the tier would find it, and the push of
// `develop` to main would be the first to refuse it.

use super::*;
use crate::tier::CLOSES;

const SPEC: &str = "specs/open/features/448-y/spec.md";
const REPORT: &str = "specs/open/features/448-y/report.md";
const OPEN: &str = "# Y\n\n**Status**: Open\n";
const SHUT: &str = "# Y\n\n**Status**: Done 2026-12-22 (449 T1)\n";

fn makes(codes: &[(&'static str, i32)]) -> Make {
    Make {
        codes: codes.to_vec(),
        calls: RefCell::new(Vec::new()),
    }
}

// A world whose `develop` holds feature 448 with the spec `spec`.
fn holding(tag: &str, spec: &str) -> World {
    let w = World::new(tag);
    let sha = w.hand_in_files(&[(SPEC, spec)]);
    git(&w.root, &["update-ref", DEVELOP, &sha]);
    w
}

// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_snapshot_closing_a_feature_with_no_report_is_held_and_names_the_change_that_closed_it() {
    let w = holding("check-closes", OPEN);
    let before = w.tip(DEVELOP);
    let m = makes(&[]);
    let mut seen = None;
    w.hand_in("one.txt");
    // closed, opened again and closed: the last closing is the one named
    w.hand_in_files(&[(SPEC, SHUT)]);
    w.hand_in_files(&[(SPEC, OPEN)]);
    let closed = w.hand_in_files(&[(SPEC, SHUT)]);
    let tip = w.hand_in("two.txt");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), before, "develop moved over the closing");
    assert_eq!(w.tip(STAGING), tip, "something was ejected");
    let own = lines(&w.common);
    let run = own.iter().rfind(|l| l["event"] == "run").unwrap();
    assert_eq!(run["code"], 1);
    assert_eq!(run["red"], serde_json::json!([CLOSES]));
    let attempt = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    let by = format!(
        "== closing-owed ==\nspecs/open/features/448-y closed by {} (",
        &closed[..10]
    );
    for part in [by.as_str(), "448-y has no report.md"] {
        assert!(attempt.contains(part), "{part}: {attempt}");
    }
    // given to one builder, and then its report filed: develop moves
    assert_eq!(of(&w, "owed").len(), 1);
    w.answered("r1");
    let paid = w.hand_in_files(&[(REPORT, "# Report\n")]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), paid);
}

// A feature `develop` holds closed already is not this batch's, whatever it owes and whichever folder it stands in.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_feature_develop_holds_closed_is_not_asked_again() {
    let w = holding("check-closes-before", SHUT);
    let m = makes(&[]);
    let mut seen = None;
    let touched = w.hand_in_files(&[("specs/open/features/448-y/notes.md", "a note\n")]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), touched);
    assert!(of(&w, "owed").is_empty());
}

// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_closing_check_that_cannot_be_asked_holds() {
    let w = World::new("check-closes-unread");
    let said = super::super::closes::owing(&w.root, "no-such-commit", "HEAD", &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    let why = "what closing owes could not be asked: ";
    assert!(said[0].starts_with(why), "{said:?}");
}

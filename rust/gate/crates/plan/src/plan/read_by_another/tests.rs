use super::super::tests::{repo, run};
use super::*;

const LIST: &str = "(docs/process/question-lists/measurements.md)\n\nHow to answer: x. Asked: 1.\n\n1. **What will be decided from it?** (when: before)\n   - **Answer**: S8 waits for it.\n";
const DOCS: &str = "type: Measurement\nkind: docs/tooling";

// The standalone home of a new repository, holding S7 with the header lines `head`, its Measurement list of `sort`, and `more` in its section.
fn filed(head: &str, sort: &str, more: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let root = repo();
    let dir = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(root.join("specs/open/features")).unwrap();
    let text = format!("---\nid: S7\ntitle: a count\n{head}\nrule: 'none: a count changes no rule'\nresearch: rendering\n---\n\n### S7 (it)\n\n**Small change.** A count of folders.\n\n**Aims.** (1) no complaint (2) no amount (3) `a.log` shows the cause (4) no limit\n\n{more}\n\n### S7 Questions: Measurement, {sort} {LIST}");
    std::fs::write(dir.join("S7.md"), text).unwrap();
    (root, dir)
}

// Catches an analysis let past under the sort it was filed with, a quick count or a tool asked for the reading, an empty way out taken, and
// one briefed as a fix, as most are, let past for that.
// Asserts PLAN_REVIEWED_BEFORE_TICK.analysis_read_by_another.
#[test]
fn every_measurement_owes_the_reading_but_a_light_one_and_one_that_says_why() {
    let plain = "**Plain figure.** the size of a folder, which nothing is set by";
    // one that lands code has its plan review
    let code = "type: Measurement\nkind: local/tooling";
    let other = "type: Review\nkind: docs/tooling";
    for (head, sort, more, fix, briefed) in [
        (DOCS, "an analysis", "", true, true),
        (DOCS, "one figure", "", true, true),
        (DOCS, "two compared", "", true, true),
        (DOCS, "sort not said", "**Plain figure.** <why>", true, true),
        (DOCS, "quick count: 11", "", false, false),
        (DOCS, "one figure and a tool", "", false, false),
        (DOCS, "one figure", plain, false, false),
        (code, "one figure", "", false, true),
        (other, "one figure", "", false, true),
    ] {
        let (_root, dir) = filed(head, sort, more);
        let owes = |b| owing(&dir, &["S7".to_owned()], b).is_some();
        assert_eq!((owes(false), owes(true)), (fix, briefed), "{head} {sort}");
    }
}

// Catches a measurement's `make decide` that says no review is owed and not that another agent reads its record.
// Asserts PLAN_REVIEWED_BEFORE_TICK.analysis_read_by_another.
#[test]
fn decide_prints_the_dispatch_of_the_reader() {
    for (sort, asks) in [("two compared", true), ("quick count", false)] {
        let (root, _dir) = filed(DOCS, sort, "");
        let said = run(&root, &["decide", "standalone", "S7"]);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert!(said.stdout.contains("no plan review is owed"));
        let dispatch = "\nAGENT: analysis-read\nTREE=";
        assert_eq!(said.stdout.contains(dispatch), asks, "{}", said.stdout);
    }
}

// Catches a hand-in with no verdict, with one that blocks and is not mended, and one held though its verdict stands.
// Asserts PLAN_REVIEWED_BEFORE_TICK.analysis_read_by_another.
#[test]
fn a_measurement_is_held_until_its_verdict_stands() {
    let root = karo_os::tempdir::TempDir::new("read-by-another");
    let at = "docs/process/NO_POLLING/measurements/2026-12-30/x";
    std::fs::create_dir_all(root.join(at)).unwrap();
    let file = format!("{at}/{FILE}");
    let results = format!("{at}/results.md");
    let asked = |records: &[&str]| refusal(&root, "S7", records);
    assert_eq!(asked(&[]), None);
    let none = asked(&[&results]).unwrap();
    assert!(none.contains("no read-by-another.md stands beside its record"));
    assert!(none.contains("AGENT: analysis-read"));
    for (text, holds) in [
        ("BLOCKED\nthe figure is 7, not 9\n", true),
        ("BLOCKED\n**Mended.** <how>\n", true),
        ("looks right\n", true),
        (
            "BLOCKED\n**Mended.** the figure now says 7, as counted\n",
            false,
        ),
        ("CLEAR\n", false),
    ] {
        std::fs::write(root.join(&file), text).unwrap();
        let said = asked(&[&results, &file]);
        assert_eq!(said.is_some(), holds, "{text}");
        assert!(said.is_none_or(|s| s.contains("opens with no CLEAR")));
    }
}

// An overhaul's pieces held until its trials are over, over features a test writes.

use std::path::Path;

use super::{go_owed, waits, GO_FORM};
use crate::features::lookup::At;

const PIECE: &str = "[shape: Overhaul, rollout] [touches: none] a piece";

fn put(root: &Path, name: &str, file: &str, text: &str) {
    let d = root.join("specs/open/features").join(name);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(file), text).unwrap();
}

// Would catch: a piece let go before the rollout, the trial held with the rest, two trials at once, a task of another phase held, and a
// piece held for good once the rollout has begun or its feature is no overhaul.
// Asserts BUILDER_SCHEDULING_POLICY.wait_never_passed.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout.
#[test]
fn a_piece_waits_until_the_rollout_unless_it_is_the_trial() {
    let dir = karo_os::tempdir::TempDir::new("shape-rollout");
    let root = dir.path();
    let on = |id: &str, title: &str| waits(At::Tree(root), "600-a", (id, title)).map(|w| w.on);
    assert!(on("T01", PIECE).unwrap().contains("does not read: "));
    put(root, "600-a", "spec.md", "**Shape**: Overhaul\n");
    // no record is the first phase
    let said = on("T01", PIECE).unwrap();
    let held_2 = said.starts_with("the trials of its overhaul: 600 is still in design");
    assert!(held_2, "{said}");
    for other in [
        "a task",
        "[shape: Overhaul, trials] a mend",
        "[shape: Changeover, rollout] x",
        "[shape: no:\"why\"] x",
    ] {
        assert_eq!(on("T01", other), None, "{other}");
    }
    let record = |text: &str| put(root, "600-a", "shape.md", text);
    record("**Trial**: T3\n");
    assert_eq!(on("T03", PIECE), None);
    for line in ["T3 (the second)", "F600.T03"] {
        record(&format!("**Phase**: trials\n**Trial**: {line}\n"));
        assert_eq!(on("T03", PIECE), None, "{line}");
        assert!(on("T01", PIECE).unwrap().contains("still in trials"));
    }
    for line in ["", "T03, T04", "F601.T03"] {
        record(&format!("**Phase**: trials\n**Trial**: {line}\n"));
        assert!(on("T03", PIECE).is_some(), "{line}");
    }
    for phase in ["rollout", "over"] {
        record(&format!("**Phase**: {phase}\n"));
        assert_eq!(on("T01", PIECE), None, "{phase}");
    }
    // the phase set by hand, the GM's go still owed
    for phase in ["rollout", "over"] {
        record(&format!(
            "**Phase**: {phase}\n**Trial**: T03\n**The GM's go**:\n"
        ));
        let held = waits(At::Tree(root), "600-a", ("T01", PIECE)).unwrap();
        assert!(held.on.starts_with("the GM's go to the rollout"), "{phase}");
        assert!(held.then.contains(GO_FORM) && !held.then.contains("GATE=1"));
        assert_eq!(on("T03", PIECE), None);
    }
    put(root, "600-a", "spec.md", "**Shape**: Target\n");
    assert_eq!(on("T01", PIECE), None);
    put(root, "600-a", "spec.md", "**Shape**: Sweep\n");
    assert!(on("T01", PIECE).unwrap().contains("names no shape"));
}

// Would catch: a successor's task taken for the trial by the number it shares with the trial of the feature before it.
// Asserts BUILDER_SCHEDULING_POLICY.wait_never_passed.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout.
#[test]
fn a_trial_is_of_the_feature_whose_record_names_it() {
    let dir = karo_os::tempdir::TempDir::new("shape-rollout-after");
    let root = dir.path();
    put(
        root,
        "600-a",
        "spec.md",
        "**Shape**: Overhaul\n**Successors**: 601\n",
    );
    put(root, "601-b", "spec.md", "# X\n");
    let on = |name: &str| waits(At::Tree(root), name, ("T03", PIECE));
    put(
        root,
        "600-a",
        "shape.md",
        "**Phase**: trials\n**Trial**: T03\n",
    );
    assert_eq!(on("600-a"), None);
    assert!(on("601-b").is_some());
    put(
        root,
        "600-a",
        "shape.md",
        "**Phase**: trials\n**Trial**: F601.T03\n",
    );
    assert_eq!(on("601-b"), None);
}

// Would catch: an empty line, a day alone, words with no day or the form itself taken for the GM's go; and a go asked where they asked none.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout.
#[test]
fn the_go_is_quoted_words_with_a_day() {
    assert!(!go_owed("**Phase**: trials\n"));
    for owed in [
        "",
        "2027-01-02",
        "\"go ahead\"",
        "2027-01-02, \"\"",
        "2027-01-02, \"go",
        "2027-01-02, \"<their words>\"",
        "2027-13-02, \"go\"",
        "soon, \"go\"",
    ] {
        assert!(go_owed(&format!("**The GM's go**: {owed}\n")), "{owed}");
    }
    for given in [
        "2027-01-02, \"go ahead\"",
        "\u{201c}yes, all of them\u{201d} (the GM, 2027-01-02)",
    ] {
        assert!(!go_owed(&format!("**The GM's go**: {given}\n")), "{given}");
    }
}

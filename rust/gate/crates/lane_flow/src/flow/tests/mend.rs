// A MEND OF A RED PROMOTION, recorded by `make promotion-mend`: a batch that holds it and goes red leaves it owed, and the batch that takes
// it to `develop` closes it. On 2026-12-28 four mends that waited on `staging` were taken for the end of a standstill.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;
use karo_gate_lane_tier::mend::{cli, Ask};
use karo_lane::owed_due::mend::standing;

use super::promotion::onto_staging;
use super::repair::answered;
use super::{World, DEVELOP};

// Asserts COORDINATOR_KEPT_AWAKE.mend_owed_till_passed.
#[test]
fn a_mend_stays_owed_through_a_red_batch_and_is_closed_by_the_batch_that_passes_with_it() {
    let w = World::new("flow-promotion-mend");
    let red = |tree: &Path, _: &str| i32::from(!tree.join("notes/cure.txt").exists());
    onto_staging(&w, &["notes/one.txt"], "a change that is red");
    w.promote_by(&red);
    answered(&w, "r1");
    let mend = onto_staging(&w, &["notes/mend.txt"], "the mend");
    let answers =
        "1. rust-test, of the batch\n2. yes, in the batch\n3. rust-test green\n4. no, slower\n";
    std::fs::write(w.root.join("answers.txt"), answers).unwrap();
    let ask = Ask {
        change: mend.clone(),
        batches: "check-1".to_owned(),
        answers: "answers.txt".to_owned(),
    };
    let said = cli(&w.common, &w.root, &ask, 100);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let owed = || standing(&w.common).into_iter().map(|(_, c)| c);

    // the batch with the mend is red by another cause, and the one after it passes
    assert!(w.promote_by(&red));
    assert_eq!(owed().count(), 1);
    answered(&w, "r2");
    onto_staging(&w, &["notes/cure.txt"], "the other cause mended");
    assert!(w.promote_by(&red));
    let on = git(&w.root, &["ls-tree", "-r", "--name-only", DEVELOP]);
    assert!(on.contains("notes/mend.txt"), "{on}");
    assert_eq!(owed().count(), 0);
    let list = std::fs::read_to_string(w.common.join(karo_lane::owed_due::FILE)).unwrap();
    assert!(list.contains("passed with it"), "{list}");
}

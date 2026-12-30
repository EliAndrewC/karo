// PROMOTION'S QUICK CHECKS FIRST, THROUGH THE FLOW: T01's hand-in is on `staging` with one that fails a check of seconds. The run ends there,
// nothing compiled, and the whole of `staging` is one builder's.

use std::cell::RefCell;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::{handed, World, DEVELOP, STAGING};

pub(super) const MAKEFILE: &str =
    "check-tier:\n\t@:\nquick:\n\t@echo quick\ncompile:\n\t@cargo test\n";

// `files` committed onto `staging` in the lane's tree: the commit.
pub(super) fn staged(w: &World, files: &[(&str, &str)], subject: &str) -> String {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    for (file, text) in files {
        put(&lane, file, text);
    }
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", subject]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    w.tip(STAGING)
}

// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_hand_in_that_fails_a_check_of_seconds_ends_the_promotion_before_anything_compiles() {
    let w = World::new("flow-order");
    let makefile = staged(&w, &[("Makefile", MAKEFILE)], "900: the checks");
    git(&w.root, &["update-ref", DEVELOP, &makefile]);
    handed(&w.hand_in());
    staged(&w, &[("notes/bad.txt", "x\n")], "901: a step with no row");
    let ran = RefCell::new(Vec::new());
    let checks = ["compile", "quick"].map(str::to_owned);
    w.promote_checks(&checks, &|tree: &Path, target: &str| {
        let holds = tree.join("notes/bad.txt").exists();
        ran.borrow_mut().push((target.to_owned(), holds));
        let red = target == "quick" && holds;
        (i32::from(red), "quick: a finding\n".repeat(red.into()))
    });
    assert_eq!(ran.into_inner(), [("quick".to_owned(), true)]);
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert!(open.len() == 1 && open[0].promotion());
    assert_eq!(w.tip(DEVELOP), makefile);
}

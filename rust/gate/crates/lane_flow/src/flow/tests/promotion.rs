// THE PROMOTION: the correctness tier's promotion moves `develop` to the hand-in, and no commit of its own changes a tracked file - a merge
// it makes adds no change of its own - so the box is ticked on `develop` because the hand-in's commit is there, and the task's state has
// one writer.

use karo_gate_core::ci::fixtures::git;

use super::{ask, handed, World, DEVELOP, SPEC, STAGING};
use crate::run::bare::fake;

// The one walk of a plain hand-in through promotion. QUEUED FOR ONE STAGE AT A TIME: `make lane` reads the hand-in as promotion's until the
// promotion moves `develop` to it, and as validation's from then on. ONE RUNNER STOPPED, THE OTHER'S WORK GOES ON: validation's runner is
// stopped while the promotion checks its snapshot, and `develop` still moves to the hand-in. One command that ended both would throw the
// check in flight away.
#[test]
fn a_promotion_adds_no_change_of_its_own_outlives_validation_s_stop_and_passes_the_wait_on() {
    let w = World::new("flow-promotion");
    let waits = || ask(&["status"], &w.root).stdout;
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    let said = waits();
    assert!(said.contains(", 1 waiting (1 for promotion)\n"), "{said}");
    // a stand-in for each runner's process; the promotion itself runs here
    fake(&w.common, crate::locks::LOCK);
    fake(&w.common, karo_gate_lane_base::check_lock::LOCK);
    let moved = w.promote_during(&|| validation_alone_stops(&w));
    let _ = ask(&["stop", "--now", "--tier", "check"], &w.root);
    assert!(moved);
    let said = waits();
    assert!(said.contains(", 1 waiting (1 for validation)\n"), "{said}");
    let develop = w.tip(DEVELOP);
    // develop holds the hand-in
    git(
        &w.root,
        &["merge-base", "--is-ancestor", &hand_in, &develop],
    );
    // and no commit of the promotion's own changes a tracked file: develop's tree is the hand-in's
    let own = git(&w.root, &["diff", "--name-only", &hand_in, &develop]);
    assert_eq!(own, "", "the promotion's own change on develop");
    // the box ticked on develop, by the hand-in's own commit
    assert!(w.ticked_at(&develop, "T01"), "{}", w.tasks_at(&develop));
    assert!(w.ticked_at(&hand_in, "T01"), "{}", w.tasks_at(&hand_in));
}

// A stop that names no tier, asked while the promotion's check runs, stops nothing and names that check; validation's own stop ends its
// runner alone.
fn validation_alone_stops(w: &World) {
    let asked = ask(&["stop", "--now"], &w.root);
    assert_eq!(asked.code, 2);
    let words = &asked.stderr;
    assert!(words.contains("TIER=check, promotion: check-"), "{words}");
    assert!(
        words.contains(" (checking), 0 min in: thrown away"),
        "{words}"
    );
    assert!(crate::locks::held(&w.common));
    let said = ask(&["stop", "--now", "--tier", "lane"], &w.root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!crate::locks::held(&w.common));
    assert!(karo_gate_lane_base::check_lock::holder(&w.common).is_some());
}

// `files` committed onto `staging` in the lane's tree: the commit.
pub(super) fn onto_staging(w: &World, files: &[&str], subject: &str) -> String {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    for f in files {
        karo_gate_core::ci::fixtures::put(&lane, f, &format!("{subject}\n"));
    }
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", subject]);
    let sha = git(&lane, &["rev-parse", "HEAD"]);
    git(&lane, &["update-ref", STAGING, &sha]);
    sha
}

// MAIN IN CONFLICT WITH `staging`: the tier files the taking's repair and goes on promoting, so its builder is on the critical path only
// once the lane declines to form a batch for that main.
#[test]
fn the_builder_of_main_s_conflict_is_on_the_critical_path_once_validation_stands_for_it() {
    use karo_lane::lane_log::{promotion::awaited, write};
    let w = World::new("flow-promotion-main-conflict");
    let lane = w.lane();
    let edit = |text: &str| {
        std::fs::write(lane.join("a.txt"), text).unwrap();
        git(&lane, &["commit", "-qam", text]);
    };
    edit("main's own");
    git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin"]);
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    edit("staging's own");
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    assert!(w.promote(), "promotion goes on without main");
    let entries = write::repairs(&w.common);
    let repair = entries[0]["repair"].as_str().unwrap().to_owned();
    super::repair::held_as(&w, ("main", &repair), Some(&repair));
    assert_eq!(awaited(&w.common, &w.tree), None, "nothing waits for it");
    let main = w.tip("origin/main");
    let why = format!("a taking of origin/main {} is in flight", &main[..10]);
    let line = serde_json::json!({"why": why, "at": 1.0});
    write::append(&w.common, "2026-12-20T01:43:06Z", "declines", &line).unwrap();
    assert_eq!(awaited(&w.common, &w.tree), Some(repair));
}

// A PLAN STUB REPEATED ON `develop` AND `staging`: crossed changes can leave one stub several times, the same bytes, on both. A section put
// onto `develop` by `make develop-fix` while the next snapshot runs meets the snapshot's own beside it, and the green is promoted, the stub
// there once.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_is_promoted_over_a_plan_stub_repeated_on_both_sides() {
    let w = World::new("flow-promotion-repeated-stub");
    handed(&w.hand_in());
    let path = format!("{SPEC}/plan.md");
    let stub = "\n### T02 (<why>)\n\n- fill me\n";
    let planned = |on: &str, more: &str| {
        git(&w.tree, &["checkout", "-q", "--detach", on]);
        let text = format!("{}{}{more}", super::PLAN, stub.repeat(3));
        karo_gate_core::ci::fixtures::put(&w.tree, &path, &text);
        git(&w.tree, &["add", &path]);
        git(&w.tree, &["commit", "-qm", "900: a plan section"]);
        git(&w.tree, &["rev-parse", "HEAD"])
    };
    let staged = |more: &str| {
        let to = planned(STAGING, more);
        git(&w.root, &["update-ref", STAGING, &to]);
        to
    };
    staged("");
    let before = w.tip(DEVELOP);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING), "the repeats on both");
    // what the look at finished tasks reads of a move (`pace/promotion.rs`)
    let lines = crate::log::read(&w.common);
    let moved = lines.iter().rfind(|l| l["event"] == "moved").unwrap();
    let ends = (moved["from"].as_str(), moved["snapshot"].as_str());
    assert_eq!(ends, (Some(&*before), Some(&*w.tip(STAGING))));
    let three = "\n### T03 (three)\n\n- the snapshot's\n";
    staged(three);
    // a file beside it that is no record, or no batch would run
    karo_gate_core::ci::fixtures::put(&w.tree, "docs/beside.md", "beside\n");
    git(&w.tree, &["add", "docs/beside.md"]);
    git(&w.tree, &["commit", "-qm", "900: a page beside it"]);
    let snapshot = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &snapshot]);
    assert!(w.promote_during(&|| {
        let four = "\n### T04 (four)\n\n- put there\n";
        let fix = staged(&format!("{three}{four}"));
        put_on_develop(&w, &fix, &planned(DEVELOP, four));
    }));
    let develop = w.tip(DEVELOP);
    git(
        &w.root,
        &["merge-base", "--is-ancestor", &snapshot, &develop],
    );
    let plan = git(&w.root, &["show", &format!("{develop}:{path}")]);
    let held = |head: &str| plan.matches(head).count();
    assert_eq!(
        ["### T02 (", "### T03 (", "### T04 ("].map(held),
        [1, 1, 1],
        "{plan}"
    );
}

// `c`, the change `fix` of `staging` on `develop`'s tip, put onto `develop` as `make develop-fix` puts it.
fn put_on_develop(w: &World, fix: &str, c: &str) {
    let d = w.tip(DEVELOP);
    let (swap, _) = karo_gate_land_filing::fast_track::put(&w.root, &d, fix, c).unwrap();
    assert!(matches!(swap, karo_gate_land_base::branches::Swap::Moved));
}

// A `[blocking]` HAND-IN WITH A MECHANISM NO AUDIT ENTRY NAMES: promoted onto `develop`, and not offered to main by the direct route, which
// asks the audit register first; with its entry in, the route comes to its push (this world's refuses every one).
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing.
#[test]
fn a_blocking_hand_in_with_no_audit_entry_is_promoted_and_kept_off_main() {
    let w = World::new("flow-direct-audit");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::tasks(&lane, "specs/open/features/901-b", &["T09 a later one"]);
    let blocking = |task: &str, file: &str, text: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        // T01's file stays beside T02's, so that the route still reads it as blocking
        let done = format!("{task} [blocking] the lane is broken");
        karo_gate_core::ci::fixtures::tasks_done(&lane, "specs/open/features/901-b", &[&done]);
        karo_gate_core::ci::fixtures::put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", &format!("901 {task}: the work")]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
        let done = serde_json::json!({"utc": "2026-12-25T00:00:00Z", "event": "done", "tree": "t",
            "detail": format!("901 {task}"), "commit": git(&lane, &["rev-parse", "HEAD"]), "handed_in": true});
        let log = w.common.join(karo_text::names::POOL_LOG);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{text}{done}\n")).unwrap();
        assert!(w.promote_by(&|_, _| 0));
        assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
        let lines = crate::log::read(&w.common).to_vec();
        let direct = lines.iter().rfind(|l| l["event"] == "direct").unwrap();
        assert_eq!(direct["pushed"], false);
        direct["why"].as_str().unwrap().to_owned()
    };
    let why = blocking("T01", ".claude/agents/new-check.md", "a\n");
    assert!(why.contains("new-check") && why.contains("audit"), "{why}");
    let entry = "---\nkind: adopted\ntitle: t\nfor: f\nmeasured: 2026-12-18\nmeasurement: m\ncommand: c\nfalsifier: f\nthreshold: t\ncost: c\nlast-audited: never\ncadence-days: 7\ncovers: .claude/agents/new-check.md\n---\nWhy.\n";
    let why = blocking("T02", "docs/process/audits/new-check.md", entry);
    assert!(why.contains("the flow test pushes nothing"), "{why}");
}

// A `[blocking]` HAND-IN BUILT ON AN ORDINARY ONE, ANOTHER `[blocking]` ONE AFTER IT: the first cannot go to main alone and is named
// `stuck`; the second is offered to main all the same (this world's push refuses every one).
// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
#[test]
fn a_blocking_hand_in_that_cannot_go_to_main_alone_does_not_keep_back_the_next() {
    let w = World::new("flow-direct-passed-over");
    let lane = w.lane();
    let handed = |task: &str, tag: &str, file: &str, text: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        let done = format!("{task} {tag}the lane is broken");
        karo_gate_core::ci::fixtures::tasks_done(&lane, "specs/open/features/901-b", &[&done]);
        karo_gate_core::ci::fixtures::put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", &format!("901 {task}: the work")]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
        let commit = git(&lane, &["rev-parse", "HEAD"]);
        let done = serde_json::json!({"utc": "2026-12-28T00:00:00Z", "event": "done", "tree": "t",
            "detail": format!("901 {task}"), "commit": commit, "handed_in": true});
        let log = w.common.join(karo_text::names::POOL_LOG);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{text}{done}\n")).unwrap();
        commit
    };
    let promoted = || {
        assert!(w.promote_by(&|_, _| 0));
        assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
        let lines = crate::log::read(&w.common).to_vec();
        lines
            .iter()
            .rfind(|l| l["event"] == "direct")
            .unwrap()
            .clone()
    };
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::tasks(&lane, "specs/open/features/901-b", &["T09 a later one"]);
    handed("T01", "", "both.txt", "a\n");
    let built_on = handed("T02", "[blocking] ", "both.txt", "a\nb\n");
    let l = promoted();
    assert_eq!(l["stuck"], serde_json::json!([built_on]), "{l}");
    assert!(l["picked"].is_null(), "{l}");
    handed("T03", "[blocking] ", "alone.txt", "c\n");
    let l = promoted();
    assert_eq!(l["stuck"], serde_json::json!([built_on]), "{l}");
    assert!(l["picked"].is_string(), "{l}");
    let why = l["why"].as_str().unwrap();
    assert!(why.contains("the flow test pushes nothing"), "{why}");
}

// A HAND-IN THAT CLOSES ANOTHER FEATURE BY ITS STATUS LINE is handed in unasked, and held at the promotion, which names it: `develop` stays
// until that feature's report is on `staging`.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_hand_in_that_closes_another_feature_with_no_report_is_held_at_the_promotion_and_named() {
    let w = World::new("flow-promotion-closes");
    let was = w.tip(DEVELOP);
    let (spec, report) = (
        "specs/open/features/901-shut/spec.md",
        "specs/closed/features/901-shut/report.md",
    );
    let shut = "# Shut\n\n**Status**: Done 2026-12-22 (900 T01)\n\n**Affects**: tooling\n";
    karo_gate_core::ci::fixtures::put(&w.tree, spec, shut);
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), was);
    assert_eq!(w.tip(STAGING), hand_in, "nothing ejected");
    let lines = crate::log::read(&w.common).to_vec();
    let run = lines.iter().rfind(|l| l["event"] == "run").unwrap();
    let said = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    let by = format!(
        "specs/closed/features/901-shut closed by {} (",
        &hand_in[..10]
    );
    for part in [by.as_str(), "901-shut has no report.md"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    // the promotion's one repair, answered, and the report filed
    super::repair::answered(&w, "r1");
    onto_staging(&w, &[report], "901: its report");
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// THE TESTS LEFT UNRUN: `develop`'s kept tool does not know `rust test`'s words, and promotion compiles none. The hand-in is promoted all the
// same, the session is owed one line, and the next promotion tests from where `develop` stood before it.
#[test]
fn a_hand_in_promoted_with_its_tests_left_is_tested_by_the_next_promotion() {
    let w = World::new("flow-promotion-untested");
    let before = w.tip(DEVELOP);
    handed(&w.hand_in());
    let left = "karo-gate.sh: not run in promotion: 'rust test --own develop' - develop's kept karo-rust has no \"--own\"\n";
    w.promote_check("rust-changed", &|_, _| (0, left.to_owned()));
    let first = w.tip(DEVELOP);
    assert_ne!(first, before);
    let owed = crate::log::read(&w.common);
    let owed: Vec<_> = owed.iter().filter(|l| l["why"] == "untested").collect();
    assert_eq!(owed.len(), 1, "{owed:?}");
    onto_staging(&w, &["notes/next.txt"], "the next change");
    let asked = std::cell::RefCell::new(Vec::new());
    w.promote_check("rust-changed", &|_, target| {
        asked.borrow_mut().push(target.to_owned());
        (0, String::new())
    });
    assert_eq!(
        asked.into_inner(),
        [format!("rust-changed RUST_OWN={before}")]
    );
    assert_ne!(w.tip(DEVELOP), first);
}

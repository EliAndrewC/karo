// At `review-tier` `staged-to-develop` the correctness tier asks each snapshot's tier review (at `develop-to-main` alone the
// snapshot batch asks it, `lane_snapshot/src/run/snapshot/review.rs`): its bundle and one `owed` line at the snapshot, its checks
// run beside it, `develop` held until the reply is recorded green. A red reply is one builder's, as any red is.

use super::*;

// The clone's record at `review-tier` `staged-to-develop`.
pub(super) fn staged_to_develop(w: &World) {
    let home = karo_lane_facts::knobs::clone_of(&w.common);
    karo_os::testkit::knobs::write(&home, r#"{"review-tier": {"state": "staged-to-develop"}}"#);
}

fn green() -> Make {
    Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    }
}

#[test]
fn at_staged_to_develop_a_green_snapshot_holds_develop_until_its_review_is_recorded() {
    let w = World::new("check-review-held");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let before = w.tip(DEVELOP);
    let s = w.hand_in("b.txt");
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    // develop does not move before the review is answered
    assert_eq!(w.tip(DEVELOP), before, "develop moved with its review owed");
    let owed = of(&w, "owed");
    let review: Vec<&Value> = owed.iter().filter(|l| l["review"].is_string()).collect();
    assert_eq!(review.len(), 1, "{owed:?}");
    assert_eq!(review[0]["batch"], "check-1");
    assert_eq!(review[0]["changes"], serde_json::json!([s]));
    assert!(std::path::Path::new(review[0]["review"].as_str().unwrap()).is_file());
}

// The reply `text` recorded for snapshot `id` as the `tier-cycle` agent records it: `make tier-review DO=record BATCH=<id>
// REPLY=<file>`, which reads the snapshot's changes from its `owed` line.
pub(super) fn record(w: &World, id: &str, text: &str) -> String {
    let reply = w.common.join(format!("{id}.reply"));
    std::fs::write(&reply, text).unwrap();
    let tree = karo_lane_facts::knobs::clone_of(&w.common);
    let args = ["record", id, reply.to_str().unwrap()];
    let r = crate::review::cli(&args, &w.common, &tree, "2026-12-13T10:00:00Z");
    assert_eq!(r.code, 0, "{} {}", r.stdout, r.stderr);
    r.stdout
}

#[test]
fn a_held_snapshot_waits_while_owed_and_moves_develop_once_its_review_is_clear() {
    let w = World::new("check-review-clear");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let s = w.hand_in("b.txt");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(events(&w), ["snapshot", "owed", "run", "review-held"]);
    // owed: a later hand-in is not snapshotted while the hold stands, nothing run
    w.hand_in("c.txt");
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(m.calls.borrow().len(), 2);
    assert_eq!(of(&w, "snapshot").len(), 1);
    assert!(record(&w, "check-1", "VERDICT: CLEAR\n").contains("CLEAR - recorded"));
    // the reply green: develop moved to the held snapshot, its `moved` line naming the review, the refresh started
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(develop_at(&w), s);
    let moved = of(&w, "moved");
    assert_eq!(moved[0]["id"], "check-1");
    assert_eq!(moved[0]["review"], "check-1");
    assert_eq!(refreshes(&w), 1);
    // the hold ended: the next step takes the later hand-in as snapshot check-2, its own review owed
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let owed = of(&w, "owed");
    assert_eq!(owed.last().unwrap()["batch"], "check-2");
}

#[test]
fn at_another_tier_the_correctness_tier_asks_no_review() {
    let w = World::new("check-review-none");
    let m = green();
    let mut seen = None;
    w.hand_in("a.txt");
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    assert!(of(&w, "owed").is_empty());
    assert!(of(&w, "moved")[0]["review"].is_null());
}

// A snapshot frozen before the switch to `staged-to-develop` and green after it owes its review before it moves `develop`: the knob
// is read again at the move.
#[test]
fn a_snapshot_frozen_before_the_switch_owes_its_review_before_it_moves_develop() {
    let w = World::new("check-review-switch");
    let before = w.tip(DEVELOP);
    let s = w.hand_in("b.txt");
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    // the switch made while the snapshot's checks run
    let make = |_: &Path, _: &str, _: &Path| {
        staged_to_develop(&w);
        0
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap();
    assert_eq!(w.tip(DEVELOP), before);
    assert_eq!(events(&w), ["snapshot", "run", "owed", "review-held"]);
    assert_eq!(of(&w, "owed")[0]["changes"], serde_json::json!([s]));
}

// A blocking hand-in's prefix run green at `staged-to-develop` is held for its review: the step ends there, the whole tip not run
// and `develop` unmoved until the reply is read.
#[test]
fn a_blocking_prefix_held_for_its_review_runs_nothing_more() {
    use super::direct::{handed_in, stepped, world, BLOCKING};
    let (w, _origin) = world("check-review-first");
    staged_to_develop(&w);
    let before = w.tip(DEVELOP);
    handed_in(&w, "T02", "T02 an ordinary task", "x.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T07", "T07 another ordinary task", "z.txt");
    assert!(stepped(&w, &|_, _| 0, &no_push, &no_mirror));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 1, "{snaps:?}");
    assert_eq!(snaps[0]["snapshot"], b.as_str());
    assert_eq!(of(&w, "review-held").len(), 1);
    assert_eq!(w.tip(DEVELOP), before);
}

// Would catch a review asked of a chain with nothing to read: a change that was ejected and its revert.
#[test]
fn a_chain_with_nothing_to_review_owes_none() {
    let w = World::new("check-review-empty");
    staged_to_develop(&w);
    let b = w.hand_in("b.txt");
    let side = w.root.with_file_name("hand");
    git(&side, &["revert", "--no-edit", &b]);
    let revert = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &revert]);
    crate::tier::line(&w.common, "eject", &serde_json::json!({"change": b})).unwrap();
    let out = serde_json::json!({"branch": STAGING, "reverted": b, "to": revert});
    crate::tier::line(&w.common, "revert", &out).unwrap();
    assert!(one_step(&w, &green(), 0.0, 100.0, &mut None));
    assert!(of(&w, "owed").is_empty());
    assert_eq!(develop_at(&w), revert);
}

// A snapshot held for its review whose green then does not merge with a filing ends its hold as it is kept, so the tier is not
// stopped at it; the promotion tried again names the review.
#[test]
fn a_held_green_that_cannot_merge_with_a_filing_ends_its_hold_and_is_kept() {
    const NOTE: &str = "specs/open/features/451-x/note.md";
    let w = World::new("check-review-kept");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let before = w.tip(DEVELOP);
    w.hand_in(NOTE);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    record(&w, "check-1", "VERDICT: CLEAR\n");
    let side = w.root.with_file_name("filing");
    let at = side.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, &before],
    );
    let file = |text: &str| {
        commit(&side, NOTE, text);
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", DEVELOP, &sha]);
    };
    file("filed\n");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(of(&w, "review-released")[0]["kept"], true);
    // the hold ended: the next step waits on develop alone, and runs nothing
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    file("x\n");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(of(&w, "moved")[0]["review"], "check-1");
    assert_eq!(of(&w, "snapshot").len(), 1);
}

// Would catch a finding that ejects its change where a red is one builder's, a repair whose builder cannot read what was found, and a
// snapshot run again beside that builder. One finding is on a change of the chain, the other on a commit no ejection takes out.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_red_review_is_one_builder_s_and_ejects_nothing() {
    let w = World::new("check-review-whole");
    let home = karo_lane_facts::knobs::clone_of(&w.common);
    let staged = r#"{"review-tier": {"state": "staged-to-develop"}}"#;
    karo_os::testkit::knobs::write(&home, staged);
    let m = green();
    let before = w.tip(DEVELOP);
    w.hand_in("a.txt");
    let b = w.hand_in("b.txt");
    one_step(&w, &m, 0.0, 100.0, &mut None);
    let on = |c: &str, what: &str| {
        let c = &c[..10];
        format!("FINDING {c} | {what} | dependent: no | occurred: yes | {what} is wrong\n")
    };
    let reply = w.common.join("whole.reply");
    let text = format!(
        "{}{}VERDICT: FINDINGS\n",
        on(&b, "redo"),
        on(&before, "scope")
    );
    std::fs::write(&reply, text).unwrap();
    let args = ["record", "check-1", reply.to_str().unwrap(), &b, &before];
    let r = crate::review::cli(&args, &w.common, &home, "2026-12-30T10:00:00Z");
    assert_eq!(r.code, 0, "{} {}", r.stdout, r.stderr);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut None));
    super::whole::unsearched(&w);
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1);
    assert!(open[0].promotion());
    assert_eq!(open[0].batch, "check-1");
    assert_eq!(open[0].units, ["review f1 redo", "review f2 scope"]);
    let entry = &crate::repairs::read(&w.common)[0];
    let output = std::fs::read_to_string(entry["attempt"].as_str().unwrap()).unwrap();
    for (id, commit, what) in [("f1", &b, "redo"), ("f2", &before, "scope")] {
        let told = format!(
            "tier review finding {id} on {}: {what} is wrong\n",
            &commit[..10]
        );
        assert!(output.contains(&told), "{output}");
    }
    let released = &of(&w, "review-released")[0];
    assert_eq!(released["spent"], true);
    // the changes the builder's mend is told apart from
    assert_eq!(released["told"], of(&w, "owed")[0]["changes"]);
    // nothing runs while the repair is open
    let ran = m.calls.borrow().len();
    w.hand_in("c.txt");
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut None));
    assert_eq!(m.calls.borrow().len(), ran);
    assert_eq!(w.tip(DEVELOP), before);
}

// A red at the develop-to-main tier under a snapshot, on real git. No description stands in for what it shows: the candidate made
// again without the change held out, which is fixed on top and never reverted since develop holds it, `staging` keeping its code, and
// the push. The batch's other roads are crossed on the git in memory, in `tests/batches.rs`.
// Every other decision is a unit test's, in `rust/gate/crates/lane_snapshot/src/run/snapshot/`: `red/step`, `red/bisect`,
// `red/tests`, `out/step`, `tests`.

use super::*;
use karo_gate_lane_base::lines::MODE;
use karo_text::builder_pool::{self, Started, Tree};

fn ancestor(w: &World, old: &str, new: &str) -> bool {
    karo_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&w.clone)
            .args(["merge-base", "--is-ancestor", old, new]),
    )
    .unwrap()
    .status
    .success()
}

#[test]
fn a_placed_red_holds_its_change_out_fixed_on_top_and_staging_keeps_it() {
    let w = world("lane-snapshot-placed");
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    // a hand-in that reached staging after the snapshot: it stays there through the ejection
    let staging_only = {
        let develop = tip(&w, "refs/heads/develop");
        let s = w.on_develop("T03", "c.txt", "c\n");
        git(&w.clone, &["update-ref", "refs/heads/develop", &develop]);
        s
    };
    std::fs::write(w.common.join("phase-T02"), super::super::PHASE).unwrap();
    // a builder's tree started on develop's tip, which holds the change
    let other = w.dir.path().join("pool-t09");
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: other.clone(),
        feature: "461".to_owned(),
        tasks: vec!["T09".to_owned()],
        since: "2026-11-29T00:00:00Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let start = Started {
        start: "develop".to_owned(),
        base: two.clone(),
    };
    builder_pool::set_started(&w.common, &other, &start).unwrap();
    let staging_before = tip(&w, "refs/heads/staging");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // `develop` frozen as one batch of its changes in the chain's order, `staging`'s later one not among them
    let formed = &of(&w, "batch")[0];
    assert_eq!(
        (&formed["mode"], &formed["snapshot"], &formed["changes"]),
        (&json!(MODE), &json!(two), &json!([one, two]))
    );
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(two));
    // develop holds the change, so nothing is reverted on staging or the candidate - it is held out of the candidate and fixed on
    // top by its integrate repair
    assert_eq!(ejects[0]["why"], "red");
    assert!(of(&w, "revert").is_empty());
    assert_eq!(of(&w, "held-out")[0]["held"], json!([two]));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["why"], "on-top");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one]));
    assert_eq!(landed[0]["ejected"], json!([two]));
    assert_eq!(w.origin_holds("a.txt"), "a");
    // the landing ticks nothing, main is held by `staging` after it, and of the done refs the landed change's alone is gone
    let boxes = main_boxes(&w);
    assert!(
        boxes.contains("- [ ] T01 ") && boxes.contains("- [ ] T02 "),
        "{boxes}"
    );
    assert!(w.holds_main("refs/heads/staging"));
    assert!(!w.refs().contains("461-T01") && w.refs().contains("461-T02"));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", "lib/two/x.rs"));
    // staging moved forward only, the change's code still on it for the fix on top
    let staging = tip(&w, "refs/heads/staging");
    assert!(ancestor(&w, &staging_before, &staging));
    assert!(tree_holds(&w, &staging, "lib/two/x.rs"));
    assert!(tree_holds(&w, &staging, "c.txt"));
    assert!(ancestor(&w, &staging_only, &staging));
    // a `built-on-refused` line at an ejection, which only an older batch wrote, is answered at that tree's hand-in; this ejection
    // writes none
    let pool = || log::lines_of(&w.common.join(karo_text::names::POOL_LOG));
    let refused = |at: &str| -> Vec<Value> {
        pool()
            .into_iter()
            .filter(|x| x["event"] == "built-on-refused" && x["at"] == at)
            .collect()
    };
    assert!(refused("eject").is_empty());
    let old = json!({"utc": "2026-11-29T00:30:00Z", "event": "built-on-refused", "at": "eject", "tree": other,
                     "detail": "461 T09", "base": two, "change": two, "batch": "lane-0"});
    let done = json!({"utc": "2026-11-29T01:00:00Z", "event": "done", "handed_in": true, "base": "start", "tree": other,
                      "detail": "461 T09", "commit": one});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, format!("{text}{old}\n{done}\n")).unwrap();
    step(&l).unwrap();
    step(&l).unwrap();
    let at_hand_in = refused("hand-in");
    assert_eq!(at_hand_in.len(), 1);
    assert_eq!(at_hand_in[0]["commit"], json!(one));
}

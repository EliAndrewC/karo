// The holds on a task that no log tells of afterwards, each read by itself.

use super::left_rest::handed_in;
use super::*;
use crate::builder_queue::policy::other_hold::of;

// Would catch: a count that took in a task held by one of these read as good, since nothing told the log of the line that it was held; and a
// task nothing holds told as held.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each hold is a file of a feature, and the parked stages are a program's answer, started here.
#[test]
fn each_hold_no_log_tells_of_is_read() {
    let (_dir, clone) = handed_in(
        "other-hold",
        "- [ ] T01 ruled\n- [ ] T02 phase: homesteads\n- [ ] T03 a question\n- [ ] T04 [shape: Overhaul, rollout] a piece\n- [ ] T05 plain\n",
        &[],
    );
    let feature = clone.join("specs/open/features/462-efficiency-backlog");
    let ruling = |what: &str| {
        let row = format!("{{\"trigger\": \"ask:set-down-462-x\", \"ruling\": \"continue\", \"utc\": \"2026-11-29T00:00:00Z\", \"what\": \"{what}\"}}\n");
        put(&feature.join("arbiter.jsonl"), &row);
    };
    ruling("Do not start T01");
    crate::testkit::parks(
        &clone,
        "printf 'phase: homesteads\\tthe stage homesteads is parked\\n'",
    );
    let asked =
        "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"may it go? (T03)\"}\n";
    put(&feature.join("gm-review.jsonl"), asked);
    put(&feature.join("spec.md"), "**Shape**: Overhaul\n");
    put(&feature.join("shape.md"), "**Phase**: trials\n");
    let held = |task: &str| of(&clone, &format!("462 {task}"));
    assert_eq!(held("T01").unwrap(), "a ruling holds it by name");
    assert!(held("T02")
        .unwrap()
        .contains("the stage homesteads is parked"));
    assert!(held("T03").unwrap().contains("GM"));
    assert!(held("T04").unwrap().contains("trials"));
    assert_eq!(
        (
            held("T05"),
            held("T99"),
            of(&clone, "999 T1"),
            of(&clone, "r1")
        ),
        (None, None, None, None)
    );
    ruling("Set 462 down now");
    assert!(held("T05").unwrap().contains("ask:set-down-462-x"));
}

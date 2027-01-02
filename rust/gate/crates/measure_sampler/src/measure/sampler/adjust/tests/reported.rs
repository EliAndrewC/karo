// What a sample reports and no step answers: the host's io, the build-slot waits, another container's load and a lowered memory limit.
// The compilers fill the memory, and a lowered limit lowers their places; no build of ours was measured slower for another container or
// for the host's io, and `count_recorded` lets no wait send a count back.

use serde_json::json;

use super::super::{Adjuster, PIDS_UP_S};
use super::{append, pool_with, wait_line, GIB};
use karo_lane::builder_auto;

// Would catch any of the four put back among those that decide, as the step of 2026-12-30T00:03Z for a lowered limit, or left out of
// what a step records.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn no_other_reading_steps_the_count_down_or_holds_it_low_and_each_stands_in_a_step_s_figures() {
    let dir = karo_os::tempdir::TempDir::new("adjust-reported");
    let common = dir.join("git");
    pool_with(&common, &["c-t1"]);
    // 2026-11-26T12:00:00Z
    let t: u64 = 1_795_694_400;
    let row = |slots: u64| {
        json!({"held": ["461 T1"], "host": {"io_full": [0.0, 0.0, 13.6]},
            "others": [{"id": "d0f463e1a723", "io_full": [24.5, 6.95, 4.25], "cpu_cores": 11.0}],
            "max": 10 * GIB, "shared": {"max": 8 * GIB, "used": 7 * GIB},
            "mem_use": {"used": 7 * GIB, "max": 8 * GIB, "from": "shared"},
            "pids": {"current": slots, "max": 2048}})
    };
    let mut a = Adjuster::new();
    assert_eq!(a.after(&common, &mut row(300), t, 5, 60), None);
    // a sample a minute, and one tree waiting on a build slot throughout
    append(
        &common.join("karo-events/461-landing-lane.jsonl"),
        &wait_line(
            "c-t1",
            "2026-11-26T12:00:00Z",
            "2026-11-26T12:40:00Z",
            false,
        ),
    );
    let mut said = Vec::new();
    for i in 1..=2 * PIDS_UP_S / 60 {
        // the process slots short at one sample alone: the only step down there is
        let mut row = row(if i == 5 { 1500 } else { 300 });
        said.extend(a.after(&common, &mut row, t + i * 60, 5, 60));
    }
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("builders 5 -> 4 (ceiling 5): the container's process slots"));
    assert!(said[1].contains("builders 4 -> 5 (ceiling 5): process slots under 0.7"));
    let figures = &builder_auto::record(&common).unwrap()["figures"];
    assert_eq!(figures["host"]["io_full"][2], 13.6);
    assert_eq!(figures["others"][0]["cpu_cores"], 11.0);
    assert_eq!(figures["limit"], 8 * GIB);
    assert!(figures["slot_wait"]["per_tree_hour"].as_f64().unwrap() > 50.0);
}

// The step up goes the whole way: once the process slots have cleared, the count returns to the ceiling in one step. One builder a gap
// took five gaps to go from 3 to 8 after a lifted memory cap.

use serde_json::json;

use super::super::{decide_rule, Adjuster, Deciding, Last, PIDS_UP_S, STEP_GAP_S};
use super::{hist, row};
use karo_lane::builder_auto;

const NOW: u64 = 10_000;

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_count_climbs_the_whole_way_and_the_knob_bounds_one_step_up() {
    let h = hist(NOW, PIDS_UP_S, |_| 300);
    let to = |climb, count| {
        let deciding = Deciding {
            climb,
            ..Deciding::ALL
        };
        decide_rule(&h, count, 8, None, 10, deciding).map(|s| s.to)
    };
    assert_eq!((to(0, 3), to(1, 4), to(3, 4)), (Some(8), Some(5), Some(7)));
    // never past the ceiling
    assert_eq!((to(3, 7), to(0, 8), to(0, 9)), (Some(8), None, None));
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_step_down_waits_for_no_gap_after_a_step_up_and_for_one_after_a_step_down() {
    let short = hist(NOW, PIDS_UP_S, |at| if at == NOW { 1500 } else { 300 });
    let quiet = hist(NOW, PIDS_UP_S, |_| 300);
    let to = |h: &[_], count, ago, up| {
        let last = Some(Last { at: NOW - ago, up });
        decide_rule(h, count, 8, last, 10, Deciding::ALL).map(|s| s.to)
    };
    assert_eq!(to(&short, 8, 10, true), Some(7));
    assert_eq!(to(&short, 8, STEP_GAP_S - 10, false), None);
    assert_eq!(to(&short, 8, STEP_GAP_S, false), Some(7));
    // a step up waits for the gap after either
    for up in [true, false] {
        assert_eq!(to(&quiet, 3, STEP_GAP_S - 10, up), None);
        assert_eq!(to(&quiet, 3, STEP_GAP_S, up), Some(8));
    }
}

// The sampler itself: the record's step read as up or down, and the knob read from the clone's record. The record is an older one, its
// steps owed to readings that step nothing any more: would catch a count left low for good by a reason that no reading clears.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_sampler_climbs_by_the_recorded_knob_from_an_older_record_and_steps_down_at_the_next_sample()
{
    let dir = karo_os::tempdir::TempDir::new("adjust-climb");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let home = karo_lane_facts::knobs::clone_of(&common);
    let knob = json!({"step-up-builders": {"state": "4", "why": "w", "who": "E", "utc": "2026-12-23T13:00:00Z"}});
    karo_os::testkit::knobs::write(&home, &knob.to_string());
    let at0: u64 = 1_797_600_000;
    std::fs::write(
        builder_auto::path(&common),
        json!({"count": 3, "ceiling": 8, "at": at0 - STEP_GAP_S, "from": 4, "why": "w", "owed": {"mem": 2, "pids": 0, "busy": 3}, "mem_owed": 2}).to_string(),
    )
    .unwrap();
    let mut a = Adjuster::new();
    a.hist = hist(at0 - 10, PIDS_UP_S, |_| 300);
    let count = || builder_auto::record(&common).unwrap()["count"].as_u64();
    a.after(&common, &mut row(300), at0, 8, 10).unwrap();
    assert_eq!(count(), Some(7));
    a.after(&common, &mut row(1500), at0 + 10, 8, 10).unwrap();
    assert_eq!(count(), Some(6));
    assert_eq!(a.after(&common, &mut row(1500), at0 + 20, 8, 10), None);
}

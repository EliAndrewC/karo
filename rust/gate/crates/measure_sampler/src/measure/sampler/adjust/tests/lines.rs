// The gap between two steps is a setting of the record: a set one holds from the next sample.

use serde_json::json;

use super::super::{decide_rule, Deciding, Last, Lines, PIDS_UP_S, STEP_GAP_S};
use super::hist;
use karo_os::testkit::knobs::{recorded, write};

// Would catch a default moved in the list or in the code alone, and a gap still read from its constant.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_gap_is_its_row_s_default_until_it_is_set_and_the_rule_waits_by_it() {
    let (t, common) = recorded("adjust-lines", &json!({}));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    std::fs::create_dir_all(t.path().join(".settings")).unwrap();
    let list = ".settings/knobs.json";
    std::fs::copy(root.join(list), t.path().join(list)).unwrap();
    assert_eq!(Lines::of(&common), Lines::UNSET);
    let unset = karo_lane_facts::knobs::value(t.path(), "step-gap-s").unwrap();
    assert_eq!(unset, STEP_GAP_S.to_string());
    let state = json!({"step-gap-s": {"state": "120", "why": "w", "who": "t", "utc": "u"}});
    write(t.path(), &state.to_string());
    let set = Deciding::of(&common);
    assert_eq!(set.lines, Lines { gap_s: 120 });
    // the last step 130 s ago: past a gap of two minutes, inside the default's
    let h = hist(10_000, PIDS_UP_S, |_| 300);
    let last = Some(Last {
        at: 9_870,
        up: false,
    });
    let ask = |deciding| decide_rule(&h, 3, 4, last, 10, deciding);
    assert!(ask(set).is_some() && ask(Deciding::ALL).is_none());
    write(t.path(), "{");
    assert_eq!(Lines::of(&common), Lines::UNSET);
}

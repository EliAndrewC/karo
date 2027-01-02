// The memory limit lowered while work runs: no builder is taken away for it, and the change is said once with the places it leaves.

use serde_json::{json, Value};

use super::super::limit::{tell, Limit, WHY};
use super::super::Adjuster;
use super::GIB;
use karo_lane::builder_auto;

const AT: u64 = 1_797_600_000;

// A sample of a calm host: the container's own limit `own`, its slice's `slice` (none: `host-diag` failed), 7 GiB in use.
fn row(own: u64, slice: Option<u64>) -> Value {
    let mut r = json!({"host": {"io_full": [0.0, 0.0, 0.5]}, "others": [], "max": own * GIB,
        "mem_use": {"used": 7 * GIB, "max": own * GIB, "from": "own"}});
    if let Some(s) = slice {
        r["shared"] = json!({"max": s * GIB, "used": 7 * GIB});
    }
    r
}

fn owed_lines(common: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(common.join("karo-lane/lane.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|l| l["event"] == "owed")
        .collect()
}

// Would catch a builder taken away for a lowered limit, and a change the GM or the host's timer made told as news, as at 19:01Z and
// 23:46Z on 2026-12-27.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_lowered_and_a_raised_limit_are_each_said_once_and_step_no_builder() {
    let dir = karo_os::tempdir::TempDir::new("adjust-limit");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let mut a = Adjuster::new();
    let mut at = AT;
    let mut go = |own: u64, slice: Option<u64>| {
        at += 10;
        let mut r = row(own, slice);
        (a.after(&common, &mut r, at, 6, 10), r["limit"].as_u64())
    };
    assert_eq!(go(10, Some(10)), (None, Some(10 * GIB)));
    // the host's meeting mode lowers the SLICE; the container's own memory.max still says 10
    let (said, limit) = go(10, Some(8));
    assert_eq!(limit, Some(8 * GIB));
    let said = said.unwrap();
    assert!(said.contains("lane: the memory limit changed, 10.00 to 8.00 GiB: wide build slots 2 to 1, compiler tokens 8 to 4."), "{said}");
    // a failed host reading is no raised limit; a use past the lowered limit's margin steps nothing
    for _ in 0..200 {
        assert_eq!(go(10, None), (None, Some(8 * GIB)));
    }
    let said = go(10, Some(10)).0.unwrap();
    assert!(said.contains("8.00 to 10.00 GiB: wide build slots 1 to 2, compiler tokens 4 to 8."));
    assert!(builder_auto::record(&common).is_none());
    let owed = owed_lines(&common);
    assert_eq!(owed.len(), 2);
    assert_eq!(
        (&owed[0]["why"], &owed[0]["to"]),
        (&json!(WHY), &json!(8 * GIB))
    );
    // recorded alone: neither change, lowered or raised, wakes the session or is shown in a prompt
    assert!(owed.iter().all(|l| l["info"] == json!(true)), "{owed:?}");
    assert!(!karo_lane::lane_wake::owes(&common));
}

// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
#[test]
fn a_limit_changed_while_no_sampler_ran_is_said_by_the_next() {
    let dir = karo_os::tempdir::TempDir::new("adjust-limit-seed");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let file = dir.join("mem-samples.jsonl");
    let mut old = row(10, Some(10));
    old["utc"] = json!(super::super::super::utc(AT - 9 * 3600));
    std::fs::write(&file, format!("{old}\n")).unwrap();
    let mut a = Adjuster::seeded(&file, AT, 10);
    assert!(a.hist.is_empty());
    let said = a.after(&common, &mut row(8, None), AT, 2, 10).unwrap();
    assert!(said.contains("10.00 to 8.00 GiB: wide"), "{said}");
}

// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
#[test]
fn a_change_is_told_only_where_both_limits_are_known() {
    let dir = karo_os::tempdir::TempDir::new("adjust-limit-tell");
    let (eight, ten) = (Some(8 * GIB), Some(10 * GIB));
    for same in [(None, ten), (ten, None), (ten, ten)] {
        assert_eq!(tell(dir.path(), AT, same), None);
    }
    // a log that cannot be written is named
    std::fs::write(dir.join("file"), "").unwrap();
    let lost = tell(&dir.join("file"), AT, (eight, ten)).unwrap();
    assert!(lost.contains("(the lane's log: "), "{lost}");
    // no limit anywhere puts none on the row
    let mut bare = json!({});
    Limit::default().put(&mut bare);
    assert_eq!(bare, json!({}));
}

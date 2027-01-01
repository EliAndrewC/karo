use std::path::Path;

use karo_lane_facts::agent::{
    desk::{DESK as AGENT, DESK_READER},
    ENV,
};
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{ended, helper_since, stopped, HELPER_S, SHOWN};

// A helper's record under `d`, and its process where it `runs`.
fn helper(d: &Path, pid: u64, t: f64, runs: bool) {
    let desk = karo_text::names::lane_dir(d).join("desk");
    std::fs::create_dir_all(&desk).unwrap();
    let r = json!({"pid": pid, "agent": AGENT, "t": t, "asks": "a"});
    std::fs::write(desk.join(format!("{pid}.run")), r.to_string()).unwrap();
    if runs {
        let at = d.join("proc").join(pid.to_string());
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("stat"), format!("{pid} (claude) S 1")).unwrap();
        std::fs::write(at.join("environ"), format!("{ENV}={AGENT}\0")).unwrap();
    }
}

// Would catch a helper that ended, or one the watchdog should have ended, that still keeps the session's work unsaid.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_first_helper_at_work_within_its_time_is_told() {
    let d = TempDir::new("unfiled-helper");
    let since = |now: f64| helper_since(&d, &d.join("proc"), now);
    assert_eq!(since(0.0), None);
    helper(&d, 7, 100.0, false);
    assert_eq!(since(200.0), None);
    helper(&d, 8, 150.0, true);
    helper(&d, 9, 120.0, true);
    assert_eq!(since(200.0), Some(120.0));
    assert_eq!(since(130.0 + HELPER_S), Some(150.0));
    assert_eq!(since(160.0 + HELPER_S), None);
    // one that took over from a first
    let by = |agent: &str| {
        let r = json!({"pid": 9, "agent": agent, "t": 2000.0, "since": 120.0});
        let at = karo_text::names::lane_dir(&d).join("desk/9.run");
        std::fs::write(at, r.to_string()).unwrap();
        let env = format!("{ENV}={agent}\0");
        std::fs::write(d.join("proc/9/environ"), env).unwrap();
    };
    by(AGENT);
    assert_eq!(since(2001.0), Some(120.0));
    // the desk's reader files nothing
    by(DESK_READER);
    assert_eq!(since(2001.0), None);
}

// Would catch a second stop read as a new one, and a note that outlives the filing that went well.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_stop_is_kept_with_its_words_till_a_filing_goes_well() {
    let d = TempDir::new("unfiled-stop");
    assert_eq!(stopped(&d), None);
    ended(&d, "a1", Some("file-staged: STOPPED - one\n"), 5.0);
    let s = stopped(&d).unwrap();
    assert_eq!((&*s.head, &*s.why, s.since), ("a1", "STOPPED - one", 5.0));
    ended(&d, "b2", Some(&"x".repeat(SHOWN + 9)), 9.0);
    let s = stopped(&d).unwrap();
    assert_eq!((&*s.head, s.why.len(), s.since), ("b2", SHOWN, 5.0));
    ended(&d, "b2", None, 10.0);
    assert_eq!(stopped(&d), None);
}

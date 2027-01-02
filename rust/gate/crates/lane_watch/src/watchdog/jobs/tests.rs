// A failed job is the session's while its turn runs and a helper's while it is idle, and the session hears what the helper did.

use std::path::Path;

use karo_gate_task_tree::told;
use karo_lane::quiet_job::{ended, untold, End};

use super::super::desk::tests::World;
use super::{asks, mid_turn, on_list, told_by};
use crate::watchdog::{find, Finding};

const USER: &str = r#"{"type":"user","message":{"content":"go"}}"#;
const CALLS: &str = r#"{"type":"assistant","message":{"stop_reason":"tool_use"}}"#;
const ENDS: &str = r#"{"type":"assistant","message":{"stop_reason":"end_turn"}}"#;
const HOOK: &str = r#"{"type":"system","subtype":"stop_hook_summary"}"#;

fn failed(common: &Path, id: &str) {
    ended(
        common,
        id,
        "file it",
        &End::Code(Some(2)),
        "2026-12-30T16:10:18Z",
    )
    .unwrap();
}

// Would catch a helper started beside a session that is at work, and a failure left lying by one that is idle, was broken off or is not found.
// Asserts COORDINATOR_KEPT_AWAKE.failed_job_told.
#[test]
fn a_helper_takes_a_failed_job_only_where_the_session_is_idle() {
    let d = told::dir("jobs-mender");
    let common = d.path();
    let at = common.join("t.jsonl");
    let write = |lines: &[&str]| {
        std::fs::write(&at, lines.join("\n") + "\n").unwrap();
        find::last_write(Some(&at)).unwrap()
    };
    let now = write(&[ENDS, HOOK, USER]) + 5.0;
    assert!(mid_turn(Some(&at), now) && !mid_turn(Some(&at), now + 600.0));
    let now = write(&[USER, CALLS, HOOK]) + 5.0;
    failed(common, "a");
    assert!(asks(common, Some(&at), now).is_empty());
    let now = write(&[USER, ENDS, HOOK]) + 5.0;
    assert_eq!(asks(common, Some(&at), now).len(), 1);
    assert!(!mid_turn(None, now));
}

// Would catch a result the session never hears, one given to the wrong job, and a task off the GM's list told as if it were on it.
// Asserts COORDINATOR_KEPT_AWAKE.failed_job_told.
#[test]
fn what_a_helper_did_is_told_with_whether_it_is_on_the_list() {
    let d = told::dir("jobs-result");
    let common = d.path();
    failed(common, "a");
    failed(common, "b");
    let laid = untold::given(common).join("\n");
    let list = |ids: &[String]| Some(ids.iter().map(|i| i == "S7").collect());
    let said = "All done.\n- **JOB a: refiled as S7, folded into S2719 beside S7.**\n";
    told_by(common, &laid, said, &list);
    let want = [
        "quiet job a: its helper: refiled as S7, folded into S2719 beside S7. (S7 is on the GM's list, S2719 is NOT on the GM's list)",
        "quiet job b: its helper: All done. - **JOB a: refiled as S7, folded into S2719 beside S7.** (S7 is on the GM's list, S2719 is NOT on the GM's list)",
    ];
    assert_eq!(untold::taken(common), want);
    assert_eq!(on_list("filed as S7", &|_| None), "");
    assert_eq!(on_list("nothing owed, S", &list), "");
}

// The desk's whole way: the ask laid, the word that a helper has it, its result; and where no helper answers, the ask alone.
// Asserts COORDINATOR_KEPT_AWAKE.failed_job_told.
#[test]
fn the_desk_tells_the_session_of_a_job_it_took() {
    let w = World::new("jobs-desk");
    let common = w.dir.path();
    let lay = |id: &str, now: f64| {
        failed(common, id);
        let line = asks(common, None, now).join("\n");
        let found = Finding {
            kind: find::LANE,
            line,
            evidence: serde_json::json!({}),
        };
        w.step(now, vec![found])
    };
    assert!(lay("a", 10.0).is_empty());
    assert!(untold::taken(common)[0].contains("a helper has it"));
    w.end(0, "JOB a: refiled as S7");
    assert!(w.step(20.0, Vec::new()).is_empty());
    assert_eq!(
        untold::taken(common),
        ["quiet job a: its helper: refiled as S7"]
    );
    // one that none of its helpers reports on, which one has till the last ends, and one that does not start
    assert!(lay("b", 30.0).is_empty());
    for n in [1, 2] {
        w.end(n, "");
        assert!(w.step(40.0, Vec::new()).is_empty());
    }
    w.end(3, "");
    assert!(w.step(40.0, Vec::new())[0].contains("it is this session's"));
    super::super::desk::told(common);
    w.refuse();
    assert!(lay("c", 50.0)[0].contains("no room"));
    assert!(untold::taken(common).is_empty());
}

// Catches a task said to be on the GM's list, or off it, where no list stands, and one on it said to be off.
// Asserts COORDINATOR_KEPT_AWAKE.failed_job_told.
#[test]
fn a_task_is_on_the_list_by_the_designated_work() {
    use karo_gate_core::ci::fixtures::{git, put};
    use karo_lane::pool_hold::designated::{change, Designated};
    let d = told::repo("jobs-listed");
    let root = d.path();
    for id in ["S7", "S8"] {
        let text = format!("---\nid: {id}\ntitle: own\ntype: Lane\n---\n");
        put(root, &format!("specs/open/standalone-tasks/{id}.md"), &text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the tasks"]);
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", *karo_text::names::STAGING, &tip]);
    let common = root.join(".git");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let ids = ["S7", "S8"].map(str::to_owned);
    assert_eq!(super::designated(&common, &ids), None);
    let set = Designated {
        names: vec!["standalone S7".to_owned()],
        ..Designated::default()
    };
    change(&common, |was| *was = Some(set)).unwrap();
    assert_eq!(super::designated(&common, &ids), Some(vec![true, false]));
}

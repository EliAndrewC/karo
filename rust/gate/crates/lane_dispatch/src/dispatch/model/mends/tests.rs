// Which reds and which filed tasks are read as the mending of tests, and which builder of theirs is started on Sonnet.

use std::path::Path;

use karo_lane::lane_log::write::{file, Entry};
use serde_json::json;

use super::{
    effort, in_tests, lint_or_untested, repair, EFFORT_KNOB, GIVE_BACK, GIVE_BACK_LINT, KNOB,
};
use crate::dispatch::model::of;
use crate::dispatch::run::DISPATCHED;
use crate::dispatch::stand::{git, repo};
use crate::dispatch::DISPATCH;
use crate::moves;

// Lists the setting in the clone at `root`, its value there `state`.
pub(in crate::dispatch) fn set(root: &Path, state: &str) {
    let rows = json!({
        KNOB: {"takes": ["session", "sonnet"], "default": state, "sets": "x"},
        EFFORT_KNOB: {"takes": ["low", "high"], "default": "high", "sets": "x"},
    });
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    std::fs::write(root.join(".settings/knobs.json"), rows.to_string()).unwrap();
}

// The lines that say what is red in promotion's output, as check-4720 wrote them (2026-12-29).
const RED: &str = "rust-checks: AGAIN {\"crate\":\"rust/a\",\"failed\":[\"t::x\"]}\nrust-checks: test FAILED on rust/a\nmake: *** [/t/scripts/make/rust.mk:30: rust-test] Error 1\nanswer: test failed\trust/a\tt::x\nanswer: test done 1\n";

// Files the repair of a red with the output `said`, whose ejected change is the commit at HEAD of `root`; its id.
pub(in crate::dispatch) fn filed(root: &Path, common: &Path, (kind, said): (&str, &str)) -> String {
    let log = root.join("attempt.log");
    std::fs::write(&log, said).unwrap();
    let e = Entry {
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T5".to_owned()],
        kind: kind.to_owned(),
        ejected: vec![git(root, &["rev-parse", "HEAD"]).trim().to_owned()],
        batch: "check-7".to_owned(),
        why: "red".to_owned(),
        units: Vec::new(),
        attempt: log.to_string_lossy().into_owned(),
    };
    let id = file(common, "2026-12-03T10:00:00Z", &e).unwrap();
    let eject =
        json!({"repair": id, "change": e.ejected[0], "branch": "staging", "batch": "check-7"});
    crate::log::append(common, "2026-12-03T10:00:01Z", "eject", &eject).unwrap();
    id
}

// Files a batch's fix-up of the red `unit` that stands open: its batch, its `fixup` line, and its ref at the HEAD of `root`; its id.
pub(in crate::dispatch) fn fixup(root: &Path, common: &Path, unit: &str) -> String {
    let base = git(root, &["rev-parse", "HEAD"]).trim().to_owned();
    let name = "refs/karo/batch/lane-9";
    git(root, &["update-ref", name, &base]);
    let e = Entry {
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T5".to_owned()],
        kind: "fixup".to_owned(),
        ejected: Vec::new(),
        batch: "lane-9".to_owned(),
        why: "fixup".to_owned(),
        units: vec![unit.to_owned()],
        attempt: root.join("attempt.log").to_string_lossy().into_owned(),
    };
    let id = file(common, "2026-12-03T10:00:00Z", &e).unwrap();
    let batch = json!({"batch": "lane-9", "changes": [base]});
    crate::log::append(common, "2026-12-03T10:00:01Z", "batch", &batch).unwrap();
    let asked = json!({"batch": "lane-9", "n": 1, "repair": id, "base": base, "ref": name, "units": [unit], "carried": [base]});
    crate::log::append(common, "2026-12-03T10:00:02Z", "fixup", &asked).unwrap();
    id
}

pub(in crate::dispatch) const TESTS_RED: (&str, &str) = ("fix", RED);

// Catches a red sent to Sonnet that is no failing test's alone, or whose change touched the code that the failing test holds.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_red_is_of_tests_alone_where_nothing_else_is_red_and_no_code_of_theirs_moved() {
    for touched in [
        "",
        "rust/a/src/x/tests.rs",
        "rust/a/src/tests/y.rs",
        "rust/b/src/lib.rs",
        "docs/a.md",
    ] {
        assert!(in_tests(RED, touched), "{touched}");
    }
    assert!(!in_tests(RED, "docs/a.md\nrust/a/src/lib.rs"));
    for more in [
        "answer: test broke\trust/b\nanswer: test done 1\n",
        "make: *** [m.mk:9: builder-steps] Error 1\n",
        "answer: test failed\trust/c\tt::y\nanswer: test done 1\n",
    ] {
        assert!(!in_tests(&format!("{RED}{more}"), ""), "{more}");
    }
    // no test named, a rerun that passed, and a line that does not read
    for said in [
        "",
        "rust-checks: AGAIN {\"crate\":\"rust/a\",\"failed\":[]}\n",
        "rust-checks: AGAIN {\n",
    ] {
        assert!(!in_tests(said, ""), "{said}");
    }
}

// Catches a second builder of a repair on Sonnet, a batch's fix-up there, and a setting that does not end it.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_repair_of_tests_has_its_first_builder_alone_on_sonnet() {
    let (t, common) = repo("s2860-repair");
    let root = t.path();
    let id = filed(root, &common, TESTS_RED);
    // fails with: a clone that does not list the setting
    assert!(repair(&common, &[], &id).is_none());
    assert_eq!(effort(&common), "low");
    set(root, "session");
    assert_eq!(effort(&common), "high");
    assert!(repair(&common, &[], &id).is_none());
    set(root, "sonnet");
    assert_eq!(repair(&common, &[], &id), Some(GIVE_BACK));
    let start = of(&common, root, &[], &format!("468 T5 (repair {id})"));
    assert_eq!(
        (start.model, start.arm, start.mends),
        (Some("sonnet"), None, Some(GIVE_BACK))
    );
    let earlier =
        |mv: &str, key: &str, of: String| json!({"event": moves::MOVE, "move": mv, key: of});
    for line in [
        earlier(DISPATCH, "repair", id.clone()),
        earlier(DISPATCHED, "task", format!("468 T5 (repair {id})")),
    ] {
        assert!(repair(&common, &[line.clone()], &id).is_none(), "{line}");
    }
    assert!(repair(
        &common,
        &[earlier(DISPATCH, "repair", "r99".to_owned())],
        &id
    )
    .is_some());
    assert!(repair(&common, &[], "r99").is_none());
    // a red promotion's repair, of tests alone too: its builder mends the whole
    let e = Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: "check-8".to_owned(),
        why: karo_lane::repair_type::WHY_PROMOTION.to_owned(),
        units: Vec::new(),
        attempt: root.join("attempt.log").to_string_lossy().into_owned(),
    };
    let whole = file(&common, "2026-12-30T21:00:00Z", &e).unwrap();
    assert!(karo_queue::builder_queue::repairs::open(&common)
        .iter()
        .any(|r| r.id == whole));
    assert!(repair(&common, &[], &whole).is_none());
    // the output gone
    std::fs::remove_file(root.join("attempt.log")).unwrap();
    assert!(repair(&common, &[], &id).is_none());
}

// Catches a fix-up of lint and untested lines left on the session's model, and one of a failed cover run, a test or a row sent to
// Sonnet.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_red_of_lint_and_untested_lines_alone_is_started_on_sonnet() {
    let units =
        |u: &[&str]| lint_or_untested(&u.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
    assert!(units(&["rust/a lint"]));
    assert!(units(&["rust/a/src/x.rs cover-run"]));
    assert!(units(&[
        "rust/a rust/b (+2 more) lint",
        "rust/a/src/x.rs cover-run"
    ]));
    for more in [
        "rust/a cover-run",
        "rust/a test",
        "rust/a format",
        "hooks x.sh",
        "first-pass push-checks: lint",
        "x",
    ] {
        assert!(!units(&["rust/a lint", more]), "{more}");
    }
    assert!(!units(&[]));
    let (t, common) = repo("s3325-fixup");
    let root = t.path();
    set(root, "sonnet");
    let id = fixup(root, &common, "rust/a lint");
    assert_eq!(repair(&common, &[], &id), Some(GIVE_BACK_LINT));
    let sent = json!({"event": moves::MOVE, "move": DISPATCH, "repair": id});
    assert!(repair(&common, &[sent], &id).is_none());
}

// Catches a task filed to mend tests that starts on the session's model, one of other work on Sonnet, and its second builder there.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_task_filed_to_mend_tests_has_its_first_builder_on_sonnet() {
    let (t, common) = repo("s2860-task");
    let tree = t.path();
    set(tree, "sonnet");
    let dir = tree.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |title: &str, more: &str| {
        let text = format!(
            "---\nid: S1\ntitle: {title}\ntype: Check\nrule: unsettled\n{more}\n---\n\n### S1\n"
        );
        std::fs::write(dir.join("S1.md"), text).unwrap();
    };
    let on =
        |lines: &[serde_json::Value]| of(&common, tree, lines, "standalone S1").mends.is_some();
    let local = "kind: local/tooling";
    for (title, more, want) in [
        (
            "`a::b` in rust/a fails now and then",
            "kind: local/tooling\nagain: rust/a a::b",
            true,
        ),
        ("two tests of rust/a are red on staging", local, true),
        ("11 tests of rust/a failed in one run", local, true),
        ("the flow test x goes red on a busy machine", local, true),
        ("a test of rust/a can fail by chance", local, true),
        (
            "a test of rust/a can fail by chance",
            "kind: mechanism/tooling",
            true,
        ),
        (
            "a test of rust/a can fail by chance",
            "kind: local/map",
            false,
        ),
        ("two unit tests of rust/a are failing", local, true),
        ("the tests of rust/a take 9 s", local, false),
        ("a test build stood for 47 min and ended red", local, false),
        ("a check is red on staging", local, false),
    ] {
        write(title, more);
        assert_eq!(on(&[]), want, "{title}, {more}");
    }
    write("two tests of rust/a are red", local);
    let sent = json!({"event": moves::MOVE, "move": DISPATCHED, "task": "standalone S1", "agent_log": "a"});
    assert!(!on(&[sent]));
    set(tree, "session");
    assert!(!on(&[]));
    assert!(GIVE_BACK.contains("stopped before building"));
}

// A wait on nothing told apart from a wait on a task that is open, closed, or filed on `staging` alone.

use super::{put, repo};
use crate::features::lookup::{dead_waits, nowhere};

const OPEN_DIR: &str = "specs/open/standalone-tasks";

fn waiting(id: &str, on: &str) -> String {
    format!("---\nid: {id}\ntitle: t\nwaits-on: {on}\n---\n")
}

// Would catch: a wait on a task that left the repository passed over in silence, one of two such missed, or a closed task's or a
// Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
// feature's own wait called dead.
#[test]
fn every_dead_wait_is_named() {
    let d = repo(
        "dead",
        &[
            (&format!("{OPEN_DIR}/S1.md"), &waiting("S1", "S9, S2, F3")),
            (
                "specs/closed/standalone-tasks/S2.md",
                "---\nid: S2\ntitle: t\n---\n",
            ),
            ("specs/open/features/3-a/spec.md", "# A\n"),
            ("specs/open/features/3-a/tasks.md", "- [ ] T7 listed\n"),
            (
                "specs/open/features/3-a/tasks/F3.T1.md",
                &waiting("F3.T1", "F3.T7 F3.T8"),
            ),
        ],
    );
    let said: Vec<String> = dead_waits(&d)
        .iter()
        .map(|w| format!("{} {}", w.task, w.on))
        .collect();
    assert_eq!(said, ["S1 S9", "F3.T1 F3.T8"]);
    assert!(dead_waits(&d)[0]
        .said()
        .starts_with("S1 waits on S9, which no task file"));
    assert!(nowhere(&d, "diagram:S2"));
}

// Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
// Would catch: a task filed onto `staging`, which the tree does not hold yet, called nowhere.
#[test]
fn a_task_on_staging_alone_is_not_nowhere() {
    let d = repo(
        "dead-staged",
        &[(&format!("{OPEN_DIR}/S1.md"), &waiting("S1", "S5"))],
    );
    assert!(nowhere(&d, "S5"));
    put(
        &d,
        &format!("{OPEN_DIR}/S5.md"),
        "---\nid: S5\ntitle: t\n---\n",
    );
    let git = |words: &[&str]| {
        let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
        all.extend(words);
        assert!(karo_os::testkit::git::run(&d.to_string_lossy(), &all).ok());
    };
    git(&["add", "-A"]);
    git(&["commit", "-qm", "s"]);
    git(&["branch", "staging"]);
    git(&["reset", "-q", "--hard", "HEAD~1"]);
    assert!(!nowhere(&d, "S5"));
    assert!(dead_waits(&d).is_empty());
}

// The filing's pick beside a held draft, on the real git: the one held in memory pairs no moved file by likeness, which is the fault.

use karo_gate_core::ci::fixtures::{commit, git, repo};
use karo_os::tempdir::TempDir;

use super::super::{pick, Lines, Picked, Rules};

const HELD: &str = "specs/open/features/537-x/tasks/F537.T01.md";
const NEXT: &str = "specs/open/features/537-x/tasks/F537.T02.md";
const OTHER: &str = "specs/open/standalone-tasks/S9.md";

// A task's file: lines every task's file holds, so that git reads two as one file renamed.
fn stub(id: &str) -> String {
    format!(
        "---\nid: {id}\n---\n\n**Details.**\n\nWhat it needs.\n\n- **Approach**: what changes.\n"
    )
}

// A repository whose HEAD lacks the draft T01 that the commit of `work` on a side line stands on, and holds a like file added since:
// the repository and that commit.
fn held_back(tag: &str, work: (&str, &str)) -> (TempDir, String) {
    let dir = repo(tag);
    git(&dir, &["config", "merge.directoryRenames", "true"]);
    let start = git(&dir, &["rev-parse", "HEAD"]);
    commit(&dir, HELD, &stub("F537.T01"));
    commit(&dir, work.0, work.1);
    let sha = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &start]);
    commit(&dir, OTHER, &stub("S9"));
    (dir, sha)
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
// Catches a task filed beside a held draft being laid in the folder of a file git takes the draft to have become (S3365).
// SLOW: a dozen starts of the real git, whose pairing of renamed files is the fault
#[test]
fn a_filing_beside_a_held_draft_stays_in_its_folder() {
    let (root, sha) = held_back("pick-held-folder", (NEXT, &stub("F537.T02")));
    let picked = pick(&root, &sha, Lines::Kept, Rules::Every).unwrap();
    assert!(matches!(picked, Picked::Done { .. }));
    assert!(root.join(NEXT).is_file());
    assert!(!root
        .join("specs/open/standalone-tasks/F537.T02.md")
        .exists());
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
// Catches renames being off for a file that did stand on HEAD's line and was moved there, whether it stood before the two lines
// parted or landed since: the edit follows it.
// SLOW: two dozen starts of the real git, whose pairing of renamed files is the fault
#[test]
fn an_edit_of_a_moved_file_follows_it() {
    moved_and_edited("pick-moved", true);
    moved_and_edited("pick-moved-since", false);
}

fn moved_and_edited(tag: &str, before_parting: bool) {
    let dir = repo(tag);
    let mut start = git(&dir, &["rev-parse", "HEAD"]);
    commit(&dir, HELD, &stub("F537.T01"));
    if before_parting {
        start = git(&dir, &["rev-parse", "HEAD"]);
    }
    let edited = format!("{}more\n", stub("F537.T01"));
    commit(&dir, HELD, &edited);
    let sha = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &start]);
    if !before_parting {
        // landed by a commit of its own
        commit(&dir, OTHER, &stub("S9"));
        commit(&dir, HELD, &stub("F537.T01"));
    }
    let moved = "specs/open/features/537-x/tasks/closed/F537.T01.md";
    std::fs::create_dir_all(dir.join(moved).parent().unwrap()).unwrap();
    git(&dir, &["mv", HELD, moved]);
    git(&dir, &["commit", "-qm", "moved"]);
    let picked = pick(&dir, &sha, Lines::Kept, Rules::Every).unwrap();
    assert!(matches!(picked, Picked::Done { .. }));
    assert_eq!(std::fs::read_to_string(dir.join(moved)).unwrap(), edited);
}

// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
// Catches a file under `specs/` that did stand on HEAD's line, and was moved there, read as a draft never landed: renames would be off
// and the work's edit of it would stop the pick. Not a task's file, which is put at its new place before this is asked.
// SLOW: a dozen starts of the real git, whose pairing of renamed files is the fault
#[test]
fn an_edit_of_a_moved_file_that_is_no_task_follows_it() {
    let dir = repo("pick-moved-note");
    let (note, moved) = (
        "specs/open/features/537-x/a.md",
        "specs/open/features/537-x/b.md",
    );
    commit(&dir, note, &stub("F537.T01"));
    let start = git(&dir, &["rev-parse", "HEAD"]);
    let edited = format!("{}more\n", stub("F537.T01"));
    commit(&dir, note, &edited);
    let sha = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &start]);
    git(&dir, &["mv", note, moved]);
    git(&dir, &["commit", "-qm", "moved"]);
    let picked = pick(&dir, &sha, Lines::Kept, Rules::Every).unwrap();
    assert!(matches!(picked, Picked::Done { .. }));
    assert_eq!(std::fs::read_to_string(dir.join(moved)).unwrap(), edited);
}

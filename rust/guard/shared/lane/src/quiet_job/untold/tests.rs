use std::path::Path;

use super::super::{dir, ended, output, script, End};
use super::{given, laid, named, refusals, say, taken, unsay, waits};
use karo_os::tempdir::TempDir;

const NOW: &str = "2026-12-30T06:52:46Z";
const REFUSED: &str = "task-add: refused, nothing written - its title says a day";

// The job `id` failed on a filing.
fn failed(d: &Path, id: &str) {
    std::fs::create_dir_all(dir(d)).unwrap();
    let out = format!("{REFUSED}\nmake: *** [tasks.mk:58: task-add] Error 2\nEND\n");
    std::fs::write(output(d, id), out).unwrap();
    std::fs::write(script(d, id), "make task-add").unwrap();
    ended(
        d,
        id,
        "files (it)",
        &End::Unfiled("task-add TITLE=long\n"),
        NOW,
    )
    .unwrap();
}

// Would catch a failure that the session and a helper both take, one told twice, and a line that opens with the command and not the refusal.
// Asserts COORDINATOR_KEPT_AWAKE.failed_job_told.
#[test]
fn a_failed_filing_is_the_session_s_or_a_helper_s_and_never_both_s() {
    let d = TempDir::new("untold-one");
    assert!(taken(&d).is_empty() && !waits(&d));
    failed(&d, "a");
    assert!(waits(&d));
    let said = taken(&d);
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with(&format!("job failed: {REFUSED} (files (it); ")));
    assert!(!said[0].contains("TITLE=long") && said[0].contains("/a.log)"));
    assert!(given(&d).is_empty() && taken(&d).is_empty());
    // given to a helper, it is not the session's; an ask not laid is given again, since the watchdog may have ended before it was
    failed(&d, "b");
    let asks = given(&d);
    assert!(asks[0].starts_with("lane: quiet job FAILED (`make task-add TITLE=long`"));
    assert!(asks[0].contains("/b.sh"), "{asks:?}");
    assert!(taken(&d).is_empty() && !waits(&d));
    assert_eq!(given(&d), asks);
    laid(&d, &asks[0]);
    assert!(given(&d).is_empty());
    let said = taken(&d);
    let held = said[0].starts_with("quiet job b: a helper has it");
    assert!(held, "{said:?}");
    assert!(taken(&d).is_empty());
}

// Would catch a helper's result told beside the word that it is at work, and that word left where none answered.
// Asserts COORDINATOR_KEPT_AWAKE.failed_job_told.
#[test]
fn the_result_takes_the_place_of_the_word_that_a_helper_has_it() {
    let d = TempDir::new("untold-result");
    failed(&d, "a");
    failed(&d, "b");
    let asks = given(&d).join("\n");
    assert_eq!(named(&asks), ["a", "b"]);
    laid(&d, &asks);
    say(&d, "a", "refiled as S9");
    assert_eq!(taken(&d)[0], "quiet job a: refiled as S9");
    laid(&d, &asks);
    assert!(taken(&d).is_empty());
    say(&d, "b", "x");
    unsay(&d, &asks);
    assert!(taken(&d).is_empty());
    assert!(named("lane: T1 ended (its output /x/jobs/c.log)").is_empty());
}

// Would catch a refusal swallowed by a line after it, or one of several left out.
// Asserts COORDINATOR_KEPT_AWAKE.failed_job_told.
#[test]
fn the_refusal_s_own_line_is_what_is_told() {
    let two = "task-add: S1 FILED\ntask-add: refused, a\nmake: *** [x] Error 2\ndesignate: S2 has no open box\nmake: *** [y] Error 2\nEND\n";
    let want = "task-add: refused, a; designate: S2 has no open box";
    assert_eq!(refusals(two), want);
    assert_eq!(refusals("a\nkilled at b\n\n"), "killed at b");
    assert_eq!(refusals(""), "");
    let many = "x: refused 1\nx: refused 2\nx: refused 2\nx: refused 3\nx: refused 4\n";
    assert_eq!(refusals(many), "x: refused 1; x: refused 2; x: refused 3");
}

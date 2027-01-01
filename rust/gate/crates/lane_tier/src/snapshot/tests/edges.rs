// The correctness tier's edges: an attempt file that cannot be made, `develop` moved by another writer or gone during a run, and a filing put
// onto `develop` meanwhile.

use std::cell::Cell;

use super::*;

// One step with a tree that runs `on_tree` before each bringing and a make that runs `on_make(tree, attempt)` after `m`'s own.
fn hooked(
    w: &World,
    m: &ByFile,
    on_tree: &dyn Fn(),
    on_make: &dyn Fn(&Path, &Path),
) -> Result<bool, String> {
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| {
        on_tree();
        brought(&w.common, c)
    };
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let code = m.run(tree, target, attempt);
        on_make(tree, attempt);
        code
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        together: None,
        push: &|_: &Path, _: &str| Err("no push in this test".to_owned()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    step(&tier, &mut None)
}

fn nothing() {}

fn no_make(_: &Path, _: &Path) {}

fn owed_lines(w: &World) -> Vec<String> {
    of(w, "owed")
        .iter()
        .map(|l| l["line"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn an_attempt_file_that_cannot_be_made_is_the_step_s_error() {
    let w = World::new("check-edge-attempt");
    let m = ByFile::new(&["bad.txt"]);
    w.hand_in("a2.txt");
    let attempts = w.common.join(crate::log::DIR).join(crate::ask::ATTEMPTS);
    std::fs::create_dir_all(attempts.join("check-1.log")).unwrap();
    let e = hooked(&w, &m, &nothing, &no_make).unwrap_err();
    assert!(e.contains("check-1.log"), "{e}");
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn develop_moved_by_another_writer_during_a_run_is_an_error() {
    // a green snapshot: develop moved while it ran
    let w = World::new("check-edge-lost");
    let m = ByFile::new(&["bad.txt"]);
    w.hand_in("a2.txt");
    let other = |_: &Path, _: &Path| {
        git(&w.root, &["update-ref", DEVELOP, STAGING]);
    };
    let e = hooked(&w, &m, &nothing, &other).unwrap_err();
    assert!(e.contains("while snapshot check-1 ran"), "{e}");
}

// A spec-only filing put onto `develop` at once, as `make file-staged` puts it: a commit of a task line on `develop`'s tip,
// `develop` moved to it and `staging` taking it by a merge - once, however often the hook runs.
fn filing(w: &World, done: &Cell<bool>) {
    if done.replace(true) {
        return;
    }
    let side = w.root.with_file_name("filer");
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &side.to_string_lossy(),
            DEVELOP,
        ],
    );
    karo_gate_core::ci::fixtures::tasks(&side, "specs/open/features/468-x", &["T10 filed"]);
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "468: T10 filed"]);
    let f = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", DEVELOP, &f]);
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    git(&side, &["merge", "-q", "--no-edit", &f]);
    let m = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &m]);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_spec_only_filing_put_onto_develop_during_a_run_is_taken_with_the_snapshot() {
    // a green snapshot, a filing put onto develop while it ran - develop moves to both, staging holding it
    let w = World::new("check-edge-filed");
    let m = ByFile::new(&["bad.txt"]);
    let s = w.hand_in("a2.txt");
    let once = Cell::new(false);
    let filed = |_: &Path, _: &Path| filing(&w, &once);
    assert!(hooked(&w, &m, &nothing, &filed).unwrap());
    let d = w.tip(DEVELOP);
    let holds = |a: &str, b: &str| {
        git(&w.root, &["merge-base", "--is-ancestor", a, b]);
    };
    holds(&s, &d);
    holds(&d, STAGING);
    assert!(git(
        &w.root,
        &[
            "show",
            &format!("{d}:specs/open/features/468-x/tasks/F468.T10.md")
        ]
    )
    .contains("title: filed"));
    let moved = of(&w, "moved");
    assert_eq!(moved[0]["to"], d.as_str(), "{moved:?}");
}

#[test]
fn a_develop_deleted_during_a_run_is_the_step_s_error() {
    // develop gone while a green snapshot ran: read as standing where it stood, the swap's error then names the ref
    let w = World::new("check-edge-develop-gone");
    let m = ByFile::new(&["bad.txt"]);
    w.hand_in("a2.txt");
    let drop = |_: &Path, _: &Path| {
        git(&w.root, &["update-ref", "-d", DEVELOP]);
    };
    let e = hooked(&w, &m, &nothing, &drop).unwrap_err();
    assert!(e.contains("update-ref refs/heads/develop"), "{e}");
}

// A green the filings cannot be merged with is kept - the conflict said once, nothing run again while `develop` stands, and
// `develop` moved by the kept run once the conflict is gone.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_snapshot_that_cannot_merge_with_a_filing_is_kept_said_and_promoted_later() {
    const NOTE: &str = "specs/open/features/451-x/note.md";
    let w = World::new("check-edge-kept");
    let m = ByFile::new(&["bad.txt"]);
    let before = w.tip(DEVELOP);
    let green = w.hand_in_files(&[(NOTE, "x\n"), ("a.rs", "x\n")]);
    let side = w.root.with_file_name("filing");
    let at = side.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, &before],
    );
    let file = |text: &str| {
        commit(&side, NOTE, text);
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", DEVELOP, &sha]);
        sha
    };
    let once = Cell::new(false);
    let files = |_: &Path, _: &Path| {
        if !once.replace(true) {
            file("filed\n");
        }
    };
    assert_eq!(hooked(&w, &m, &nothing, &files), Ok(true));
    let said = owed_lines(&w);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains(NOTE) && said[0].contains("green is kept"));
    // nothing is run or said again while develop stands
    let lines_now = lines(&w.common).len();
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(false));
    assert_eq!(lines(&w.common).len(), lines_now);
    // another filing, still in conflict: said again, naming where develop stands
    let again = file("filed twice\n");
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    let said = owed_lines(&w);
    assert!(
        said.len() == 2 && said[1].contains(&again[..10]),
        "{said:?}"
    );
    // the filing brought to the hand-in's words: develop moves on the one run
    file("x\n");
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    assert_eq!(of(&w, "run").len(), 1);
    assert_eq!(of(&w, "moved")[0]["snapshot"], green.as_str());
    git(&w.root, &["merge-base", "--is-ancestor", &green, DEVELOP]);
}

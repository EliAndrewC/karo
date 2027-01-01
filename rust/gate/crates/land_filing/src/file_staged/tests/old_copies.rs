// The coordinator's tree after a filing that held a directory back, and old copies of files in it (S3494): on 2026-12-31 its filings
// stopped for over an hour on texts `staging` had long taken from it and changed since, and a hand merge brought two finished tasks back.

use karo_gate_core::ci::fixtures::{git, put, task_file};

use super::super::super::branches::STAGING;
use super::super::file;
use super::super::kept_ref::REF;
use super::super::reclosed::dropped;
use super::{
    at_tip, hand_in_at, holds_task, own, with_task, World, FAITHFUL_SPEC, HOME, SPEC_MD, UNSET,
};

const DRAFT_MD: &str = "specs/open/features/467-a/spec.md";
const DRAFT: &str = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n";
const A: &str = "docs/records/a.md";

fn committed(w: &World, files: &[(&str, &str)], subject: &str) {
    for (rel, text) in files {
        put(&w.root, rel, text);
    }
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", subject]);
}

fn lacks(w: &World, rel: &str) -> bool {
    git(&w.root, &["ls-tree", "--name-only", *STAGING, "--", rel]).is_empty()
}

// Catches the clone left at its old commits by a filing that held a directory back, which the next filing lays again and stops on.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_held_filing_leaves_the_clone_on_staging_at_one_commit_that_keeps_what_was_held() {
    let w = World::new("old-copies-place", UNSET);
    committed(&w, &[(A, "first\n"), (DRAFT_MD, DRAFT)], "467: drafted");
    w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let on_it = "the clone on it, at one commit that keeps what was held";
    assert!(said.stdout.contains(on_it), "{}", said.stdout);
    let tip = w.rev(*STAGING);
    assert_eq!((w.rev("HEAD^"), w.rev(REF)), (tip.clone(), w.rev("HEAD")));
    let own_change = git(&w.root, &["diff", "--name-only", &tip, "HEAD"]);
    assert_eq!(own_change, DRAFT_MD);
    let body = git(&w.root, &["log", "-1", "--format=%b"]);
    assert!(body.contains("467: drafted"), "{body}");
    assert!(git(&w.root, &["status", "--porcelain"]).is_empty());
    // staging changes the file it took; the clone's next filing lays nothing of it again, and its place moves on with the draft
    hand_in_at(&w.tool, &[(A, "a hand-in's\n")]);
    with_task(&w.root, "T10");
    let said = file(&w.root, "T10 filed", &own("T10"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(holds_task(&w.root, *STAGING, "T10") && lacks(&w, DRAFT_MD));
    assert_eq!(at_tip(&w, A), "a hand-in's");
    assert_eq!(w.rev("HEAD^"), w.rev(*STAGING));
    let body = git(&w.root, &["log", "-1", "--format=%b"]);
    assert!(
        body.contains("467: drafted") && !body.contains("kept on"),
        "{body}"
    );
    // a filing with nothing but the draft left: the clone moved onto the tip all the same, then left where it stands
    hand_in_at(&w.tool, &[(A, "a second's\n")]);
    for _ in 0..2 {
        let said = file(&w.root, "", &[], None);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert!(
            said.stdout.contains("held back, not filed"),
            "{}",
            said.stdout
        );
        assert_eq!(w.rev("HEAD^"), w.rev(*STAGING), "{}", said.stdout);
    }
}

// The clone with uncommitted work in a file that staging changed: it cannot move, its place is kept by ref, and the checkout named keeps the draft.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_clone_that_cannot_move_after_a_held_filing_is_told_the_commit_that_keeps_the_draft() {
    let w = World::new("old-copies-unmoved", UNSET);
    committed(&w, &[(A, "first\n"), (DRAFT_MD, DRAFT)], "467: drafted");
    hand_in_at(
        &w.tool,
        &[(SPEC_MD, &format!("{FAITHFUL_SPEC}- a hand-in's\n"))],
    );
    put(&w.root, SPEC_MD, &format!("{FAITHFUL_SPEC}- an agent's\n"));
    let head = w.rev("HEAD");
    let said = super::super::file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        (w.rev("HEAD"), w.rev(&format!("{REF}^1"))),
        (head.clone(), head)
    );
    let then = said.stdout.split("checkout --detach ").nth(1).unwrap();
    let place = then.split_whitespace().next().unwrap();
    assert_eq!(w.rev(&format!("{place}^")), w.rev(*STAGING));
    assert_eq!(
        git(&w.root, &["show", &format!("{place}:{DRAFT_MD}")]),
        DRAFT.trim()
    );
}

// A hand-in that lands in the held directory as the filing ends: the clone's place stands on the filing's own commit where the two do not
// merge, and holds both where they do.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn the_place_of_what_was_held_takes_a_hand_in_since_or_stands_below_it() {
    use super::super::held::{place, Held};
    let w = World::new("old-copies-crossed", UNSET);
    let tip = w.rev(*STAGING);
    committed(&w, &[(DRAFT_MD, DRAFT)], "467: drafted");
    let head = w.rev("HEAD");
    let held = [Held {
        dir: "specs/open/features/467-a".to_owned(),
        why: String::new(),
    }];
    let of = |filed: &str| place(&w.root, [&tip, &head, &head], [filed, &tip], &held).unwrap();
    let beside = hand_in_at(&w.tool, &[(A, "a\n")]);
    assert_eq!(w.rev(&format!("{}^", of(&beside))), beside);
    let crossed = hand_in_at(&w.tool, &[(DRAFT_MD, "another's\n")]);
    assert_eq!(w.rev(&format!("{}^", of(&crossed))), tip);
}

// The clone's filing stops on a text `staging` held and has changed since: `staging`'s side is the answer, its undone change stays undone,
// and what else the clone holds is filed. A text `staging` never held still stops it.
// Asserts FILING_REPLAYED_NEVER_MERGED.old_copy_gives_way.
#[test]
fn a_stop_on_texts_staging_held_and_changed_since_keeps_its_side_and_files_the_rest() {
    let w = World::new("old-copies-side", UNSET);
    let (b, c) = ("docs/records/b.md", "docs/records/c.md");
    put(&w.root, b, "b\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "b"]);
    git(&w.root, &["update-ref", *STAGING, "HEAD"]);
    // the clone's three texts in one commit, which staging took one by one: changed one since, undid one, and never had the third
    committed(&w, &[(A, "first\n"), (b, "b2\n"), (c, "c\n")], "three");
    w.hand_in(&[(A, "first\n"), (b, "b2\n")]);
    w.hand_in(&[(A, "changed since\n"), (b, "b\n")]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let how = format!("so staging's side is kept: {A}, {b}");
    assert!(said.stdout.contains(&how), "{}", said.stdout);
    assert_eq!(
        [at_tip(&w, A), at_tip(&w, b), at_tip(&w, c)],
        ["changed since", "b", "c"]
    );
    assert_eq!(w.rev("HEAD"), w.rev(*STAGING));
    // nothing but old copies: staging is not moved, and the clone is
    let tip = w.hand_in(&[(A, "once more\n")]);
    let tip2 = w.hand_in(&[(A, "and again\n")]);
    committed(&w, &[(A, "once more\n")], "an old copy");
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!((w.rev(*STAGING), w.rev("HEAD")), (tip2.clone(), tip2));
    assert_ne!(tip, w.rev("HEAD"));
    // a text of the clone's own beside an old copy: stopped, staging unmoved
    w.hand_in(&[(A, "x\n"), (b, "theirs\n")]);
    let tip = w.hand_in(&[(A, "y\n")]);
    committed(&w, &[(A, "x\n"), (b, "mine\n")], "its own words");
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains(b), "{}", said.stderr);
    assert_eq!(w.rev(*STAGING), tip);
}

// Catches a feature's finished task, or one moved to a standalone one, back on `staging` as open; a task opened again is left so.
// Asserts FILING_REPLAYED_NEVER_MERGED.end_verified.
#[test]
fn a_feature_s_closed_task_and_a_moved_one_do_not_come_back_and_one_opened_again_does() {
    let w = World::new("old-copies-ended", UNSET);
    let (ten, five) = (task_file(HOME, "T10"), task_file(HOME, "T5"));
    let closed = ten.replace("/tasks/", "/tasks/closed/");
    let text = "---\nid: F451.T10\ntitle: done work\n---\n";
    let became = "specs/open/standalone-tasks/S30.md";
    w.hand_in(&[
        (&closed, text),
        (became, "---\nid: S30\ntitle: moved work\n---\n"),
        (
            "specs/task-map.tsv",
            "451 T5\tS30\t2027-01-01\n451 T6\tS31\t2027-01-01\n",
        ),
    ]);
    git(&w.root, &["checkout", "-q", "--detach", *STAGING]);
    // one copy written since a header is quoted, the other before
    let quoted = "---\nid: F451.T10\ntitle: 'done work'\n---\n";
    let six = task_file(HOME, "T6");
    let moved = "---\nid: F451.T5\ntitle: moved work\n---\n";
    committed(
        &w,
        &[(&ten, quoted), (&five, moved), (&six, moved)],
        "a hand merge's copies",
    );
    let (to, told) = dropped(&w.root, *STAGING, &w.rev("HEAD")).unwrap();
    assert!(
        told.contains(&format!("taken out: {ten}, {five}\n")),
        "{told}"
    );
    let left = git(
        &w.root,
        &["ls-tree", "-r", "--name-only", &to, "specs/open"],
    );
    // one whose line names a task that stands nowhere is kept, so that none is lost
    assert!(
        left.contains(&six) && left.contains(became) && !left.contains(&five),
        "{left}"
    );
    // opened again: the closed file moved back
    git(&w.root, &["checkout", "-q", "--detach", *STAGING]);
    git(&w.root, &["mv", &closed, &ten]);
    git(&w.root, &["commit", "-qm", "T10 is opened again"]);
    let head = w.rev("HEAD");
    assert_eq!(
        dropped(&w.root, *STAGING, &head).unwrap(),
        (head, String::new())
    );
}

// Catches a new task held with its feature's directory for another file of it, as F536.T08 was for T07's unwritten plan section.
// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_new_task_in_a_held_directory_is_filed_and_the_rest_of_it_is_not() {
    let w = World::new("old-copies-new-task", UNSET);
    put(
        &w.root,
        SPEC_MD,
        &FAITHFUL_SPEC.replace("FAITHFUL", "not yet reviewed"),
    );
    with_task(&w.root, "T10");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the spec changed, and a task"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains(&format!("held back, not filed: {HOME}")),
        "{}",
        said.stdout
    );
    assert!(holds_task(&w.root, *STAGING, "T10"));
    assert_eq!(at_tip(&w, SPEC_MD), FAITHFUL_SPEC.trim());
    assert_eq!(
        git(&w.root, &["diff", "--name-only", *STAGING, "HEAD"]),
        SPEC_MD
    );
}

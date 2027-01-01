// A late note (`folded::LATE`) that the builder's own tree held, and so stood in front of it in `make plan-section`, loses its mark in
// the hand-in's commit, so that the tick closes it with its task as built. One the tree did not hold keeps its mark.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_plan::plan::folded::{FOLDED, LATE};

use super::super::{late, Named};
use super::{
    clear, commit, filed, files, found_saying, handed, handed_at_head, handed_out, landed, pool,
    DONE, SCRATCH,
};

const AT: &str = "specs/open/features/9001-x/tasks/F9001.T01.md";

// T01's own file with `notes` folded in.
fn one(notes: &str) -> String {
    format!("---\nid: F9001.T01\ntitle: one\ntype: Lane\n---\n\n{notes}")
}

// The hand-in's commit holds its tick: T01 ticked, and the late note `slip` kept open as a box of its own (`T01a`). Its mark kept it
// from being archived, unbuilt, with T01.
fn kept_open(root: &std::path::Path, slip: &str) {
    let open = karo_records::features::tasks::all_text_at(root, DONE, "9001");
    assert!(
        open.contains(&format!(
            "- [ ] T01a [touches: none] {slip} [description] {slip} (folded into T01 late"
        )),
        "{open}"
    );
    assert!(
        karo_records::features::tasks::archived(&open, "T01"),
        "{open}"
    );
}

// A hand-in that stopped on a conflict and resumed after its base moved commits its scratch again on the old base. That base's file
// of T01 holds a late note filed before the first attempt, which the builder never saw. The note keeps its mark, because across the resume the
// comparison reads the first scratch commit, the tree as the builder held it.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_the_base_held_keeps_its_mark_across_a_resume_whose_base_moved() {
    let (_dir, root, tree) = pool("hand-in-late-moved");
    karo_gate_core::ci::fixtures::plan_clear(&root, super::HOME, &["T01"]);
    commit(&root, "a task", &[(AT, &one(""))]);
    handed_out(&root, &tree);
    let unseen = one(&format!("{FOLDED}a slip{LATE}t01 held T01]\n"));
    let lib = ("rust/lib.rs", "fn base() {}\n");
    commit(&root, "a later note", &[(AT, &unseen), lib]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    let said = handed_at_head(&tree, &clear);
    assert_eq!(said.code, 2, "{}", said.stderr);
    commit(
        &root,
        "the base moves",
        &[("rust/later.rs", "fn later() {}\n")],
    );
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    let resumed = handed_at_head(&tree, &clear);
    landed(&resumed);
    assert!(
        resumed.stdout.contains("the base moved"),
        "{}",
        resumed.stdout
    );
    assert!(
        !resumed.stdout.contains("handed in unmarked"),
        "{}",
        resumed.stdout
    );
    kept_open(&root, "a slip");
}

// A lost swap carries the hand-in's commit, the base and the work, onto the new tip and asks of its notes again. That commit's file
// of T01 holds a late note the base held, which the builder never saw, and the note keeps its mark.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_the_base_held_keeps_its_mark_across_a_lost_swap_s_carry() {
    let (_dir, root, t01, t02) = super::staged::two("hand-in-late-carried");
    filed(&root, "a task", &["T02 two"], &[(AT, &one(""))]);
    handed_out(&root, &t01);
    let unseen = one(&format!("{FOLDED}a slip{LATE}t01 held T01]\n"));
    commit(&root, "a later note", &[(AT, &unseen)]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    put(&t02, "rust/b.rs", "fn b() {}\n");
    let once = std::rc::Rc::new(std::cell::Cell::new(false));
    let (t02_, once_) = (t02.clone(), std::rc::Rc::clone(&once));
    let _seam = super::staged::Seam::set(move || {
        if !once_.replace(true) {
            landed(&super::staged::second(&t02_));
        }
    });
    let said = handed(&t01, &clear);
    landed(&said);
    assert!(said.stdout.contains("after a lost swap"), "{}", said.stdout);
    assert!(
        !said.stdout.contains("handed in unmarked"),
        "{}",
        said.stdout
    );
    kept_open(&root, "a slip");
}

// A stop that kept no held file: its resume reads the scratch commit it stands at as the first one, and one that kept it reads that.
#[test]
fn a_stop_with_no_held_file_resumes_from_its_scratch_commit() {
    let (_dir, _root, tree) = pool("hand-in-late-unheld");
    let base = git(&tree, &["rev-parse", "HEAD"]);
    commit(&tree, "the work", &[("rust/held.rs", "fn held() {}\n")]);
    let work = git(&tree, &["rev-parse", "HEAD"]);
    git(&tree, &["reset", "-q", &base]);
    git(&tree, &["update-ref", SCRATCH, &work]);
    put(&files(&tree), "9001-T01.base", &base);
    let f = found_saying(&tree, "9001 T01: the work");
    for (kept, read) in [(None, &work), (Some(""), &work), (Some(&base[..]), &base)] {
        if let Some(kept) = kept {
            put(&files(&tree), "9001-T01.held", kept);
        }
        let mut hand = super::super::hand_of(&f, Named::default()).unwrap();
        super::super::resumed(&mut hand, SCRATCH, None).unwrap();
        assert_eq!(&hand.held, read);
    }
}

// The note its tree held goes with it to `tasks/closed/`, and the one filed later is a file.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_in_a_task_s_own_file_is_unmarked_where_the_tree_held_it() {
    let (_dir, root, tree) = pool("hand-in-late-file");
    let own = AT;
    let seen = one(&format!("{FOLDED}a quote{LATE}b2 held T01]\n"));
    filed(&root, "a note", &["T02 two"], &[(own, &seen)]);
    handed_out(&root, &tree);
    let unseen = format!("{seen}{FOLDED}a slip{LATE}t01 held T01]\n");
    commit(&root, "a later note", &[(own, &unseen)]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed_at_head(&tree, &clear);
    landed(&said);
    assert!(said.stdout.contains("a quote"), "{}", said.stdout);
    let at = |rel: &str| {
        git(
            &root,
            &[
                "show",
                &format!("{DONE}:specs/open/features/9001-x/tasks/{rel}"),
            ],
        )
    };
    let closed = at("closed/F9001.T01.md");
    // the unmarked note is the file's whole text
    assert!(
        closed.ends_with(&format!("---\n\n{FOLDED}a quote")),
        "{closed}"
    );
    let kept = at("F9001.T01a.md");
    assert!(
        kept.contains("title: a slip\ndescription: 'a slip (folded into T01 late"),
        "{kept}"
    );
}

// A standalone hand-in reads its own task's file at the first scratch commit, as it stood there: a note filed on it since keeps its mark.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_on_a_standalone_task_is_unmarked_where_the_tree_held_it() {
    let (_dir, root, tree) = pool("hand-in-late-standalone");
    let own = "specs/open/standalone-tasks/S1.md";
    let note = |text: &str| format!("---\nid: S1\ntitle: one\ntype: Lane\n---\n\n{text}");
    let seen = note(&format!("{FOLDED}a quote{LATE}b2 held S1]\n"));
    let other = "---\nid: S2\ntitle: two\ntype: Lane\n---\n\nnone\n";
    filed(
        &root,
        "two tasks",
        &["T02 two"],
        &[(own, &seen), ("specs/open/standalone-tasks/S2.md", other)],
    );
    super::register(
        &root,
        karo_text::builder_pool::Tree {
            tree: tree.clone(),
            feature: "standalone".to_owned(),
            tasks: vec!["S1".to_owned()],
            since: String::new(),
        },
    );
    handed_out(&root, &tree);
    let args = ["S1".to_owned(), "standalone".to_owned()];
    let words = super::Words {
        msg: "S1: the work",
        guard: "",
        model: "",
    };
    let f = super::super::builder_done::found(&args, &tree, words).unwrap();
    let mut hand = super::super::hand_of(&f, Named::default()).unwrap();
    hand.held = git(&tree, &["rev-parse", "HEAD"]);
    // the work stands on a base that has gained a note since
    let unseen = format!("{FOLDED}a slip{LATE}t01 held S1]\n");
    put(&tree, own, &format!("{seen}{unseen}"));
    let said = late::seen(&hand).unwrap();
    assert!(said.contains("S1's late note(s)"), "{said}");
    assert!(said.contains("a quote") && !said.contains("a slip"));
    let now = std::fs::read_to_string(tree.join(own)).unwrap();
    let want = note(&format!("{FOLDED}a quote\n{unseen}"));
    assert_eq!(now, want);
}

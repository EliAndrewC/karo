// A whole hand-in over each green a builder may have, on repositories in memory: the greens are the lines the live script writes ([`green`]),
// which `e2e` holds to it.

use super::*;

// Would catch a hand-in that goes on with a crate nobody tested, or one that asks for a build where only a document moved.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_hand_in_is_refused_until_a_green_stands_for_what_it_holds() {
    let (_dir, root, t01, _t02) = world("confirmed");
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    put(&t01, "rust/two/src/lib.rs", "fn two() {}\n");
    let refused = |reason: &str| has(&why(&t01), reason);
    // refused before anything was applied
    let said = handed(&t01, &clear);
    let untested = "run `make builder-checks CRATE=\"rust/one rust/two\"` to its green";
    nothing_done(&root, &said, 2, untested);
    assert!(!said.stderr.contains("the work applied onto"));
    green(&t01, &["one"]);
    refused("run `make builder-checks CRATE=\"rust/two\"` to its green");
    // each crate's own green counts, whichever run it was of
    green(&t01, &["rust/two/"]);
    // the code moved: the greens before it are of other code
    put(&t01, "rust/one/src/lib.rs", "fn one() { more() }\n");
    refused("CRATE=\"rust/one rust/two\"");
    green(&t01, &["one", "two"]);
    // a comment and a document since: the quick checks alone
    put(&t01, "rust/one/src/lib.rs", "// why\nfn one() { more() }\n");
    put(&t01, "specs/open/features/9002-y/notes.md", "a note\n");
    refused("since the last one these moved: rust/one/src/lib.rs, specs/open/features/9002-y/notes.md), and a hand-in checks nothing itself (516 T01) - run `make builder-checks` with no CRATE=");
    green(&t01, &[]);
    // the crates' tests alone are no green of the quick checks
    put(&t01, "docs/b.md", "b\n");
    green(&t01, &["--tests", "one", "two"]);
    refused("since the last one these moved: docs/b.md)");
    green(&t01, &[]);
    // a builder's scratch is no part of what is handed in
    put(&t01, "note.out", "scratch\n");
    landed(&handed(&t01, &clear));
}

// Why the stop standing in `tree` may not be resumed, "" where it may.
fn still(tree: &Path) -> String {
    let f = found_saying(tree, "9001 T01: the work");
    let hand = hand_of(&f, Named::default()).unwrap();
    super::super::edited(&hand, None)
        .unwrap()
        .unwrap_or_default()
}

// A conflict resolved by hand in code is code nobody tested: asked again until its green, and then not of the whole tree.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_resume_is_asked_for_the_code_edited_since_its_stop() {
    let (_dir, root, t01, t02) = world("confirmed-resume");
    let file = "rust/one/src/lib.rs";
    put(&t01, file, "fn ours() {}\n");
    green(&t01, &["one"]);
    put(&t02, file, "fn theirs() {}\n");
    green(&t02, &["one"]);
    landed(&second(&t02));
    nothing_done(&root, &handed(&t01, &clear), 2, "STOPPED");
    put(&t01, file, "fn ours() {}\nfn theirs() {}\n");
    git(&t01, &["add", "--", file]);
    let said = handed(&t01, &clear);
    nothing_done(&root, &said, 2, "CRATE=\"rust/one\"");
    // the refused run is not taken for the stop: what was edited since it is asked for again
    has(&still(&t01), "CRATE=\"rust/one\"");
    put(&t01, "tool.py", "x = 1\n");
    has(&still(&t01), "tool.py is of a kind");
    std::fs::remove_file(t01.join("tool.py")).unwrap();
    green(&t01, &["one"]);
    put(&t01, "docs/since.md", "a\n");
    let said = handed(&t01, &clear);
    landed(&said);
    has(&said.stdout, "refs/heads/staging moved to it");
}

// Would catch a suite slowed or broken while a conflict was resolved and handed in with no run of it, a green of the crates alone taken for
// one of the suite, and a suite asked for an edit that is not its own.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
#[test]
fn a_resume_is_asked_for_the_suites_edited_since_its_stop() {
    let (_dir, root, t01, t02) = world("confirmed-suites");
    let file = "tests/hooks/test-a-hooks.sh";
    put(&t01, file, "ours\n");
    green(&t01, &[]);
    put(&t02, file, "theirs\n");
    green(&t02, &[]);
    landed(&second(&t02));
    nothing_done(&root, &handed(&t01, &clear), 2, "STOPPED");
    put(&t01, file, "ours\ntheirs\n");
    git(&t01, &["add", "--", file]);
    let asked = "as they stand: test-a-hooks.sh - run `make builder-checks` with no CRATE=";
    nothing_done(&root, &handed(&t01, &clear), 2, asked);
    green(&t01, &["--tests", "one"]);
    has(&still(&t01), asked);
    green(&t01, &[]);
    put(&t01, "tests/hooks/shared.sh", "a helper\n");
    assert_eq!(still(&t01), "");
    put(&t01, file, "ours\ntheirs\nsleep 9\n");
    has(&still(&t01), asked);
}

// Would catch `ONTO_STAGING=1`, which asks no green, opening a way in for work nobody tested: its stop resumed by a plain hand-in, and the
// work it left on the tip, are each asked for every crate the work changes and for the quick checks.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn work_brought_onto_staging_is_handed_in_on_its_green_alone() {
    brought_asks_its_green(false);
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_bring_resumed_is_handed_in_on_its_green_alone() {
    brought_asks_its_green(true);
}

// Work that `ONTO_STAGING=1` stopped over, its stop then `resumed` by a plain hand-in, or ended by the same command again.
fn brought_asks_its_green(resumed: bool) {
    let (_dir, root, t01, t02) = world("confirmed-brought");
    let file = "rust/one/src/lib.rs";
    put(&t01, file, "fn ours() {}\n");
    put(&t01, "rust/two/src/lib.rs", "fn untested() {}\n");
    put(&t02, file, "fn theirs() {}\n");
    green(&t02, &["one"]);
    landed(&second(&t02));
    let args = ["T01".to_owned(), "9001".to_owned()];
    let bring = || super::super::super::onto_staging::run(&args, &t01, Named::default());
    let said = bring();
    nothing_done(&root, &said, 2, "STOPPED");
    assert!(!said.stderr.contains("no check again"));
    assert_eq!(settled(&t01), 0);
    put(&t01, file, "fn ours() {}\nfn theirs() {}\n");
    git(&t01, &["add", "--", file]);
    if !resumed {
        assert_eq!(bring().code, 0);
    }
    // what the hand-in asks of a stop it resumes, and of a tree that none stopped in
    let asked = || if resumed { still(&t01) } else { why(&t01) };
    let refused = |reason: &str| has(&asked(), reason);
    refused("CRATE=\"rust/one rust/two\"");
    green(&t01, &["one"]);
    refused("CRATE=\"rust/two\"");
    green(&t01, &["one", "two"]);
    put(&t01, "docs/since.md", "a\n");
    refused("since the last one these moved: docs/since.md)");
    green(&t01, &[]);
    assert_eq!(asked(), "");
    if resumed {
        landed(&handed(&t01, &clear));
    }
}

// The exit of `meets-staging settled` in `tree`: 4 where `make builder-checks` is to compile nothing.
fn settled(tree: &Path) -> i32 {
    super::super::super::foreseen::cli(&["settled".to_owned()], tree).code
}

// Would catch a builder left to compile again after a conflict in documents, by its own checks or by `ONTO_STAGING=1`, as 10 of 52 did; and
// code edited since the stop let past its green, a stop in a tree that moved off its base taken for one, and a tree with no stop.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.documents_told.
#[test]
fn a_stop_in_documents_alone_owes_no_compile_and_neither_does_the_tree_brought_onto_staging() {
    let (_dir, root, t01, t02) = world("confirmed-settled");
    let (file, page) = ("rust/one/src/lib.rs", "docs/process/X/a.jsonl");
    put(&t01, file, "fn ours() {}\n");
    put(&t01, page, "{\"ours\": 1}\n");
    green(&t01, &["one"]);
    assert_eq!((settled(&root), settled(&t01)), (0, 0));
    put(&t02, page, "{\"theirs\": 1}\n");
    green(&t02, &[]);
    landed(&second(&t02));
    let said = handed(&t01, &clear);
    nothing_done(&root, &said, 2, "STOPPED");
    has(&said.stderr, "so it asks for no check again");
    assert_eq!(settled(&t01), 4);
    put(&t01, page, "{\"ours\": 1}\n{\"theirs\": 1}\n");
    git(&t01, &["add", "--", page]);
    assert_eq!(settled(&t01), 4);
    let edited_and_back = || {
        put(&t01, file, "fn edited() {}\n");
        assert_eq!(settled(&t01), 0);
        put(&t01, file, "fn ours() {}\n");
        assert_eq!(settled(&t01), 4);
    };
    edited_and_back();
    let base = files(&t01).join("9001-T01.base");
    let was = std::fs::read_to_string(&base).unwrap();
    std::fs::write(&base, "another").unwrap();
    assert_eq!(settled(&t01), 0);
    std::fs::write(&base, was).unwrap();
    // brought onto `staging` all the same, its crates keep their green and only the quick checks are owed
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = super::super::super::onto_staging::run(&args, &t01, Named::default());
    assert_eq!(said.code, 0, "{}", said.stderr);
    has(&said.stdout, "its crates keep the green");
    has(&why(&t01), "run `make builder-checks` with no CRATE=");
    green(&t01, &[]);
    edited_and_back();
    assert_eq!(why(&t01), "");
    landed(&handed(&t01, &clear));
}

// Would catch a hand-in that asks for the crates again after a plan section was written while they were tested: the quick checks alone.
// Asserts CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green.
#[test]
fn a_plan_section_written_while_the_tests_ran_costs_no_second_build() {
    let (_dir, _root, t01, _t02) = world("confirmed-beside");
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    // what the script keeps of a green over which only documents moved
    green(&t01, &["--tests", "one"]);
    put(&t01, "specs/open/features/9002-y/notes.md", "a note\n");
    has(&why(&t01), "run `make builder-checks` with no CRATE=");
    green(&t01, &[]);
    assert_eq!(why(&t01), "");
}

// A list the builder's green left unwritten, or that lacks what `staging` gained since, is written by the hand-in. Would catch a hand-in
// that takes the lists for the green's own.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_hand_in_writes_the_list_its_green_and_staging_s_move_left_short() {
    let (_dir, root, t01, t02) = world("confirmed-lists");
    let list = "docs/process/FLOW_RULE/refs.json";
    put(&root, "docs/process/FLOW_RULE/CLAUDE.md", "the summary\n");
    put(&root, "docs/process/FLOW_RULE/why.md", "Why.\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the decision"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    for (tree, file) in [(&t01, "docs/one.md"), (&t02, "docs/two.md")] {
        git(tree, &["checkout", "-q", "--detach", "refs/heads/staging"]);
        put(tree, file, "under FLOW_RULE\n");
        green(tree, &[]);
    }
    let stored = || git(&root, &["show", &format!("refs/heads/staging:{list}")]);
    landed(&second(&t02));
    assert!(stored().contains("docs/two.md"), "{}", stored());
    landed(&handed(&t01, &clear));
    let both = stored();
    assert!(both.contains("docs/one.md"), "{both}");
    assert!(both.contains("docs/two.md"), "{both}");
}

// Would catch a resume that takes in documents its builder's last check found at fault, as 525 T02's was, and one refused where the
// check's red is of a text since mended.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_resume_over_a_red_of_what_the_tree_holds_is_refused() {
    let (_dir, root, t01, t02) = world("confirmed-red");
    put(&t01, "docs/a.md", "ours\n");
    green(&t01, &[]);
    put(&t02, "docs/a.md", "theirs\n");
    green(&t02, &[]);
    landed(&second(&t02));
    nothing_done(&root, &handed(&t01, &clear), 2, "STOPPED");
    put(&t01, "docs/a.md", "ours\ntheirs\n");
    git(&t01, &["add", "--", "docs/a.md"]);
    let last = |now: &str| {
        format!("builder-checks\t2\t2026-12-28T00:00:00Z\t{now}\tthe.log\tmake builder-checks\n")
    };
    printing("bash", &last("stands"));
    let why = "last check, `make builder-checks`, is red over exactly what it holds";
    has(&still(&t01), why);
    printing("bash", &last("moved"));
    assert_eq!(still(&t01), "");
}

// The corners of a hand-in that no whole run above reaches: the refusals of a git or a file that fails, and a timed trial's hand-in.

use std::path::Path;
use std::time::{Duration, SystemTime};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_tree::builder_tree::built_times;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool;

use super::super::super::tests::has;
use super::super::{common_of, hand_of, io, none as clear, others, page, report_under, Named};
use super::{
    commit, filed, found_saying, handed_at_head, handed_at_head_saying, handed_out, landed,
    nothing_done, pool, refusing, register, stepping, DONE,
};

const STANDALONE: &str = "specs/open/standalone-tasks";

fn task(id: &str, more: &str) -> String {
    format!("---\nid: {id}\ntitle: one\ntype: Lane\n{more}---\n\nWhy.\n")
}

// Would catch a file step's error lost, a tree in no repository taken for one with a base, and a report asked of no home.
// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
#[test]
fn a_file_a_repository_and_a_report_that_fail_say_why() {
    let full = io::<()>(Err(std::io::Error::other("full")));
    assert_eq!(full, Err("full".to_owned()));
    let dir = TempDir::new("hand-in-no-repo");
    let why = common_of(dir.path()).unwrap_err();
    assert!(why.ends_with("the hand-in's base cannot be read"), "{why}");
    assert!(report_under("")(dir.path(), "9009").is_err());
}

// Would catch a source written again by an undone hand-in left newer than the build made of it.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn an_undone_hand_in_gives_the_sources_the_times_they_were_built_at() {
    let (dir, _root, tree) = pool("hand-in-times-back");
    commit(&tree, "the work", &[("rust/own.rs", "fn own() {}\n")]);
    put(&dir, ".cache/l7r-cargo-target/t01/build.log", "");
    let cache = dir.join(".cache/l7r-cargo-target/t01");
    let own = tree.join("rust/own.rs");
    let old = SystemTime::now() - Duration::from_secs(3600);
    let set = |at| {
        let file = std::fs::File::options().append(true).open(&own).unwrap();
        file.set_modified(at).unwrap();
    };
    set(old);
    built_times::note(&tree, &cache, &git(&tree, &["rev-parse", "HEAD"]));
    set(SystemTime::now());
    let f = found_saying(&tree, "9001 T01: the work");
    let home = dir.to_string_lossy().into_owned();
    let named = Named {
        home: &home,
        ..Named::default()
    };
    hand_of(&f, named).unwrap().times_back();
    assert_eq!(own.metadata().unwrap().modified().unwrap(), old);
}

// Would catch another task's file changed by a hand-in and said of nobody, or its own named as another's.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.others_files_said.
// SLOW: it asks real git, as the repository in memory has no `--diff-filter`
#[test]
fn a_change_under_specs_that_is_not_the_hand_in_s_own_is_named() {
    // the repository in memory has no `--diff-filter`
    super::on_git();
    let (_dir, _root, tree) = pool("hand-in-others");
    let paths = [
        "specs/open/features/9001-x/plan.md",
        "specs/open/features/500-y/plan.md",
        "specs/open/standalone-tasks/S1.md",
        "specs/open/standalone-tasks/S2.md",
        "specs/open/standalone-tasks/plan.md",
    ];
    let files = |text: &'static str| paths.map(|p| (p, text));
    commit(&tree, "filed", &files("one\n"));
    let base = git(&tree, &["rev-parse", "HEAD"]);
    commit(&tree, "changed", &files("two\n"));
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    let done = [("standalone".to_owned(), "S1".to_owned())];
    let tasks = ["T01".to_owned()];
    let said = others::notice((&tree, &base, &sha), ("9001-x", &tasks), &done).unwrap();
    has(&said, "it changes 2 file(s)");
    has(&said, "500-y/plan.md, specs/open/standalone-tasks/S2.md - ");
    let own = others::notice((&tree, &sha, &sha), ("9001-x", &tasks), &done);
    assert_eq!(own, Ok(String::new()));
}

// Would catch a page said written where the write failed.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.compared_file_by_hand_in.
#[test]
fn a_page_that_cannot_be_written_is_not_said_written() {
    let dir = TempDir::new("hand-in-page");
    put(&dir, "Makefile", "help: ## Says the targets\n\techo\n");
    // a file where the page's directory belongs
    put(&dir, "docs/generated", "");
    assert_eq!(page::regenerated(dir.path(), &["Makefile".to_owned()]), "");
}

// A pool tree held by the standalone tasks `held`, S1 filed a timed trial and S2 not, with work of its own.
fn trial(tag: &str, held: &[&str]) -> (TempDir, std::path::PathBuf, std::path::PathBuf) {
    let (dir, root, tree) = pool(tag);
    let one = task("S1", "trial: quick\n");
    let two = task("S2", "");
    let home = |id: &str| format!("{STANDALONE}/{id}.md");
    filed(
        &root,
        "two tasks",
        &["T02 two"],
        &[(&home("S1"), &one), (&home("S2"), &two)],
    );
    karo_gate_core::ci::fixtures::plan_clear(&root, STANDALONE, &["S1", "S2"]);
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "standalone".to_owned(),
        tasks: held.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    };
    register(&root, held);
    handed_out(&root, &tree);
    put(&tree, "rust/trial.rs", "fn trial() {}\n");
    (dir, root, tree)
}

fn hand_in(tree: &Path, tasks: &str) -> karo_gate_core::Reply {
    super::at_head(tree);
    let args = [tasks.to_owned(), "standalone".to_owned()];
    super::run(&args, tree, ("S1: the work", "", ""), &clear)
}

// Would catch a timed trial's code reaching `staging`, or lost.
// Asserts LANDING_TAKES_FINISHED_WORK.trial_code_kept_off.
// SLOW: the whole hand-in is run on a repository in memory, since what is asked is where its commits end up
#[test]
fn a_trial_s_code_is_kept_off_staging() {
    let (_dir, root, tree) = trial("hand-in-trial", &["S1"]);
    let said = hand_in(&tree, "S1");
    landed(&said);
    has(
        &said.stdout,
        "hand-in: a timed trial - staging took its closed",
    );
    has(&said.stdout, "refs/karo/trial/S1");
    let on_staging = git(
        &root,
        &["ls-tree", "-r", "--name-only", "refs/heads/staging"],
    );
    assert!(!on_staging.contains("rust/trial.rs"), "{on_staging}");
    let kept = git(&root, &["show", "refs/karo/trial/S1:rust/trial.rs"]);
    assert_eq!(kept, "fn trial() {}");
}

// Would catch one commit carrying both a trial's code and a task's.
// Asserts LANDING_TAKES_FINISHED_WORK.trial_code_kept_off.
// SLOW: the whole hand-in is run on a repository in memory, since what is asked is that the refusal undoes its earlier steps
#[test]
fn a_trial_handed_in_with_a_task_that_is_none_is_refused() {
    let (_dir, root, tree) = trial("hand-in-trial-mixed", &["S1", "S2"]);
    let said = hand_in(&tree, "S1,S2");
    assert_eq!(said.code, 2, "{}", said.stderr);
    has(&said.stderr, "a timed trial's code is kept off staging");
    let all = git(
        &root,
        &["for-each-ref", "--format=%(refname)", "refs/karo/trial"],
    );
    assert_eq!(all, "");
}

// Would catch a task ticked whose message leaves its rest filed nowhere, or whose file waits on a task that is nowhere.
// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
// SLOW: the whole hand-in is run on a repository in memory, since what is asked is that the refusal undoes its earlier steps
#[test]
fn a_rest_filed_nowhere_and_a_dead_wait_are_refused_by_the_tick() {
    let (_dir, root, tree) = pool("hand-in-rest-unfiled");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed_at_head_saying(&tree, &clear, "9001 T01: x\n\nLeaves open: T51 -> T999\n");
    nothing_done(&root, &said, 2, "hand-in: refused by the tick");
    has(&said.stderr, "names no open task its rest was filed as");
    let file = format!("{STANDALONE}/S1.md");
    put(&tree, &file, &task("S1", "waits-on: S999\n"));
    let said = handed_at_head(&tree, &clear);
    nothing_done(&root, &said, 2, "hand-in: refused by the tick");
    has(&said.stderr, "waits on S999");
}

// Would catch a hand-in that closes a feature and leaves its lookups behind where they could not be moved.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
// SLOW: the whole hand-in is run on a repository in memory, since what is asked is that the refusal undoes its earlier steps
#[test]
fn a_last_box_whose_lookups_cannot_go_standalone_is_refused() {
    let (_dir, root, tree) = pool("hand-in-lookup-stuck");
    let lookup =
        "---\nid: F9001.T08\ntitle: how long\ntype: Research\nresearch: physical\n---\n\nWhy.\n";
    filed(
        &root,
        "two tasks",
        &["T01 one"],
        &[
            ("specs/open/features/9001-x/tasks/F9001.T08.md", lookup),
            // a second file of the lookup, which its move refuses
            (
                "specs/open/features/9001-x/tasks/F9001.T8.md",
                &lookup.replace("T08", "T8"),
            ),
        ],
    );
    handed_out(&root, &tree);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed_at_head(&tree, &clear);
    nothing_done(&root, &said, 2, "hand-in: refused by the tick");
    has(&said.stderr, "could not be made standalone:\n");
}

// Would catch a resume that commits on a base that is gone.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
// SLOW: the whole hand-in is run on a repository in memory, since what is asked is that the refusal undoes its earlier steps
#[test]
fn a_resume_with_staging_gone_is_refused() {
    let (_dir, root, tree) = pool("hand-in-resume-no-staging");
    commit(&root, "theirs", &[("docs/a.md", "theirs\n")]);
    put(&tree, "docs/a.md", "mine\n");
    assert_eq!(handed_at_head(&tree, &clear).code, 2);
    put(&tree, "docs/a.md", "both\n");
    git(&tree, &["add", "--", "docs/a.md"]);
    git(&root, &["update-ref", "-d", "refs/heads/staging"]);
    let said = super::handed(&tree, &clear);
    has(&said.stderr, "refs/heads/staging does not exist");
    assert!(git(&root, &["for-each-ref", DONE]).is_empty());
}

// Would catch a hand-in that could not read what git holds unmerged and wrote a wait all the same.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept.
#[test]
fn a_wait_git_cannot_be_asked_about_is_not_written() {
    let (_dir, _root, tree) = pool("hand-in-wait-unread");
    stepping(refusing("ls-files --unmerged", "vetoed"));
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = super::super::waiting::run(&args, &tree, ("T02", ""));
    assert_eq!(said.code, 1);
    has(&said.stderr, "vetoed");
}

// Would catch a trial with nothing but its own file refused, or a second commit made of it.
// Asserts LANDING_TAKES_FINISHED_WORK.trial_code_kept_off.
// SLOW: the whole hand-in is run on a repository in memory, since what is asked is where its commits end up
#[test]
fn a_trial_with_no_code_lands_as_it_stands() {
    let (_dir, root, tree) = trial("hand-in-trial-bare", &["S1"]);
    std::fs::remove_file(tree.join("rust/trial.rs")).unwrap();
    let file = format!("{STANDALONE}/S1.md");
    put(&tree, &file, &task("S1", "trial: quick\nkind: x\n"));
    landed(&hand_in(&tree, "S1"));
    assert_eq!(git(&root, &["for-each-ref", "refs/karo/trial"]), "");
}

// What a builder filed in a tree released with nothing handed in: filed onto `staging` and taken out of the tree, the rest of its work left;
// or, where the door refuses, left there and said on the lane's log.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_records::features::task_view::FOLDED;
use karo_text::builder_pool::Tree;

use crate::builder_tree::back::{stepped, turned_back, waiting};
use crate::builder_tree::stopped_merge::{mark, Owed};
use crate::builder_tree::tests::develop::at_develop;
use crate::builder_tree::{finds, pool, run, Env, Pool};
use crate::told::{doors, layout_world, Told, REFUSING};
use crate::world::{common_of, pool_of, words};

const STAGING: &str = "refs/heads/staging";
// a door that no path of the tests is one it resolves
const FILING: &str = "no rule/";
const FOUND: &str = "specs/open/standalone-tasks/S9.md";
const OWN: &str = "specs/open/features/9001-x/tasks/F9001.T01.md";
const OF_A_FEATURE: &str = "specs/open/features/9001-x/tasks/F9001.T7.md";

// A described clone with `staging`, its tree b1 held for 9001 T01 with a file of half-built work, and the land doors `door`: one that moves
// `staging` to the commit it is given, or refuses it.
fn held(tag: &str, door: &str) -> (Told, PathBuf, PathBuf, Env) {
    let (dir, root) = layout_world(tag);
    let mut e = at_develop(&dir);
    e.staged = true;
    e.land = doors(door);
    put(&root, "specs/closed/standalone-tasks/S8.md", "closed\n");
    // the held task's own file is new in the tree
    git(&root, &["rm", "-q", "--ignore-unmatch", "--", OWN]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the tasks there are"]);
    for branch in ["refs/heads/develop", STAGING] {
        git(&root, &["update-ref", branch, "HEAD"]);
    }
    let taken = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    let b1 = dir.join("repo/.worktrees/b1");
    put(&b1, "half.rs", "half built\n");
    (dir, root, b1, e)
}

fn staged(root: &Path, path: &str) -> String {
    git(root, &["ls-tree", "--name-only", STAGING, "--", path])
}

// Would catch: a stopped builder's finds left in its tree, where the next handout pins them away unread (S2627), or filed with the
// half-built work beside them; the held task's own file, or one `staging` has closed since, filed as a find.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_release_files_the_finds_of_a_builder_that_handed_nothing_in_and_leaves_the_rest() {
    let (_dir, root, b1, e) = held("pool-finds", FILING);
    put(&b1, FOUND, "a find\n");
    put(&b1, OF_A_FEATURE, "a second\n");
    git(&b1, &["add", OF_A_FEATURE]);
    let closed = "specs/open/standalone-tasks/S8.md";
    let no_task = "specs/open/standalone-tasks/notes.md";
    for path in [OWN, closed, no_task] {
        put(&b1, path, "no find\n");
    }
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert!(freed.stdout.contains("filed onto staging"));
    for path in [FOUND, OF_A_FEATURE] {
        assert!(freed.stdout.contains(path), "{}", freed.stdout);
        assert_eq!(staged(&root, path), path);
        assert!(!b1.join(path).exists());
    }
    for path in [OWN, closed, no_task, "half.rs"] {
        assert_eq!(staged(&root, path), "");
        assert!(b1.join(path).exists(), "{path}");
    }
    let said = git(&root, &["log", "-1", "--format=%s", STAGING]);
    assert!(said.contains("S9") && said.contains("T7"), "{said}");
    assert!(said.contains("9001 T01"), "{said}");
    assert!(!git(&b1, &["status", "--porcelain"]).contains("T7"));
}

// Would catch: a find that the door refused told as filed or taken out of the tree, or its loss told to no one; and a tree that holds no
// find sent through the door.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_find_the_door_refuses_stays_in_the_tree_and_is_said_to_the_session() {
    let (_dir, root, b1, e) = held("pool-finds-refused", REFUSING);
    put(&b1, FOUND, "a find\n");
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert!(freed
        .stderr
        .contains("is NOT on staging (file-staged: STOPPED)"));
    assert!(b1.join(FOUND).exists());
    let log = karo_lane::lane_log::write::path(&common_of(&root));
    let lines = || karo_lane::lane_log::lines_with(&log, &["\"finds\""]);
    assert_eq!(lines().len(), 1);
    assert_eq!(lines()[0]["event"], "owed");
    assert_eq!(lines()[0]["info"], false);
    std::fs::remove_file(b1.join(FOUND)).unwrap();
    run(&words(&["take", "T02", "9001"]), &root, &e);
    let none = run(&words(&["release", "T02", "9001"]), &root, &e);
    assert!(!none.stderr.contains("NOT on staging"), "{}", none.stderr);
    assert_eq!(lines().len(), 1);
}

// Would catch: the finds of a hand-in that waits, or of a light tree's work given to a Rust builder, cleaned out of the tree ahead of its
// release and kept at a ref alone with the work (S1725); and a tree whose one change was a find kept as work.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn the_finds_of_a_tree_cleaned_before_its_release_are_filed_first() {
    type End = fn(&Pool, &Tree, &str, &Env);
    let ends: [(&str, End); 3] = [
        ("waits", |p, t, since, e| {
            let (_, freed) = waiting(p, t, since, e).unwrap();
            assert!(freed.stdout.contains(FOUND), "{}", freed.stdout);
        }),
        ("light", |p, t, _, e| stepped(p, t, e).unwrap()),
        ("light", |p, t, since, e| {
            let said = turned_back(p, t, since, &["half.rs".to_owned()], e).unwrap();
            assert!(said.stderr.contains(FOUND), "{}", said.stderr);
        }),
    ];
    for (n, (label, end)) in ends.into_iter().enumerate() {
        let (_dir, root, b1, e) = held(&format!("pool-finds-{n}"), FILING);
        put(&b1, FOUND, "a find\n");
        let since = git(&b1, &["rev-parse", "HEAD"]);
        let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
        end(&pool(&root).unwrap(), &t, &since, &e);
        assert_eq!(staged(&root, FOUND), FOUND, "{n}");
        let kept = format!("refs/karo/keep/9001-T01-{label}");
        let work = git(&root, &["ls-tree", "-r", "--name-only", &kept]);
        assert!(work.contains("half.rs"), "{n}: {work}");
        assert!(!work.contains(FOUND), "{n}: {work}");
    }
    let (_dir, root, b1, e) = held("pool-finds-alone", FILING);
    std::fs::remove_file(b1.join("half.rs")).unwrap();
    put(&b1, FOUND, "a find\n");
    let since = git(&b1, &["rev-parse", "HEAD"]);
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    let (kept, _) = waiting(&pool(&root).unwrap(), &t, &since, &e).unwrap();
    assert_eq!(kept, "");
    assert_eq!(staged(&root, FOUND), FOUND);
}

// Would catch: the task files that a stopped merge adds to a tree filed as its builder's finds.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn what_a_stopped_merge_adds_is_no_find() {
    let (_dir, root, b1, e) = held("pool-finds-merge", FILING);
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    put(&b1, FOUND, "of the other branch\n");
    git(&b1, &["add", FOUND]);
    let owed = Owed {
        repair: "r1".to_owned(),
        batch: "lane-1".to_owned(),
        commit: "abc123".to_owned(),
    };
    mark(&b1, &owed).unwrap();
    let (out, err) = finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
    assert!(b1.join(FOUND).exists());
}

// Would catch: a filed find leaving the tree read as holding work, git's cache of the untracked files still listing the folder that the
// find alone stood in, so that an empty commit was kept as work. The folders are dated back, so that the cache takes them at once.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_filed_find_leaves_no_folder_that_git_still_lists() {
    let (_dir, root, b1, e) = held("pool-finds-cached", FILING);
    std::fs::remove_file(b1.join("half.rs")).unwrap();
    git(&b1, &["config", "core.untrackedCache", "true"]);
    git(&b1, &["status", "--porcelain"]);
    put(&b1, FOUND, "a find\n");
    let then = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    for dir in Path::new(FOUND).ancestors().skip(1) {
        std::fs::File::open(b1.join(dir))
            .unwrap()
            .set_modified(then)
            .unwrap();
    }
    assert!(!git(&b1, &["status", "--porcelain"]).is_empty());
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!(staged(&root, FOUND), FOUND);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
}

// Would catch: a find taken for the held task's own file by its bare number, another feature's T01 left in the tree and never said.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn another_feature_s_task_of_the_held_number_is_a_find() {
    let (_dir, root, b1, e) = held("pool-finds-number", FILING);
    let other = "specs/open/features/600-y/tasks/F600.T01.md";
    put(&b1, other, "a find\n");
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert_eq!(staged(&root, other), other);
}

const NOTED: &str = "specs/open/standalone-tasks/S5.md";

fn task(notes: &[&str], body: &str) -> String {
    let notes: String = notes.iter().map(|n| format!("{FOLDED}{n}\n")).collect();
    let gap = if notes.is_empty() { "" } else { "\n" };
    format!("---\nid: S5\ntitle: a task\n---\n\n{notes}{gap}{body}")
}

// `path` committed with `text` on `staging`'s tip, the checkout left at it.
fn on_staging(root: &Path, path: &str, text: &str) {
    put(root, path, text);
    git(root, &["add", "--", path]);
    git(root, &["commit", "-qm", "on staging"]);
    git(root, &["update-ref", STAGING, "HEAD"]);
}

// A [`held`] clone whose tree has S5 as it was handed out, `staging` since given a note of another's.
fn noted(tag: &str) -> (Told, PathBuf, PathBuf, Env) {
    let (dir, root, b1, e) = held(tag, FILING);
    on_staging(&root, NOTED, &task(&["old"], "the text\n"));
    git(&b1, &["reset", "-q", "--hard", STAGING]);
    on_staging(&root, NOTED, &task(&["old", "landed since"], "the text\n"));
    (dir, root, b1, e)
}

// A note filed from a tree whose S5 has the text `body`: `staging`'s file gets the note alone, the tree's keeps the builder's other edit.
fn filed_note(tag: &str, body: &str) {
    let (_dir, root, b1, e) = noted(tag);
    put(&b1, NOTED, &task(&["old", "found here"], body));
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert!(freed.stdout.contains(NOTED), "{}", freed.stdout);
    let there = git(&root, &["show", &format!("{STAGING}:{NOTED}")]);
    let want = task(&["old", "landed since", "found here"], "the text\n");
    assert_eq!(there.trim_end(), want.trim_end());
    let left = std::fs::read_to_string(b1.join(NOTED)).unwrap();
    assert_eq!(left, task(&["old"], body));
}

// Would catch: a note written under an existing task with FOLD_INTO= left in the tree, or `staging`'s later note undone by the tree's
// whole file.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_note_folded_into_an_existing_task_is_filed_onto_staging_s_file() {
    filed_note("pool-finds-note", "the text\n");
}

// Would catch: the builder's other edit of a noted file filed with the note, or lost with it.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_noted_file_s_other_edit_stays_in_the_tree() {
    filed_note("pool-finds-note-edited", "the text, edited\n");
}

// Would catch: a run cut after its filing and run again adding the note twice, or leaving it in the tree.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_note_that_staging_already_has_is_filed_once() {
    let (_dir, root, b1, e) = noted("pool-finds-note-again");
    put(&b1, NOTED, &task(&["old", "landed since"], "the text\n"));
    let tip = git(&root, &["rev-parse", STAGING]);
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    let (_, err) = finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!(err, "");
    assert_eq!(git(&root, &["rev-parse", STAGING]), tip);
    let left = std::fs::read_to_string(b1.join(NOTED)).unwrap();
    assert_eq!(left, task(&["old"], "the text\n"));
}

// Would catch: a note under a task that `staging` has closed since dropped with no line said, or its file made open again.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_note_under_a_task_closed_since_stays_and_is_said() {
    let (_dir, root, b1, e) = noted("pool-finds-note-closed");
    git(&root, &["rm", "-q", "--", NOTED]);
    git(&root, &["commit", "-qm", "closed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let note = task(&["old", "found here"], "the text\n");
    put(&b1, NOTED, &note);
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    let (out, err) = finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!(out, "");
    assert!(err.contains("is NOT on staging"), "{err}");
    assert_eq!(staged(&root, NOTED), "");
    assert_eq!(std::fs::read_to_string(b1.join(NOTED)).unwrap(), note);
}

// Would catch: a note lost, or `staging`'s file overwritten, where that copy's header cannot be read.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_note_for_a_file_staging_cannot_read_stays_and_is_said() {
    let (_dir, root, b1, e) = noted("pool-finds-note-unread");
    on_staging(&root, NOTED, "no header\n");
    put(&b1, NOTED, &task(&["old", "found here"], "the text\n"));
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    let (out, err) = finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!(out, "");
    assert!(err.contains("is NOT on staging"), "{err}");
}

// Would catch: a late mark cut in the tree by a refused hand-in read as a new note, and `staging`'s marked one doubled.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_note_whose_late_mark_the_tree_cut_is_no_new_note() {
    let (_dir, root, b1, e) = held("pool-finds-note-late", FILING);
    on_staging(
        &root,
        NOTED,
        &task(&["old [late: b2 held S5]"], "the text\n"),
    );
    git(&b1, &["reset", "-q", "--hard", STAGING]);
    put(&b1, NOTED, &task(&["old"], "the text\n"));
    let tip = git(&root, &["rev-parse", STAGING]);
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    let (out, err) = finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
    assert_eq!(git(&root, &["rev-parse", STAGING]), tip);
}

// Would catch: a builder's note on a file that a stopped merge has staged too skipped, or the merge's own note filed with it.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
#[test]
fn a_note_on_a_file_a_stopped_merge_staged_is_filed() {
    let (_dir, root, b1, e) = noted("pool-finds-note-merge");
    let merged = task(&["old", "of the other branch"], "the text\n");
    put(&b1, NOTED, &merged);
    git(&b1, &["add", NOTED]);
    let owed = Owed {
        repair: "r1".to_owned(),
        batch: "lane-1".to_owned(),
        commit: "abc123".to_owned(),
    };
    mark(&b1, &owed).unwrap();
    put(
        &b1,
        NOTED,
        &task(&["old", "of the other branch", "found here"], "the text\n"),
    );
    let t = pool_of(&root).into_iter().find(|t| t.tree == b1).unwrap();
    let (_, err) = finds::of(&pool(&root).unwrap(), &t, &e);
    assert_eq!(err, "");
    let there = git(&root, &["show", &format!("{STAGING}:{NOTED}")]);
    assert!(
        there.contains("found here") && !there.contains("of the other branch"),
        "{there}"
    );
    assert_eq!(std::fs::read_to_string(b1.join(NOTED)).unwrap(), merged);
}

// Catches a filed task's note that could not be written out committed all the same, without the note's words.
// Asserts BUILDER_REPORT_FIXED_FORMAT.unbuilt_named.
// SLOW: a described world
#[test]
fn a_note_that_cannot_be_written_out_stops_the_commit_of_the_finds() {
    use crate::builder_tree::finds::{committed, Noted};
    let (_dir, root) = super::layout_world("finds-unwritten");
    let git_dir = crate::builder_tree::tree_git_dir(&root).unwrap();
    std::fs::create_dir_all(git_dir.join("karo-finds.note")).unwrap();
    let note = Noted {
        path: "specs/a.md".to_owned(),
        there: "specs/a.md".to_owned(),
        staged: Some("words".to_owned()),
        left: None,
        rev: "HEAD",
    };
    let why = committed(&root, "HEAD", (&[], &[note]), "9001 T01").unwrap_err();
    assert!(why.contains("directory"), "{why}");
}

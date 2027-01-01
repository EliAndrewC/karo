// A command's filing: what it wrote committed alone on the tree's HEAD, another writer's uncommitted edit of the same tasks.md left
// in the tree; and one that does not lay on HEAD said.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put, scratch};
use karo_gate_task_add::task_add::wrote::Moved;
use karo_gate_task_tree::told::{repo, Told};

const TASKS: &str = "- [ ] T01 a\n- [ ] T02 b\n- [ ] GM review\n";

// A tree holding feature 461's tasks.md and plan.md, committed.
fn tree(tag: &str) -> Told {
    let dir = repo(tag);
    featured(&dir);
    dir
}

// That feature committed in the repository `dir`.
fn featured(dir: &Path) {
    put(dir, "specs/open/features/461-x/tasks.md", TASKS);
    put(dir, "specs/open/features/461-x/plan.md", "## T01 a\n");
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "the feature"]);
}

// The file at `path` written as `after`, named as a filing names a change.
fn change(path: &Path, after: String) -> Moved {
    let before = std::fs::read_to_string(path).ok();
    std::fs::write(path, &after).unwrap();
    Moved {
        path: path.to_path_buf(),
        before,
        after: Some(after),
    }
}

// A stand-in for task-add that changes two files another writer may be editing: a box before the GM's, a section at the plan's end.
fn file_box(tree: &Path) -> Vec<Moved> {
    let tasks = tree.join("specs/open/features/461-x/tasks.md");
    let text = std::fs::read_to_string(&tasks).unwrap();
    let boxed = text.replace("- [ ] GM review", "- [ ] T09 filed here\n- [ ] GM review");
    let plan = tree.join("specs/open/features/461-x/plan.md");
    let text = std::fs::read_to_string(&plan).unwrap();
    let section = format!("{text}\n## T09 its section\n");
    vec![change(&tasks, boxed), change(&plan, section)]
}

// `moved`, what a filing wrote, committed in `dir`.
fn laid(dir: &Path, moved: Vec<Moved>) -> Result<Option<String>, String> {
    let mut wrote = super::Wrote::default();
    for m in moved {
        wrote.moved(dir, m);
    }
    super::commit(dir, &wrote, "T09 filed")
}

#[test]
fn a_command_s_filings_are_committed_alone_and_another_writer_s_edit_stays_in_the_tree() {
    committed_alone(&tree("carry-own"));
}

// That case, in the repository `dir` of [`tree`]'s feature.
fn committed_alone(dir: &Path) {
    // the session's own edit of the same tasks.md, uncommitted, two lines above the filing's box
    put(
        dir,
        "specs/open/features/461-x/tasks.md",
        &TASKS.replace("T01 a", "T01 a, edited"),
    );
    let made = laid(dir, file_box(dir)).unwrap().unwrap();
    assert_eq!(made, git(dir, &["rev-parse", "--short", "HEAD"]));
    let head = git(dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]);
    let ok = head.contains("- [ ] T09 filed here");
    assert!(ok, "{head}");
    assert!(head.contains("- [ ] T01 a\n"), "{head}");
    assert!(
        git(dir, &["show", "HEAD:specs/open/features/461-x/plan.md"])
            .contains("## T09 its section")
    );
    let subject = git(dir, &["log", "-1", "--format=%s"]);
    assert_eq!(subject, "T09 filed");
    // the edit stays the session's, uncommitted, and the index follows HEAD
    let left = git(dir, &["diff", "HEAD", "--", "specs"]);
    let ok = left.contains("+- [ ] T01 a, edited") && !left.contains("+- [ ] T09");
    assert!(ok, "{left}");
    assert_eq!(git(dir, &["diff", "--cached", "--name-only"]), "");
}

#[test]
fn a_filing_that_does_not_lay_on_head_is_left_written_and_said() {
    let dir = tree("carry-own-clash");
    let before = git(&dir, &["rev-parse", "HEAD"]);
    // the session rewrote the line the filing's box goes beside
    put(
        &dir,
        "specs/open/features/461-x/tasks.md",
        &TASKS.replace("GM review", "GM review, moved"),
    );
    let kept = TASKS.replace("- [ ] GM review", "- [ ] T09 x\n- [ ] GM review, kept");
    let wrote = vec![change(
        &dir.join("specs/open/features/461-x/tasks.md"),
        kept,
    )];
    let why = laid(&dir, wrote).unwrap_err();
    let held = why.starts_with(
        "specs/open/features/461-x/tasks.md: its lines do not lay cleanly onto HEAD's text",
    );
    assert!(held, "{why}");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), before);
    let common = scratch("carry-own-clash-common");
    assert!(super::top(&common.join("nowhere")).is_none());
    let mut wrote = super::Wrote::default();
    wrote
        .moves
        .push(("x".to_owned(), vec![(None, Some(String::new()))]));
    let none = super::commit(&common, &wrote, "m");
    assert!(none.unwrap_err().contains("is in no repository"));
}

#[test]
fn a_file_astray_commits_nothing_and_none_written_commits_nothing() {
    let dir = tree("carry-own-unchanged");
    let head = git(&dir, &["rev-parse", "HEAD"]);
    // nothing written: nothing to commit, HEAD where it stood
    assert_eq!(super::commit(&dir, &super::Wrote::default(), "m"), Ok(None));
    // a file outside the tree's top, and a tree in no repository: each said, nothing committed
    let elsewhere = scratch("carry-own-elsewhere");
    let mut wrote = super::Wrote::default();
    let new = |path| Moved {
        path,
        before: None,
        after: Some("x\n".to_owned()),
    };
    wrote.moved(&dir, new(elsewhere.join("tasks.md")));
    let tasks = dir.join("specs/open/features/461-x/tasks.md");
    wrote.moved(&elsewhere.join("nowhere"), new(tasks));
    let why = super::commit(&dir, &wrote, "m").unwrap_err();
    let ok = why.contains("tasks.md is not under the top of ") && why.contains("; ");
    assert!(ok, "{why}");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
}

#[test]
fn each_git_step_that_fails_is_said_never_committed() {
    let dir = tree("carry-own-fails");
    // git's own words are said where it fails
    let none = super::git(&dir, &["rev-parse", "--verify", "none"], "", None);
    assert!(none
        .unwrap_err()
        .starts_with("git rev-parse --verify none: fatal: "));
    // three sides with nowhere to be written
    let nowhere = dir.join("no/such/dir");
    let why = super::merged(&nowhere, "a", "b", "c").unwrap_err();
    assert!(why.contains("no/such/dir"), "{why}");
    let gitdir = dir.join(".git");
    let blob = git(
        &dir,
        &["rev-parse", "HEAD:specs/open/features/461-x/tasks.md"],
    );
    let blobs = [("specs/open/features/461-x/tasks.md", Some(blob))];
    // a parent that is no commit (HEAD's tree): commit-tree refuses it
    let tree = git(&dir, &["rev-parse", "HEAD^{tree}"]);
    let why = super::on_head(&dir, &gitdir, &tree, &blobs, "m").unwrap_err();
    assert!(why.starts_with("git commit-tree"), "{why}");
    // HEAD moved past the commit's parent meanwhile: the swap refused, HEAD left where it stands
    let old = git(&dir, &["rev-parse", "HEAD"]);
    put(&dir, "moved.txt", "m\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "another writer"]);
    let now = git(&dir, &["rev-parse", "HEAD"]);
    let swapped = super::on_head(&dir, &gitdir, &old, &blobs, "m");
    assert_eq!(swapped, Ok(None));
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), now);
}

// On 2026-12-28 another writer moved HEAD between the read and the swap, and S2469 was left written and uncommitted. Would catch a
// commit given up at the first such move, one that loses the other writer's commit, and one tried without end or over a line that
// writer changed.
#[test]
fn a_head_moved_under_the_commit_is_read_again_and_the_filing_laid_on_it() {
    let dir = tree("carry-own-raced");
    let gitdir = dir.join(".git");
    let tasks = "specs/open/features/461-x/tasks.md";
    let old = git(&dir, &["rev-parse", "HEAD"]);
    let moved = |text: &str| {
        put(&dir, tasks, text);
        git(&dir, &["commit", "-qam", "another writer"]);
    };
    moved(&TASKS.replace("T01 a", "T01 a, edited"));
    let mut wrote = super::Wrote::default();
    wrote.moved(
        &dir,
        Moved {
            path: dir.join(tasks),
            before: Some(TASKS.to_owned()),
            after: Some(TASKS.replace("- [ ] GM", "- [ ] T09 filed\n- [ ] GM")),
        },
    );
    // the first read is from before that commit, each later one true
    let mut reads = 0;
    let raced = || {
        reads += 1;
        Ok(if reads == 1 {
            old.clone()
        } else {
            git(&dir, &["rev-parse", "HEAD"])
        })
    };
    let (on, _, made) = super::tried(&dir, &gitdir, &wrote, "m", raced).unwrap();
    assert_eq!(reads, 2);
    assert_eq!(
        git(&dir, &["rev-parse", "HEAD", "HEAD^"]),
        format!("{}\n{on}", made.trim())
    );
    let head = git(&dir, &["show", &format!("HEAD:{tasks}")]);
    let held = head.contains("T01 a, edited") && head.contains("T09 filed");
    assert!(held, "{head}");
    // one that moves under every try is given up, HEAD left where it stands
    let mut reads = 0;
    let always = || {
        reads += 1;
        Ok(old.clone())
    };
    let why = super::tried(&dir, &gitdir, &wrote, "m", always).unwrap_err();
    assert_eq!(
        (reads, &*why),
        (super::TRIES, "HEAD moved under each of 5 tries")
    );
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), made.trim());
    // the new HEAD rewrote the line the box goes beside: the change does not lay there, and is not tried on
    moved(&TASKS.replace("GM review", "GM look"));
    let mut reads = vec![git(&dir, &["rev-parse", "HEAD"]), old];
    let clash = || Ok(reads.pop().unwrap());
    let why = super::tried(&dir, &gitdir, &wrote, "m", clash).unwrap_err();
    assert!(why.contains("do not lay cleanly"), "{why}");
}

// The session's own uncommitted task box sits just before where the filing puts its own in tasks.md, and its own section ends the plan
// the filing appends to. `git merge-file` alone calls the filing's insertion a conflict with the session's there. An insertion is laid
// onto HEAD beside the line it was inserted before (or at HEAD's end), the session's lines staying in the tree, uncommitted.
#[test]
fn a_filing_inserted_beside_the_session_s_own_uncommitted_lines_is_committed_alone() {
    let dir = tree("carry-own-beside");
    let own_box = "- [ ] T08 the session's own\n";
    put(
        &dir,
        "specs/open/features/461-x/tasks.md",
        &TASKS.replace("- [ ] GM review", &format!("{own_box}- [ ] GM review")),
    );
    put(
        &dir,
        "specs/open/features/461-x/plan.md",
        "## T01 a\n\n## T08 the session's\n",
    );
    assert!(laid(&dir, file_box(&dir)).unwrap().is_some());
    let head = git(&dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 filed here";
    let ok = head.starts_with(want) && head.ends_with("\n- [ ] GM review");
    assert!(ok, "{head}");
    assert!(!head.contains("T08"), "{head}");
    let plan = git(&dir, &["show", "HEAD:specs/open/features/461-x/plan.md"]);
    assert_eq!(plan, "## T01 a\n\n## T09 its section");
    // the session's lines stay in the tree, uncommitted, beside the filing's
    let left = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let own = left.contains("+- [ ] T08 the session's own");
    let ok = own && left.contains("+## T08 the session's") && !left.contains("+- [ ] T09");
    assert!(ok && !left.contains("+## T09"), "{left}");
}

// Only the filing's own lines are committed. Another writer's edits made while it files, after it read the files (here inside the filing,
// beside the filing's box: a line rewritten, one added, a box taken out), stay in the tree, uncommitted.
#[test]
fn another_writer_s_edits_made_while_a_command_files_stay_out_of_its_commit() {
    let dir = tree("carry-own-midway");
    let file = |t: &Path| {
        // the other writer, between the filing's read and its commit: a line rewritten, the box beside the filing's taken out, a line added
        let tasks = TASKS
            .replace("T01 a", "T01 a, edited")
            .replace("- [ ] T02 b\n", "");
        put(t, "specs/open/features/461-x/tasks.md", &tasks);
        put(
            t,
            "specs/open/features/461-x/plan.md",
            "## T01 a\n\n- a history line\n",
        );
        file_box(t)
    };
    assert!(laid(&dir, file(&dir)).unwrap().is_some());
    let head = git(&dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 filed here";
    let ok = head.starts_with(want) && head.ends_with("\n- [ ] GM review");
    assert!(ok, "{head}");
    let plan = git(&dir, &["show", "HEAD:specs/open/features/461-x/plan.md"]);
    assert_eq!(plan, "## T01 a\n\n## T09 its section");
    // the other writer's edits stay in the tree, uncommitted
    let left = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let ok = left.contains("+- [ ] T01 a, edited") && left.contains("-- [ ] T02 b");
    let ours = left.contains("+- [ ] T09") || left.contains("+## T09");
    assert!(ok && left.contains("+- a history line") && !ours, "{left}");
}

// The filing's commit waits on the tree's commit lock, which a filing holds: made on the clone's HEAD while a `make file-staged` ran
// there, it would be left on no ref by the next filing.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time.
#[test]
fn a_filing_s_commit_waits_on_the_tree_s_commit_lock() {
    let dir = tree("carry-own-locked");
    // the lock held for two asks; as it is let go, the filing has committed nothing
    let (root, before) = (dir.path().to_path_buf(), git(&dir, &["rev-parse", "HEAD"]));
    let (free, freed) = std::sync::mpsc::channel();
    dir.held_lock(0, 2, move || {
        free.send(git(&root, &["rev-parse", "HEAD"])).unwrap();
    });
    assert!(laid(&dir, file_box(&dir)).unwrap().is_some());
    assert_eq!(freed.try_recv().unwrap(), before);
    assert_ne!(git(&dir, &["rev-parse", "HEAD"]), before);
}

// Records a filing changed whole (here as an archive step would: a ticked box out of tasks.md into tasks-done.md, a flat record folded
// away) are committed with it, or they would stay uncommitted in the coordinator's tree; another writer's edit of the same tasks.md
// stays in the tree, uncommitted.
#[test]
fn what_the_filing_s_archive_step_moved_is_committed_with_it() {
    let dir = tree("carry-own-archived");
    put(
        &dir,
        "specs/open/features/461-x/tasks.md",
        &format!("{TASKS}- [x] T03 done\n"),
    );
    put(
        &dir,
        "specs/open/features/461-x/archive/flat.md",
        "folded\n",
    );
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "a ticked box, a flat record"]);
    // the session's own edit of the same tasks.md, uncommitted
    let edited = format!(
        "{}- [x] T03 done\n",
        TASKS.replace("T01 a", "T01 a, edited")
    );
    put(&dir, "specs/open/features/461-x/tasks.md", &edited);
    let file = |t: &Path| {
        let d = t.join("specs/open/features/461-x");
        let (tasks, done, flat) = (
            d.join("tasks.md"),
            d.join("tasks-done.md"),
            d.join("archive/flat.md"),
        );
        let before = std::fs::read_to_string(&tasks).unwrap();
        let after = before.replace("- [x] T03 done\n", "");
        std::fs::write(&tasks, &after).unwrap();
        std::fs::write(&done, "- [x] T03 done\n").unwrap();
        std::fs::remove_file(&flat).unwrap();
        let mut filed = file_box(t);
        let archived = [
            Moved {
                path: tasks,
                before: Some(before),
                after: Some(after),
            },
            Moved {
                path: done,
                before: None,
                after: Some("- [x] T03 done\n".to_owned()),
            },
            Moved {
                path: flat,
                before: Some("folded\n".to_owned()),
                after: None,
            },
        ];
        filed.splice(0..0, archived);
        filed
    };
    assert!(laid(&dir, file(&dir)).unwrap().is_some());
    let head = git(&dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 filed here";
    assert!(head.starts_with(want) && !head.contains("T03"), "{head}");
    assert_eq!(
        git(
            &dir,
            &["show", "HEAD:specs/open/features/461-x/tasks-done.md"]
        ),
        "- [x] T03 done"
    );
    let tracked = git(
        &dir,
        &["ls-tree", "-r", "--name-only", "HEAD", "--", "specs"],
    );
    assert!(!tracked.contains("flat.md"), "{tracked}");
    // the session's edit alone stays in the tree, uncommitted, and the index follows HEAD
    let left = git(&dir, &["status", "--porcelain", "--", "specs"]);
    assert_eq!(left, "M specs/open/features/461-x/tasks.md");
    let diff = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let ok = diff.contains("+- [ ] T01 a, edited") && !diff.contains("T03");
    assert!(ok, "{diff}");
    assert_eq!(git(&dir, &["diff", "--cached", "--name-only"]), "");
}

// A move that does not lay on HEAD's text, or one outside the tree's top, commits nothing and says so.
#[test]
fn a_move_that_does_not_lay_or_lies_astray_commits_nothing() {
    let dir = tree("carry-own-move-clash");
    let head = git(&dir, &["rev-parse", "HEAD"]);
    let tasks = dir.join("specs/open/features/461-x/tasks.md");
    let mut wrote = super::Wrote::default();
    let rewrite = |path| Moved {
        path,
        before: Some("x\n".to_owned()),
        after: Some("y\n".to_owned()),
    };
    // a second change of the same record joins the first's entry
    wrote.moved(&dir, rewrite(tasks.clone()));
    wrote.moved(&dir, rewrite(tasks));
    let why = super::commit(&dir, &wrote, "m").unwrap_err();
    let ok = why.starts_with("specs/open/features/461-x/tasks.md: its lines do not lay cleanly");
    assert!(ok, "{why}");
    let mut wrote = super::Wrote::default();
    wrote.moved(
        &dir,
        rewrite(scratch("carry-own-move-elsewhere").join("tasks.md")),
    );
    wrote.moved(&dir, rewrite(std::path::PathBuf::new()));
    let why = super::commit(&dir, &wrote, "m").unwrap_err();
    assert_eq!(why.matches("is not under the top of ").count(), 2, "{why}");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
}

mod e2e;

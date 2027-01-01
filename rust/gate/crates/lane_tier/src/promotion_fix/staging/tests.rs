// `develop` taken into `staging` at the end of `make promotion-fix`, on a repository in memory: the fix stands on `develop`, its builder's
// tree at it, the repair r1 open. `staging` stands where the fix began, or has a hand-in made meanwhile, which conflicts or does not.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use karo_gate_land_base::branches::{DEVELOP, STAGING};
use karo_gate_land_base::testkit::{coordinator, has, held};
use karo_gate_land_carry::take_main::TAKE_TRIES;
use karo_gate_task_brief::builder_done::{self, Found, Words};
use karo_gate_task_tree::builder_tree::stopped_merge::OWED;
use karo_lane::lane_log::write;
use karo_lane::repair_type::{INTEGRATE, WHY_PROMOTION};
use karo_os::tempdir::TempDir;
use karo_queue::builder_queue::repairs;
use karo_text::builder_pool;
use serde_json::Value;

use super::{merged, MARK};

const LIB: &str = "rust/lib.rs";
const FIXED: &str = "fn fixed() {}\n";

struct World {
    _dir: TempDir,
    root: PathBuf,
    tree: PathBuf,
    // Where `staging` stood as the fix began.
    base: String,
    // The fix, `develop`'s tip.
    fix: String,
}

// `files` committed in `tree`, its subject their words: two commits of one subject and second are read as copies of each other.
fn commit(tree: &Path, files: &[(&str, &str)]) -> String {
    for (rel, text) in files {
        put(tree, rel, text);
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", &format!("{files:?}")]);
    git(tree, &["rev-parse", "HEAD"])
}

impl World {
    fn new(tag: &str) -> Self {
        let (dir, root) = held::repo(tag);
        let base = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["update-ref", *STAGING, &base]);
        let tree = dir.join("r1");
        let at = tree.to_string_lossy();
        git(&root, &["worktree", "add", "-q", "--detach", &at]);
        let fix = commit(&tree, &[(LIB, FIXED)]);
        git(&root, &["update-ref", *DEVELOP, &fix]);
        let common = root.join(".git");
        let holder = builder_pool::Tree {
            tree: tree.clone(),
            feature: "main".to_owned(),
            tasks: vec!["r1".to_owned()],
            since: String::new(),
        };
        builder_pool::write(&common, &[holder]).unwrap();
        coordinator(&root);
        let entry = write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch: "check-7".to_owned(),
            why: WHY_PROMOTION.to_owned(),
            units: vec!["rust-changed".to_owned()],
            attempt: "a log".to_owned(),
        };
        let now = "2026-12-30T20:00:00Z";
        assert_eq!(write::file(&common, now, &entry).unwrap(), "r1");
        let brief = format!("{{\"event\": \"brief\", \"tree\": \"{at}\", \"detail\": \"main r1\", \"kind\": \"fix\", \"repair\": \"r1\"}}\n");
        std::fs::write(common.join("builder-pool.log"), brief).unwrap();
        Self {
            _dir: dir,
            root,
            tree,
            base,
            fix,
        }
    }

    // `files` handed in on `staging` meanwhile: its tip.
    fn hand_in(&self, files: &[(&str, &str)]) -> String {
        git(&self.root, &["checkout", "-q", "--detach", *STAGING]);
        let to = commit(&self.root, files);
        git(&self.root, &["update-ref", *STAGING, &to]);
        to
    }

    fn found(&self, guard: &str) -> Found {
        let args = ["r1".to_owned(), "main".to_owned()];
        let words = Words::plain("the red mended", guard);
        builder_done::found(&args, &self.tree, words).unwrap()
    }

    fn run(&self) -> Reply {
        merged(&self.found(""), &self.tree, &self.fix).unwrap()
    }

    fn tip(&self, r: &str) -> String {
        git(&self.root, &["rev-parse", r])
    }

    fn parents(&self) -> String {
        git(&self.root, &["log", "-1", "--format=%P", *STAGING])
    }

    fn staged(&self, file: &str) -> String {
        git(
            &self.root,
            &["show", &format!("{STAGING}:{file}", STAGING = *STAGING)],
        )
    }

    // The commits of the log's `done` lines, each of which answers r1.
    fn done(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.root.join(".git/builder-pool.log")).unwrap();
        let lines = log
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap());
        let done = lines.filter(|l| l["event"] == "done");
        done.map(|l| {
            assert_eq!(
                (&l["repair_of"], &l["base"]),
                (&"r1".into(), &"staged".into())
            );
            assert!(l.get("handed_in").is_none());
            l["commit"].as_str().unwrap().to_owned()
        })
        .collect()
    }

    // Whether the repair is open, its tree held by its builder and the merge marked as owed there: all of it, or none.
    fn open(&self) -> bool {
        let common = self.root.join(".git");
        let open = !repairs::open(&common).is_empty();
        let trees = builder_pool::read(&common);
        let held = trees.iter().any(|t| t.tree == self.tree && !t.free());
        assert_eq!((held, self.mark().exists()), (open, open));
        assert_eq!(self.done().is_empty(), open);
        open
    }

    fn mark(&self) -> PathBuf {
        PathBuf::from(git(&self.tree, &["rev-parse", "--absolute-git-dir"])).join(MARK)
    }

    // The answered end: `staging` holds `develop`, which stands where the fix put it.
    fn answered(&self, said: &Reply) {
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        assert!(!self.open());
        assert_eq!(self.tip(*DEVELOP), self.fix);
        git(
            &self.root,
            &["merge-base", "--is-ancestor", *DEVELOP, *STAGING],
        );
    }

    // The merge stopped in conflict on [`LIB`] with a hand-in made meanwhile: `staging`'s tip.
    fn stopped(tag: &str) -> (Self, String) {
        let w = Self::new(tag);
        let tip = w.hand_in(&[(LIB, "fn meanwhile() {}\n")]);
        let said = w.run();
        assert_eq!((said.code, said.stdout.as_str()), (OWED, ""));
        has(&said.stderr, "its merge into staging stops in conflict");
        has(&said.stderr, LIB);
        has(&said.stderr, "make promotion-fix MSG='the red mended'");
        assert!(w.open());
        assert_eq!(w.tip(*STAGING), tip);
        (w, tip)
    }

    // [`LIB`] resolved to `text`.
    fn resolve(&self, text: &str) {
        put(&self.tree, LIB, text);
        git(&self.tree, &["add", "--", LIB]);
    }
}

// Catches a merge commit made for nothing, which the next promotion would take for new work.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn where_nothing_landed_meanwhile_staging_is_moved_to_develop_itself() {
    let w = World::new("promotion-fix-even");
    let said = w.run();
    w.answered(&said);
    assert_eq!(w.tip(*STAGING), w.fix);
    assert_eq!(w.done(), [w.fix.as_str()]);
    has(&said.stdout, "promotion-fix: staging holds develop's ");
    has(&said.stdout, "develop stands there and staging holds it");
}

// Catches a hand-in made during the fix-up lost from `staging`, or taken onto `develop` untested.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn a_hand_in_made_during_the_fix_up_is_left_on_staging_for_the_next_promotion() {
    let w = World::new("promotion-fix-clean");
    let tip = w.hand_in(&[("docs/b.md", "meanwhile\n")]);
    w.answered(&w.run());
    assert_eq!(w.parents(), format!("{tip} {}", w.fix));
    assert_eq!(w.staged("docs/b.md"), "meanwhile");
    assert_eq!(w.staged(LIB), FIXED.trim());
    assert_eq!(w.done(), [w.fix.as_str()]);
}

// Catches a repair answered while `staging` lacks `develop`, and a resolution committed with its markers or as no merge.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn a_conflict_is_the_builder_s_and_the_same_command_ends_it() {
    let (w, tip) = World::stopped("promotion-fix-conflict");
    let early = w.run();
    assert_eq!(early.code, 2);
    has(&early.stderr, "promotion-fix: refused - nothing done: in ");
    has(&early.stderr, "an unmerged path stands: rust/lib.rs");
    assert!(w.open());
    w.resolve("fn meanwhile() {}\nfn fixed() {}\n");
    w.answered(&w.run());
    assert_eq!(w.parents(), format!("{tip} {}", w.fix));
    assert_eq!(w.staged(LIB), "fn meanwhile() {}\nfn fixed() {}");
    assert_eq!(w.done(), [w.tip(*STAGING), w.fix.clone()]);
    let subject = git(&w.root, &["log", "-1", "--format=%s", *STAGING]);
    has(&subject, "take develop: the fixed promotion ");
    has(&subject, ", its conflict resolved");
}

// Catches a resolution to `staging`'s side, which changes no file, read as a merge not made; and one committed by hand refused.
#[test]
fn a_resolution_to_staging_s_side_and_one_committed_by_hand_are_each_the_merge() {
    let (w, tip) = World::stopped("promotion-fix-ours");
    w.resolve("fn meanwhile() {}\n");
    w.answered(&w.run());
    assert_eq!(w.parents(), format!("{tip} {}", w.fix));
    let (w, tip) = World::stopped("promotion-fix-by-hand");
    w.resolve("fn both() {}\n");
    git(&w.tree, &["commit", "-qm", "resolved"]);
    w.answered(&w.run());
    assert_eq!(w.parents(), format!("{tip} {}", w.fix));
}

// Catches a hand-in made while the builder resolves: the resolution then goes in over it, and where that conflicts too it is not lost.
#[test]
fn a_resolution_is_merged_onto_what_landed_while_it_was_made() {
    let (w, _) = World::stopped("promotion-fix-moved");
    w.resolve("fn both() {}\n");
    let tip = w.hand_in(&[("docs/b.md", "later\n")]);
    w.answered(&w.run());
    has(&w.parents(), &format!("{tip} "));
    assert_eq!(w.staged(LIB), "fn both() {}");
    assert_eq!(w.staged("docs/b.md"), "later");
    let (w, _) = World::stopped("promotion-fix-moved-conflict");
    w.resolve("fn both() {}\n");
    let tip = w.hand_in(&[(LIB, "fn later() {}\n")]);
    let again = w.run();
    assert_eq!(again.code, OWED);
    assert!(w.open());
    has(
        &std::fs::read_to_string(w.tree.join(LIB)).unwrap(),
        "fn both() {}",
    );
    w.resolve("fn all() {}\n");
    w.answered(&w.run());
    has(&w.parents(), &format!("{tip} "));
    assert_eq!(w.staged(LIB), "fn all() {}");
}

// Catches an aborted merge read as resolved with the fix left out, and a commit made by hand dropped by the merge made again.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn a_merge_undone_by_hand_is_made_again_and_a_commit_without_the_fix_is_refused() {
    let (w, tip) = World::stopped("promotion-fix-undone");
    git(&w.tree, &["merge", "--abort"]);
    assert_eq!(w.run().code, OWED);
    git(&w.tree, &["merge", "--abort"]);
    let own = commit(&w.tree, &[(LIB, "fn own() {}\n")]);
    let said = w.run();
    assert_eq!(said.code, 2);
    has(&said.stderr, "is a commit made by hand that lacks ");
    has(&said.stderr, "then run it again: make promotion-fix MSG=");
    assert!(w.open());
    assert_eq!(
        [w.tip(*STAGING), git(&w.tree, &["rev-parse", "HEAD"])],
        [tip, own]
    );
}

// Catches edits made after an aborted merge committed as that merge, the fix's files dropped unseen; each way on that is said ends it.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn edits_with_no_merge_in_progress_are_refused_and_never_committed_as_the_merge() {
    let (w, tip) = World::stopped("promotion-fix-edits");
    git(&w.tree, &["merge", "--abort"]);
    put(&w.tree, LIB, "fn own() {}\n");
    let said = w.run();
    assert_eq!(said.code, 2);
    has(&said.stderr, "git has no merge of ");
    let git_dir = PathBuf::from(git(&w.tree, &["rev-parse", "--absolute-git-dir"]));
    let merging = git_dir.join("MERGE_HEAD");
    has(
        &said.stderr,
        &format!("echo {} > {}", w.fix, merging.display()),
    );
    has(&said.stderr, "Then run it again: make promotion-fix MSG=");
    assert!(w.open());
    assert_eq!(w.tip(*STAGING), tip);
    git(&w.tree, &["reset", "-q", "--hard"]);
    assert_eq!(w.run().code, OWED);
    w.resolve("fn both() {}\n");
    std::fs::remove_file(&merging).unwrap();
    assert_eq!(w.run().code, 2);
    std::fs::write(&merging, format!("{}\n", w.fix)).unwrap();
    w.answered(&w.run());
    assert_eq!(w.parents(), format!("{tip} {}", w.fix));
    assert_eq!(w.staged(LIB), "fn both() {}");
}

// Catches a resolution whose own `done` line is lost where a run ends after `staging` took it and before the repair is answered.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn a_run_cut_once_staging_holds_the_resolution_still_says_it() {
    let (w, _) = World::stopped("promotion-fix-cut");
    w.resolve("fn both() {}\n");
    git(&w.tree, &["commit", "-qm", "resolved"]);
    let made = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", *STAGING, &made]);
    std::fs::write(w.mark(), format!("r1 {} {made}\n", w.fix)).unwrap();
    w.answered(&w.run());
    assert_eq!(w.done(), [made, w.fix.clone()]);
}

// Catches a resolution of a guard's file taken with no reason, and one refused with a command that is not this one's.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn a_resolution_that_changes_a_guard_file_owes_its_reason_to_this_command() {
    let (w, _) = World::stopped("promotion-fix-guard");
    w.resolve("fn both() {}\n");
    put(&w.tree, "scripts/hooks/x-hooks.sh", "#!/bin/sh\n");
    let said = w.run();
    assert_eq!(said.code, 2);
    has(
        &said.stderr,
        "make promotion-fix MSG='the red mended' GUARD=",
    );
    assert!(w.open());
    let fix = w.found("the guard's merge resolved");
    w.answered(&merged(&fix, &w.tree, &w.fix).unwrap());
    let body = git(&w.root, &["log", "-1", "--format=%B", *STAGING]);
    has(&body, "GUARD_EDIT_OK: the guard's merge resolved");
}

// Catches a lost swap taken for the end, and a repair closed where `staging` could not be moved.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn a_lost_swap_is_made_again_and_one_lost_each_time_leaves_the_step_to_the_same_command() {
    let w = World::new("promotion-fix-swap");
    let one = w.hand_in(&[("docs/b.md", "one\n")]);
    let two = w.hand_in(&[("docs/c.md", "two\n")]);
    git(&w.root, &["update-ref", *STAGING, &one]);
    held::rival(*STAGING, [&one, &two], TAKE_TRIES);
    let said = w.run();
    held::answered();
    assert_eq!(said.code, 1);
    has(&said.stderr, "staging moved under each of ");
    has(&said.stderr, "run the same command again");
    assert!(w.open());
    held::rival(*STAGING, [&one, &two], 1);
    let said = w.run();
    held::answered();
    w.answered(&said);
}

// Catches a failed step told as done, or as nothing done where `develop` has moved.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn a_staging_that_cannot_be_taken_into_leaves_the_repair_open() {
    let w = World::new("promotion-fix-none");
    git(&w.root, &["update-ref", "-d", *STAGING]);
    let said = w.run();
    assert_eq!(said.code, 1);
    has(&said.stderr, "refs/heads/staging does not exist");
    has(&said.stderr, "develop holds the fixed promotion");
    assert!(w.open());
    git(&w.root, &["update-ref", *STAGING, &w.base]);
    w.answered(&w.run());
}

// Catches an earlier holder's mark having another repair's commit taken in place of this one's.
#[test]
fn another_repair_s_mark_is_no_merge_of_this_one() {
    let w = World::new("promotion-fix-stale");
    w.hand_in(&[("docs/b.md", "meanwhile\n")]);
    std::fs::write(w.mark(), format!("r9 {} {}\n", w.fix, w.base)).unwrap();
    w.answered(&w.run());
}

// Would catch an error of the disk passed over as the mark is written.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back.
#[test]
fn an_error_of_the_disk_is_told_in_its_own_words() {
    let full = Err(std::io::Error::other("full"));
    assert_eq!(super::io::<()>(full), Err("full".to_owned()));
}

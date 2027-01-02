// PROCESS: `POOL_TREES_KEPT_BUSY.overlap_by_change`
// WHAT A HELD TREE HAS CHANGED SO FAR, asked of the files alone that a waiting task may write: each its line names by a whole path, and the
// pages of each decision its `rule` names ([`files`]). A builder's work stands uncommitted till its hand-in, so a file is changed where it
// reads otherwise than the tree's `HEAD`. In the moments between its one commit and its hand-in nothing reads as changed.
//
// BY THE FILE, NOT ITS PACKAGE, as what a task says is: by the package, 241 pairs of tasks would have been held apart and 25 of them
// stopped a hand-in; by the file or the decision's pages, 32 and 15 (S3413, 2027-01-01).
//
// ONLY A FILE WRITTEN SINCE THE HANDOUT IS READ: of 605 files that the open tasks name, in 8 trees, reading all took 5 s a ranking, and every
// changed file of six held trees was newer than its tree's handout. A tree freed by hand and held again counts from the second time.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::super::unpromoted::file_at;
use super::lasting::{self, Lasting};
use super::{Tree, HEAD};

// The pages of a decision that a task of its rules writes; its `refs.json` is written by tools, for work on any decision.
const PAGES: [&str; 3] = ["CLAUDE.md", "history.md", "ident.json"];

// The files asked of for a task: of `words`, those its line names, and the pages of `rules`, its decisions' folders.
pub(super) fn files(words: &[String], rules: &[String]) -> Vec<String> {
    let pages = |rule: &String| PAGES.map(|page| format!("{rule}/{page}"));
    let named = words.iter().filter(|w| w.contains('/')).cloned();
    named.chain(rules.iter().flat_map(pages)).collect()
}

// What is known of the held trees' files, each asked once a ranking.
pub(super) struct Edits<'a> {
    clone: &'a Path,
    // Each tree's `HEAD`.
    heads: HashMap<PathBuf, Option<String>>,
    known: HashMap<PathBuf, bool>,
    _one_git: Option<karo_os::ref_tips::Reading>,
}

impl<'a> Edits<'a> {
    // Nothing asked yet, the trees being those of `clone`, which holds their commits.
    pub(super) fn of(clone: &'a Path) -> Self {
        Self {
            clone,
            heads: HashMap::new(),
            known: HashMap::new(),
            _one_git: karo_os::ref_tips::Reading::joined(),
        }
    }

    // Whether the file `rel` of the tree `held` is changed there. One that stands neither there nor in the clone is no file.
    pub(super) fn holds(&mut self, held: &Tree, rel: &str) -> bool {
        let (tree, at) = (&held.tree, held.tree.join(rel));
        if let Some(known) = self.known.get(&at) {
            return *known;
        }
        let asked = match std::fs::metadata(&at).map(|m| (m.is_file(), m.modified())) {
            Ok((file, Ok(written))) => {
                let written = written.duration_since(UNIX_EPOCH).unwrap_or_default();
                file && written.as_secs_f64() >= karo_os::iso::epoch(&held.since)
            }
            _ => self.clone.join(rel).is_file(),
        };
        let changed = asked && self.compared(tree, rel, &at);
        self.known.insert(at, changed);
        changed
    }

    // Whether `at`, the file `rel` of `tree`, reads otherwise than in the tree's `HEAD`: kept in the lane's runner while both stand.
    fn compared(&mut self, tree: &Path, rel: &str, at: &Path) -> bool {
        static SAME: Lasting<bool> = Lasting::new();
        let read = || karo_os::ref_tips::id(tree, HEAD);
        let Some(head) = self.heads.entry(tree.to_owned()).or_insert_with(read) else {
            return false;
        };
        let (clone, head) = (self.clone, &*head);
        let print = || Some(format!("{head} {}", lasting::stats(&[at])));
        SAME.get((at, lasting::held()), print, || {
            let now = std::fs::read(at).ok();
            let now = now.map(|b| String::from_utf8_lossy(&b).into_owned());
            now != file_at(clone, head, rel)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder_queue::policy::tests::tree;

    // Catches a file of a tree whose commit git cannot tell read as a change the tree holds.
    // Asserts POOL_TREES_KEPT_BUSY.overlap_by_decision.
    #[test]
    fn a_tree_with_no_commit_holds_no_change() {
        let dir = karo_os::tempdir::TempDir::new("changed-no-head");
        std::fs::write(dir.join("a.md"), "a").unwrap();
        let held = tree(&dir.join("gone").to_string_lossy(), "462", &["T1"]);
        assert!(!Edits::of(&dir).holds(&held, "a.md"));
    }

    // Catches the lane's runner giving the answer it kept once the file it was read from has moved.
    // Asserts POOL_TREES_KEPT_BUSY.overlap_by_change.
    #[test]
    fn the_runner_s_kept_answer_is_made_anew_as_the_file_moves() {
        crate::builder_queue::lasting::RUNNER.set(true);
        let dir = karo_os::tempdir::TempDir::new("changed-kept");
        std::fs::write(dir.join("a.md"), "a").unwrap();
        let git = |words: &[&str]| {
            let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
            let all = [&who[..], words].concat();
            assert!(karo_os::testkit::git::run(&dir.to_string_lossy(), &all).ok());
        };
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        git(&["commit", "-qm", "x"]);
        let held = tree(&dir.to_string_lossy(), "462", &["T1"]);
        assert!(!Edits::of(&dir).holds(&held, "a.md"));
        std::fs::write(dir.join("a.md"), "moved").unwrap();
        assert!(Edits::of(&dir).holds(&held, "a.md"));
    }
}

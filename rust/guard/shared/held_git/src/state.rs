// What a repository in memory holds, and the readings its commands share: its files on disk, a revision, a path's place and the
// changes between two trees.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::filing::below;
use super::list::matched;
use super::read::tree_id;
use super::write::valued;
use super::{fails, refused, said};
use crate::Said;

// PROCESS: FILE_LINE_CAP.over_bar_refused
mod commands;
mod diff;

use commands::past_index;
pub(super) use commands::{known, READS};
pub(super) use diff::{bytes, changes, indexed, limited, under, Change};

// The refs each linked tree has of its own.
pub(super) const OF_ONE_TREE: &str = "refs/worktree/";

// The id git gives the tree that holds nothing, which every repository can compare with.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

// Files by their path from the top, each with its text.
pub(super) type Tree = BTreeMap<String, String>;

// What opens a path that is a pattern, each `*` in it within one name.
const GLOB: &str = ":(glob)";

// What opens a path, or a pattern after its own opening, that is left out.
pub(super) const LEFT_OUT: &str = ":(exclude)";

// A path's text at the merge base, on the stopped side and on the incoming one, none where that side holds no such file.
pub(super) type Stages = [Option<String>; 3];

#[derive(Clone)]
pub(super) struct Commit {
    pub id: String,
    pub parents: Vec<String>,
    // its commit time and its author's, in seconds: a pick keeps the second
    pub when: u64,
    pub authored: u64,
    pub message: String,
    pub tree: Tree,
}

// An index: its files, and the stages of those left unmerged.
pub(super) type Aside = (Tree, BTreeMap<String, Stages>);

#[derive(Clone)]
pub(super) struct Repo {
    pub top: PathBuf,
    // the tree's own git directory, and the one every tree of the repository shares
    pub own: PathBuf,
    pub common: PathBuf,
    pub commits: Vec<Arc<Commit>>,
    pub refs: BTreeMap<String, String>,
    // each branch's and remote branch's moves, the oldest first: when, in seconds, and the commit moved to, as its reflog has them
    pub moved: BTreeMap<String, Vec<(u64, String)>>,
    // the trees `write-tree` and `merge-tree` wrote, each by its id
    pub written: BTreeMap<String, Arc<Tree>>,
    // the files `hash-object -w` wrote, each by its id
    pub files: BTreeMap<String, String>,
    // the commit each annotated tag names, by the tag's own id, and the stash's commits, the newest first
    pub tagged: BTreeMap<String, String>,
    pub stashed: Vec<String>,
    // what the disk knows the git directory by, wherever it is moved
    pub inode: u64,
    // each index of a command's own (`GIT_INDEX_FILE`) that was left with a path unmerged, by the words its file holds
    pub aside: BTreeMap<String, Aside>,
    // what moved this tree's HEAD, the oldest first, in the reflog's words
    pub logged: Vec<String>,
    // where this tree's HEAD has stood, the oldest first: when, in seconds, and the commit, as its reflog has them. One that a command
    // leaves where it stood, as `reset` with no revision does, has no entry here, where git keeps one
    pub stood: Vec<(u64, String)>,
    pub config: BTreeMap<String, String>,
    // whether the refs and HEAD are written in the git directory too (`mirrored`)
    pub mirrored: bool,
    // whether the question at hand has found its git directory standing ([`super::settled`])
    pub seen: bool,
    // the branch HEAD names, or the commit it is detached at
    pub head: String,
    // what HEAD named before the last checkout moved it
    pub last: String,
    pub index: Tree,
    // the paths `update-index` marked, by the letter `ls-files -v` gives each: `h` assumed unchanged, `S` not to stand on disk
    pub marked: BTreeMap<String, char>,
    // the paths a stopped merge left unmerged, which `index` does not hold
    pub stages: BTreeMap<String, Stages>,
    // the merge drivers the command at hand has set to fail (`-c merge.<name>.driver=false`)
    pub failing: Vec<String>,
    // every tree of the repository as the command at hand finds them: its top and what its HEAD names
    pub trees: Vec<(String, String)>,
    // the repositories with no commit below the top, as an `add` or a `status` at hand finds them
    pub empty: Vec<String>,
}

// A command's words sorted: its flags, the rest, and what stands past a `--`.
pub(super) struct Words<'a> {
    pub flags: Vec<&'a str>,
    pub free: Vec<&'a str>,
    pub paths: Vec<&'a str>,
}

impl<'a> Words<'a> {
    pub fn of(args: &[&'a str]) -> Self {
        let cut = args.iter().position(|a| *a == "--");
        let (before, after) = args.split_at(cut.unwrap_or(args.len()));
        // past `--end-of-options` a word that opens with a dash is no flag
        let end = before.iter().position(|a| *a == "--end-of-options");
        let (open, plain) = before.split_at(end.map_or(before.len(), |at| at + 1));
        let (flags, mut free): (Vec<_>, Vec<_>) =
            open.iter().partition(|a| a.starts_with('-') && **a != "-");
        free.extend(plain);
        Self {
            flags,
            free,
            paths: after.iter().skip(1).copied().collect(),
        }
    }

    pub fn has(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
}

#[cfg(test)]
thread_local! {
    // How many files' texts this thread has read off the disk.
    // PROCESS: NONE - a test's own count, no process decision lies behind it.
    pub(super) static OPENED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// Every file under `dir` into `out`, each by its name after `prefix`, with its text where `wanted` says that the asker compares it, else with none.
// A name comes with the listing; a text costs a file opened, read and closed.
fn read(dir: &Path, prefix: &str, wanted: &dyn Fn(&str) -> bool, out: &mut Tree) {
    let entries = std::fs::read_dir(dir).unwrap().flatten();
    let entries: Vec<_> = entries.collect();
    // a tree or a repository of its own below the top is no file of this one
    if !prefix.is_empty() && entries.iter().any(|e| e.file_name() == ".git") {
        return;
    }
    for entry in entries {
        let path = entry.path();
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        // told by the listing itself: a question of the disk for each file took most of a listing's time
        let kind = entry.file_type().unwrap();
        if kind.is_symlink() && path.is_dir() {
            // a link to a directory is one entry whose text is where it leads: git goes past none
            let to = std::fs::read_link(&path).unwrap();
            out.insert(name, to.to_string_lossy().into_owned());
        } else if kind.is_dir() {
            // git's own directory is no file either
            if !name.ends_with(".git") {
                read(&path, &format!("{name}/"), wanted, out);
            }
        } else if name != ".git" {
            let bytes = wanted(&name).then(|| bytes(&path)).flatten();
            let bytes = bytes.unwrap_or_default();
            #[cfg(test)]
            OPENED.set(OPENED.get() + usize::from(wanted(&name)));
            out.insert(name, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
}

impl Repo {
    // NAMES MAIN: a new repository's first branch
    pub fn new(top: PathBuf) -> Self {
        Self {
            own: top.join(".git"),
            common: top.join(".git"),
            commits: Vec::new(),
            refs: BTreeMap::new(),
            moved: BTreeMap::new(),
            head: karo_project::text("refs/heads/{branches.main}").to_owned(),
            last: karo_project::text("refs/heads/{branches.main}").to_owned(),
            index: Tree::new(),
            marked: BTreeMap::new(),
            stages: BTreeMap::new(),
            written: BTreeMap::new(),
            files: BTreeMap::new(),
            tagged: BTreeMap::new(),
            stashed: Vec::new(),
            inode: super::moved::inode(&top.join(".git")),
            aside: BTreeMap::new(),
            logged: Vec::new(),
            stood: Vec::new(),
            config: BTreeMap::new(),
            mirrored: false,
            seen: false,
            failing: Vec::new(),
            trees: Vec::new(),
            empty: Vec::new(),
            top,
        }
    }

    // A repository of no files, `top` its git directory, its refs written there.
    pub fn bare(top: PathBuf) -> Self {
        let mut repo = Self::new(top.clone());
        (repo.own, repo.common, repo.mirrored) = (top.clone(), top, true);
        repo.mirror(&BTreeMap::new(), "");
        repo
    }

    // One command of git, asked from the directory `from` under the top.
    pub fn git(&mut self, from: &str, words: &[&str]) -> Said {
        let here: Vec<Cow<'_, str>> = match words[0] {
            "cat-file" | "ls-tree" | "rev-parse" | "show" => {
                words.iter().map(|w| self.here(from, w)).collect()
            }
            _ => words.iter().map(|w| Cow::Borrowed(*w)).collect(),
        };
        let words: &[&str] = &here.iter().map(|w| &**w).collect::<Vec<_>>();
        let (sub, args) = words.split_first().unwrap();
        let w = Words::of(args);
        // PROCESS: TESTS_DECIDE_ON_VALUES.unknown_git_stops_test
        let Some(options) = known(sub) else {
            panic!("the test's git in memory does not know `git {words:?}`");
        };
        // every commit here is made as the test runs, so `log`'s window in days, unlike its day or its second, holds them all
        let worded = |f: &str| match *sub {
            "log" => {
                let options = [
                    "--since=",
                    "--until=",
                    "--max-age=",
                    "--format=",
                    "--grep=",
                    "-G",
                    "-S",
                ];
                options.iter().any(|o| f.starts_with(o)) || super::list::most(f).is_some()
            }
            "rev-list" => ["--since=", "--before="]
                .iter()
                .filter_map(|o| f.strip_prefix(o))
                .any(|v| super::list::of_a_day(v) || v.starts_with('@')),
            "merge-tree" => f.starts_with("--merge-base="),
            "read-tree" | "checkout-index" => f.starts_with("--prefix="),
            "rev-parse" => f.starts_with("--short="),
            "for-each-ref" => ["--format=", "--count="].iter().any(|o| f.starts_with(o)),
            "show" => f.starts_with("--format="),
            // read as plain text, which is all its askers give it
            "diff" => ["-G", "-U", "--diff-filter="]
                .iter()
                .any(|o| f.starts_with(o)),
            "commit" => f.starts_with("--author=") || f.starts_with("--date="),
            _ => false,
        };
        let strange = |f: &&&str| !options.contains(*f) && !worded(f);
        if let Some(flag) = w.flags.iter().find(strange) {
            panic!("the test's git in memory does not know `{flag}` of `git {words:?}`");
        }
        // what a marked path is to a command that writes the index is not known here
        let writes_it = ["add", "clean", "mv", "restore", "rm"].contains(sub);
        let reads = *sub == "update-index" || (READS.contains(sub) && !writes_it);
        let told = self.marked.is_empty() || reads;
        assert!(told, "`git {words:?}` past a marked path is not known");
        let lock = self.own.join("index.lock");
        let writes = [
            "add",
            "checkout",
            "cherry-pick",
            "commit",
            "merge",
            "mv",
            "read-tree",
            "reset",
            "restore",
            "revert",
            "rm",
            "write-tree",
        ];
        if writes.contains(sub) && lock.exists() {
            let why = format!("fatal: Unable to create '{}': File exists.", lock.display());
            return refused(128, why);
        }
        if (writes.contains(sub) || *sub == "status") && self.index_corrupt() {
            return refused(128, "error: bad signature\nfatal: index file corrupt");
        }
        // PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
        if !past_index(words) {
            self.moved_in();
        }
        self.answered(from, words, &w)
    }

    // [`Repo::git`]'s answer to a command it knows, its words sorted in `w`.
    fn answered(&mut self, from: &str, words: &[&str], w: &Words) -> Said {
        let (sub, args) = words.split_first().unwrap();
        match *sub {
            "rev-parse" => self.rev_parse(from, args),
            "diff" => self.diff(from, w),
            "status" => self.status(from, w),
            "show" if w.free.first().is_some_and(|r| r.contains(':')) => self.show(w.free[0]),
            "show" if w.has("--name-only") && w.has("--format=") && !w.has("-m") => {
                self.names_of(w)
            }
            // with its files' counts, each commit named is listed as any log lists it
            "log" if w.has("--no-walk=unsorted") && w.has("--numstat") => self.log(from, args),
            "log" if w.has("--no-walk=unsorted") && w.has("--stdin") => self.each_named(w),
            "log" if w.has("--no-walk=unsorted") && !w.has("--name-only") => self.messages(w),
            "log" if w.has("-g") && w.free[0] == super::stash::REF => self.stash_listed(w),
            "log" if w.has("-g") => self.last_moves(w),
            "stash" => self.stash(args),
            "tag" => self.tag(args),
            "log" => self.log(from, args),
            "show" if w.has("-s") || w.has("--name-only") || w.has("--numstat") => {
                self.log(from, &[&["-1"], args].concat())
            }
            "show" => self.show_change(from, w),
            "rev-list" => self.rev_list(from, args),
            "gc" => self.pruned(),
            "for-each-ref" => self.refs_listed(args),
            "grep" => self.grep(from, args),
            "diff-tree" => self.diff_tree(from, w),
            "check-attr" => self.attribute(from, w),
            "check-ignore" => self.ignores(from, w.paths[0]),
            "merge-file" => super::pick::merge_file(&self.top.join(from), args),
            "merge-tree" => self.merge_tree(from, w),
            "write-tree" => self.write_tree(),
            "blame" => self.blame(from, w.paths[0]),
            "clean" => self.clean(from, w),
            "cat-file" => self.cat_file(w),
            "ls-tree" => self.ls_tree(from, w),
            "merge-base" => self.merge_base(w),
            "ls-files" => self.ls_files(from, w),
            "hash-object" if w.has("-t") => {
                // the empty tree, the one asked for from a file
                assert_eq!(w.free, ["tree", "/dev/null"]);
                self.kept(Tree::new())
            }
            "hash-object" if w.has("-w") => {
                self.keep_file(from, w.free.iter().chain(&w.paths).next().unwrap())
            }
            "hash-object" => self.hash_object(from, w.paths[0]),
            _ => self.written(from, words, w),
        }
    }

    // [`Repo::answered`]'s answer to a command that changes the repository, its index or its files.
    fn written(&mut self, from: &str, words: &[&str], w: &Words) -> Said {
        let (sub, args) = words.split_first().unwrap();
        match *sub {
            // no commit is reached here by a reflog entry alone, so there is none to let go
            "reflog" if w.free.first() == Some(&"expire") => fails(0),
            "reflog" => said(
                self.logged
                    .iter()
                    .rev()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            "read-tree" => self.read_tree(from, w),
            "checkout-index" => self.checkout_index(from, w),
            "update-index" if w.has("--force-remove") => self.off_index(from, w.paths[0]),
            "update-index" if w.has("--assume-unchanged") => self.mark(from, w, 'h'),
            "update-index" if w.has("--skip-worktree") => self.mark(from, w, 'S'),
            "update-index" if w.has("--refresh") => self.refreshed(),
            "update-index" => self.put_by_id(w.free[0]),
            "commit-tree" => self.commit_tree(from, args),
            "revert" if w.has("--quit") => self.quit(),
            "revert" if w.has("--abort") => self.revert_abort(),
            "revert" => self.revert(w),
            "cherry-pick" if w.has("-n") || w.has("--no-commit") => self.pick(args),
            "cherry-pick" if w.has("--continue") => self.pick_on("commit (cherry-pick)"),
            "cherry-pick" if w.has("--skip") || w.has("--abort") => self.pick_off(w.has("--skip")),
            "cherry-pick" => self.pick_made(args),
            "add" => self.add(from, w),
            "commit" => self.commit(from, args),
            "update-ref" => self.update_ref(&Words::of(&valued(args, "-m").1)),
            "symbolic-ref" => self.symbolic_ref(w),
            "rm" if w.has("--cached") => self.drop_staged(from, w),
            "rm" => self.remove(from, w),
            "mv" => self.rename(from, w),
            "branch" if w.has("--show-current") => {
                said(self.head.strip_prefix("refs/heads/").unwrap_or_default())
            }
            "branch" => {
                // the branch checked out is not moved by force either
                let force = w.has("-f") && self.head != format!("refs/heads/{}", w.free[0]);
                self.branch((w.free[0], force), w.free.get(1).unwrap_or(&"HEAD"))
            }
            "merge" if w.has("--abort") => self.merge_abort(),
            "merge" if w.has("--quit") => self.quit(),
            "merge" if w.has("--continue") => {
                if self.own.join("MERGE_HEAD").exists() {
                    self.commit(from, &["--no-edit"])
                } else {
                    refused(
                        128,
                        "fatal: There is no merge in progress (MERGE_HEAD missing).",
                    )
                }
            }
            "merge" => self.merge(args),
            "config" => self.setting(w),
            "checkout" => self.checkout(from, w),
            "reset" if w.has("--merge") => self.reset_merge(),
            "reset" if !w.paths.is_empty() => {
                let rev = w.free.first().unwrap_or(&"HEAD");
                self.restore_staged(from, rev, &w.paths)
            }
            "reset" => self.reset(w),
            "restore" => {
                let named = [&w.free[..], &w.paths].concat();
                self.restore_staged(from, "HEAD", &named)
            }
            _ => panic!("the test's git in memory does not know `git {words:?}`"),
        }
    }

    pub fn holds(&self, path: &str) -> bool {
        self.index.contains_key(path) || self.stages.contains_key(path)
    }

    // Every file on disk under the top, with the text of those alone that `wanted` names, the others' empty: for an asker that compares no other text.
    // PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
    pub fn on_disk_with(&self, wanted: &dyn Fn(&str) -> bool) -> Tree {
        let mut all = Tree::new();
        read(&self.top, "", wanted, &mut all);
        all
    }

    // `update-index --assume-unchanged | --skip-worktree <path>`: the path marked `how`, its file on disk looked at no more.
    fn mark(&mut self, from: &str, w: &Words, how: char) -> Said {
        let path = self.spec(from, w.free[0]);
        let Some(path) = path.filter(|p| self.index.contains_key(p)) else {
            return fails(128);
        };
        self.marked.insert(path, how);
        fails(0)
    }

    // The files on disk git would list: each tracked one, a marked one as the index has it, and each that `.gitignore` does not name. A
    // rule that opens with `/` is a path from the top, as is one with a `/` inside it, any other a file's or a directory's name
    // anywhere, whole or as `*<ending>`.
    pub fn work(&self) -> Tree {
        self.work_with(&|_| true)
    }

    // ... with the text of those alone that `wanted` names, as [`Repo::on_disk_with`] gives them.
    pub fn work_with(&self, wanted: &dyn Fn(&str) -> bool) -> Tree {
        let mut all = self.on_disk_with(wanted);
        self.unignored(&mut all);
        let marked = self.marked.keys();
        all.extend(marked.map(|p| (p.clone(), self.index[p].clone())));
        all
    }

    // `all` without each path that is not tracked and that a rule names.
    pub fn unignored(&self, all: &mut Tree) {
        let rules = std::fs::read_to_string(self.top.join(".gitignore"));
        let mut rules = rules.unwrap_or_default();
        let own = std::fs::read_to_string(self.common.join("info/exclude"));
        rules += &format!("\n{}", own.unwrap_or_default());
        let ignored: BTreeSet<&str> = rules.lines().map(|l| l.trim_end_matches('/')).collect();
        let whole = ignored.iter().filter(|l| l.contains('/'));
        let whole = whole.map(|l| l.trim_start_matches('/').to_owned());
        let whole: Vec<String> = whole.collect();
        let endings: Vec<&str> = ignored.iter().filter_map(|l| l.strip_prefix('*')).collect();
        let part_named = |part: &str| {
            ignored.contains(part) || endings.iter().any(|ending| part.ends_with(ending))
        };
        let named = |p: &str| p.split('/').any(part_named) || under(&whole, p);
        all.retain(|p, _| self.holds(p) || !named(p));
    }

    // `check-ignore`: whether a rule names `path`, which is not tracked; it need not stand on disk.
    fn ignores(&self, from: &str, path: &str) -> Said {
        let Some(named) = self.spec(from, path) else {
            return refused(
                128,
                format!("fatal: {path}: '{path}' is outside repository"),
            );
        };
        let mut left = Tree::from([(named, String::new())]);
        self.unignored(&mut left);
        fails(i32::from(!left.is_empty()))
    }

    // The tracked files as they stand on disk.
    pub fn tracked(&self) -> Tree {
        let mut work = self.work_with(&|p| self.holds(p));
        work.retain(|p, _| self.holds(p));
        work
    }

    // The commit `rev` names: HEAD, a merge's other side, a ref by any of its names, or an id or its start.
    pub fn commit_of(&self, rev: &str) -> Option<&Commit> {
        // a commit's whole id, which most askers give, needs no reading
        if let Some(c) = self.commits.iter().find(|c| c.id == rev) {
            return Some(c);
        }
        let rev = rev.strip_suffix("^{commit}").unwrap_or(rev);
        if let Some(at) = rev.rfind(['^', '~']) {
            let (child, n) = (&rev[..at], &rev[at + 1..]);
            let n: usize = if n.is_empty() { 1 } else { n.parse().ok()? };
            let mut of = self.commit_of(child)?;
            if rev[at..].starts_with('^') {
                return self.commit_of(of.parents.get(n.checked_sub(1)?)?);
            }
            for _ in 0..n {
                of = self.commit_of(of.parents.first()?)?;
            }
            return Some(of);
        }
        let named = match rev {
            "HEAD" => self.refs.get(&self.head).unwrap_or(&self.head).clone(),
            "CHERRY_PICK_HEAD" | "MERGE_HEAD" | "REVERT_HEAD" => {
                std::fs::read_to_string(self.own.join(rev)).ok()?
            }
            _ => {
                let held = self.stash_at(rev).or_else(|| self.ref_of(rev));
                held.map_or(rev, String::as_str).to_owned()
            }
        };
        let id = named.trim();
        let id = self.tagged.get(id).map_or(id, String::as_str);
        self.commits
            .iter()
            .find(|c| id.len() >= 4 && c.id.starts_with(id))
            .map(Arc::as_ref)
    }

    // What the ref `rev` names, by any of its names, holds.
    pub fn ref_of(&self, rev: &str) -> Option<&String> {
        ["", "refs/", "refs/tags/", "refs/heads/", "refs/remotes/"]
            .iter()
            .find_map(|p| self.refs.get(&format!("{p}{rev}")))
    }

    // Every file of the commit or the tree `rev` names.
    pub fn files_of(&self, rev: &str) -> Option<Cow<'_, Tree>> {
        if let Some((rev, dir)) = rev.split_once(':') {
            let held = below(&*self.files_of(rev)?, dir);
            return (!held.is_empty()).then_some(Cow::Owned(held));
        }
        let rev = rev.strip_suffix("^{tree}").unwrap_or(rev);
        if let Some(c) = self.commit_of(rev) {
            return Some(Cow::Borrowed(&c.tree));
        }
        if rev == EMPTY_TREE {
            return Some(Cow::Owned(Tree::new()));
        }
        let of_a_commit = || {
            let mut all = self.commits.iter().map(|c| &c.tree);
            all.find(|t| rev.len() == 40 && tree_id(t) == rev)
        };
        let written = self.written.get(rev).map(Arc::as_ref);
        written.or_else(of_a_commit).map(Cow::Borrowed)
    }

    // `config [--local] [--get | --get-all | --unset] <key>`, and with a value the setting made. A key holds one value here.
    fn setting(&mut self, w: &Words) -> Said {
        if w.has("--unset") {
            let was = self.config.remove(w.free[0]);
            return fails(if was.is_some() { 0 } else { 5 });
        }
        if let [key, value] = w.free[..] {
            self.config.insert(key.to_owned(), value.to_owned());
            return fails(0);
        }
        let held = self.config.get(w.free[0]);
        held.map_or_else(|| fails(1), said)
    }

    // The refs and HEAD that are not as `refs` and `head` had them, written in the git directory as git keeps them there.
    pub fn mirror(&self, refs: &BTreeMap<String, String>, head: &str) {
        for name in refs.keys().filter(|n| !self.refs.contains_key(*n)) {
            let _ = std::fs::remove_file(self.common.join(name));
        }
        for (name, id) in self.refs.iter().filter(|(n, id)| refs.get(*n) != Some(id)) {
            super::put(&self.common.join(name), &format!("{id}\n")).unwrap();
        }
        if self.head != head {
            let on = if self.head.starts_with("refs/") {
                "ref: "
            } else {
                ""
            };
            std::fs::write(self.own.join("HEAD"), format!("{on}{}\n", self.head)).unwrap();
        }
    }

    // The files HEAD holds; none before the first commit.
    pub fn head_tree(&self) -> Tree {
        self.commit_of("HEAD")
            .map_or_else(Tree::new, |c| c.tree.clone())
    }

    // The text at `<rev>:<path>`, the revision a commit or a tree, `:<path>` in the index, or `:<n>:<path>` at an unmerged path's stage.
    pub fn blob(&self, spec: &str) -> Option<String> {
        let (rev, path) = spec.split_once(':')?;
        if rev.is_empty() {
            if let Some(("0", path)) = path.split_once(':') {
                return self.index.get(path).cloned();
            }
            if let Some((stage @ ("1" | "2" | "3"), path)) = path.split_once(':') {
                let at = stage.parse::<usize>().unwrap() - 1;
                return self.stages.get(path)?[at].clone();
            }
            return self.index.get(path).cloned();
        }
        self.files_of(rev)?.get(path).cloned()
    }

    // `word`, where it is `<rev>:./<path>` or `<rev>:../<path>`, with its path from the top: git reads these two from the directory
    // `from`, and any other `<rev>:<path>` as it is written.
    pub fn here<'a>(&self, from: &str, word: &'a str) -> Cow<'a, str> {
        let at = [":./", ":../"].iter().filter_map(|m| word.find(m)).min();
        let whole = at.and_then(|at| {
            let (rev, path) = word.split_at(at + 1);
            Some(rev.to_owned() + &self.spec(from, path)?)
        });
        whole.map_or(Cow::Borrowed(word), Cow::Owned)
    }

    // [`Repo::files_of`] what `rev` names to one who asks in the directory `from`.
    pub fn files_at(&self, from: &str, rev: &str) -> Option<Cow<'_, Tree>> {
        self.files_of(&self.here(from, rev))
    }

    // Each word as a path from the top, read from the directory `from`; None where one leaves the repository.
    pub fn specs(&self, from: &str, words: &[&str]) -> Option<Vec<String>> {
        words.iter().map(|w| self.spec(from, w)).collect()
    }

    pub fn spec(&self, from: &str, word: &str) -> Option<String> {
        if let Some(out) = word.strip_prefix(LEFT_OUT) {
            return Some(LEFT_OUT.to_owned() + &self.spec(from, out)?);
        }
        if let Some(out) = word.strip_prefix(":(exclude,glob)") {
            return Some(format!("{LEFT_OUT}{GLOB}{}", self.spec(from, out)?));
        }
        if let Some(glob) = word.strip_prefix(GLOB) {
            return Some(GLOB.to_owned() + &self.spec(from, glob)?);
        }
        if let Some(name) = word.strip_prefix(":(literal)") {
            assert!(!name.contains('*'), "not known here: {word:?}");
            return self.spec(from, name);
        }
        // another pattern's magic word, taken for a file's name, would match nothing and say so to no one
        assert!(!word.starts_with(":("), "not known here: {word:?}");
        let top = self.top.to_string_lossy();
        let whole = match word.strip_prefix(":/") {
            Some(rest) => rest.to_owned(),
            None if word.starts_with('/') => word.strip_prefix(&*top)?.to_owned(),
            None => format!("{from}/{word}"),
        };
        let mut parts: Vec<&str> = Vec::new();
        for part in whole.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                _ => parts.push(part),
            }
        }
        Some(parts.join("/"))
    }
}

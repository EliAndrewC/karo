// Each git write that names a directory, a stash or a patch, over a real repository: refused where a file it takes holds a block.

use std::path::Path;

use super::held_under;
use karo_os::tempdir::TempDir;

const BLOCK: &str = "<!-- SOURCE: GM NOTES -->\nThe color of the sky.\n<!-- END SOURCE -->\n";

fn git(dir: &Path, args: &[&str]) {
    let mut git = std::process::Command::new("git");
    git.args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE");
    let done = karo_os::spawn::output(&mut git).unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
}

fn write(dir: &Path, name: &str, text: &str) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "x"]);
}

// A repository tagged `plain` where `ours/a.md` alone differs from HEAD, and `old` where `docs/gm.md` does too and `late/new.md`, which
// holds a block, is not yet there.
fn repo(name: &str) -> TempDir {
    let dir = TempDir::new(name);
    git(dir.path(), &["init", "-q", "-b", "main"]);
    filled(dir)
}

// [`repo`], its commits and index held in memory.
fn in_memory(name: &str) -> TempDir {
    let dir = TempDir::new(name);
    let at = dir.path().to_str().unwrap();
    karo_held_git::run(at, &["init", "-q", "-b", "main"]);
    filled(dir)
}

fn filled(dir: TempDir) -> TempDir {
    let d = dir.path();
    write(d, "docs/gm.md", &BLOCK.replace("sky", "sea"));
    write(d, "late/keep.md", "ours\n");
    write(d, "ours/a.md", "one\n");
    commit(d);
    git(d, &["tag", "old"]);
    write(d, "docs/gm.md", BLOCK);
    write(d, "late/new.md", BLOCK);
    commit(d);
    git(d, &["tag", "plain"]);
    write(d, "ours/a.md", "two\n");
    commit(d);
    dir
}

fn at(dir: &TempDir, cwd: &str, cmd: &str) -> Option<String> {
    held_under(cmd, dir.path().join(cwd).to_str().unwrap(), "")
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused: a revision's text over a directory is refused where it changes a file
// holding a block, and passes where it changes none.
#[test]
fn a_revision_taken_for_a_directory_is_judged_by_the_files_it_changes() {
    let dir = repo("source-under-revision");
    let gm = Some("docs/gm.md".to_owned());
    for cmd in [
        "git checkout old -- docs",
        "git checkout old docs",
        "git checkout old -- .",
        "git checkout old -- d*",
        "git checkout old -- '*.md'",
        "git checkout old -- ':/docs'",
        // git's answer before the command is not the one that stands at the write
        "git fetch && git checkout plain -- docs",
        "git restore -s old docs",
        "git restore --source=old docs",
        // a revision git does not know yet: what lies there is read
        "git checkout $OLD -- docs",
        "git fetch; git checkout gone -- docs",
    ] {
        assert_eq!(at(&dir, "", cmd), gm, "{cmd}");
    }
    for cmd in ["git checkout old -- .", "git checkout $OLD -- ."] {
        assert_eq!(at(&dir, "docs", cmd), gm, "{cmd}");
    }
    for cmd in [
        "git checkout plain -- .",
        "git checkout old -- ours",
        "git checkout old -- 'ours/*'",
        "git fetch && git checkout plain -- ours",
        "git checkout gone -- ours",
        "git checkout -- docs",
        "git restore docs",
        // a checkout leaves the file the revision lacks
        "git checkout old -- late",
        "git checkout old -- docs/gm.md",
    ] {
        assert_eq!(at(&dir, "", cmd), None, "{cmd}");
    }
    let new = Some("late/new.md".to_owned());
    for cmd in [
        "git restore -s old late",
        "git checkout --no-overlay old -- late",
    ] {
        assert_eq!(at(&dir, "", cmd), new, "{cmd}");
    }
    // where no repository stands git writes nothing
    let bare = TempDir::new("source-under-none");
    write(bare.path(), "docs/gm.md", BLOCK);
    assert_eq!(at(&bare, "", "git checkout old -- docs"), None);
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused: a conflict's side taken for a directory reaches the unmerged files alone.
#[test]
fn a_conflicts_side_reaches_the_unmerged_files() {
    let dir = repo("source-under-side");
    let side = "git checkout --theirs -- docs";
    assert_eq!(at(&dir, "", side), None);
    // the conflict the same command leaves is not there yet
    let merged = "git merge other; git checkout --theirs docs";
    assert_eq!(at(&dir, "", merged), Some("docs/gm.md".to_owned()));
    git(dir.path(), &["checkout", "-qb", "other", "old"]);
    write(dir.path(), "docs/gm.md", &BLOCK.replace("sky", "sun"));
    commit(dir.path());
    let mut merge = std::process::Command::new("git");
    merge.args(["merge", "-q", "main"]).current_dir(dir.path());
    assert!(!karo_os::spawn::output(&mut merge).unwrap().status.success());
    for cmd in [side, "git restore --ours docs", "git checkout -m -- docs"] {
        assert_eq!(at(&dir, "", cmd), Some("docs/gm.md".to_owned()), "{cmd}");
    }
    assert_eq!(at(&dir, "", "git checkout --ours -- late"), None);
    // one resolved and added is written out again
    write(dir.path(), "docs/gm.md", BLOCK);
    git(dir.path(), &["add", "docs/gm.md"]);
    let again = at(&dir, "docs", "git checkout -m -- .");
    assert_eq!(again, Some("docs/gm.md".to_owned()));
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused: a stash is judged by the files it brings, wherever git runs, and one the
// command itself took brings back what stood.
#[test]
fn a_stash_is_judged_by_the_files_it_brings() {
    let dir = repo("source-under-stash");
    let d = dir.path();
    let gm = Some("docs/gm.md".to_owned());
    // no stash there is: a pop alone cannot be read, one after the command's own stash brings nothing
    assert_eq!(at(&dir, "", "git stash pop"), gm);
    assert_eq!(at(&dir, "", "git stash; make; git stash pop"), None);
    write(d, "docs/gm.md", &BLOCK.replace("sky", "sun"));
    git(d, &["stash", "-q"]);
    write(d, "ours/a.md", "three\n");
    git(d, &["stash", "-q"]);
    assert_eq!(at(&dir, "", "git stash pop -q"), None);
    assert_eq!(at(&dir, "ours", "git stash pop stash@{1}"), gm);
    assert_eq!(at(&dir, "", "git stash apply $SHA"), gm);
    // after the command's own stash: a bare pop may take the stash newest now, where that stash took nothing
    let own = "git stash -q; make; git stash pop";
    assert_eq!(at(&dir, "", own), None);
    // a number is moved by it, and a second pop reaches past it: each stash standing is read
    for moved in [
        "git stash; git stash pop stash@{1}",
        "git stash; git stash apply 2",
        "git stash pop; git stash pop",
        "git stash drop && git stash pop",
        "git stash; git stash apply $SHA",
    ] {
        assert_eq!(at(&dir, "", moved), gm, "{moved}");
    }
    git(d, &["stash", "drop", "-q"]);
    for cmd in [own, "git stash push -q -- ours; make; git stash pop"] {
        assert_eq!(at(&dir, "", cmd), gm, "{cmd}");
    }
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused: a patch the hook cannot read is held by what the repository holds; one it can
// is judged by its own files.
#[test]
fn an_unread_patch_is_held_by_what_the_repository_holds() {
    let dir = repo("source-under-patch");
    let gm = Some("docs/gm.md".to_owned());
    assert_eq!(at(&dir, "ours", "git apply $P"), gm);
    assert_eq!(at(&dir, "", "git diff old > p; git apply p"), gm);
    write(dir.path(), "p", "--- a/ours/a.md\n+++ b/ours/a.md\n");
    assert_eq!(at(&dir, "", "git apply p"), None);
    let none = TempDir::new("source-under-no-block");
    git(none.path(), &["init", "-q"]);
    write(none.path(), "a.md", "ours\n");
    commit(none.path());
    assert_eq!(at(&none, "", "git apply $P"), None);
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused: a patch the command itself makes by `git diff` is judged by the files git
// says that diff names, and a loop's patches are each read. Each form here was refused with no block touched (S2430).
// SLOW: some fifty commands over one repository in memory, a real `sed` started for those that rewrite a patch
#[test]
fn a_patch_the_command_makes_is_judged_by_what_its_diff_names() {
    let dir = in_memory("source-under-made");
    let other = in_memory("source-under-other");
    let d = dir.path();
    let gm = Some("docs/gm.md".to_owned());
    write(d, "ours/a.md", "three\n");
    let hash_of = |rev: &str| {
        let said = karo_os::tool::ask(d, "git", &["rev-parse", rev], "");
        said.out.trim().to_owned()
    };
    let (hash, old) = (hash_of("HEAD"), hash_of("old"));
    let out = TempDir::new("source-under-patches");
    let o = out.path().to_string_lossy().into_owned();
    for name in ["s-a.patch", "s-b.patch"] {
        write(out.path(), name, "--- a/ours/a.md\n+++ b/ours/a.md\n");
    }
    write(
        out.path(),
        "gm.patch",
        "--- a/docs/gm.md\n+++ b/docs/gm.md\n",
    );
    for cmd in [
        "git diff > O/p; git apply -R O/p",
        "git diff HEAD --binary -- $F > O/p; git apply -R O/p",
        "git diff -- ours > O/p && git apply -R O/p && make x && git apply O/p",
        "git diff old plain -- ours > O/p; git apply O/p",
        "git diff --stat; git diff > O/p; git apply -R O/p",
        "git show HEAD:docs/gm.md > O/x; git diff > O/p; git apply O/p",
        "git show HEAD > O/p; git apply -R O/p",
        "git add -N ours; git diff HEAD -- ours > O/p; git apply O/p",
        "for c in a b; do git apply O/s-$c.patch; done",
        "B=T; git -C $B diff > O/p; git apply O/p",
        // each of these was refused after S2430 with no block touched (S3025): what moves another repository, or comes after the
        // diff, or names files with no `--`
        "git diff > O/p; cd T && git reset -q --hard HEAD && git checkout -q . && git apply O/p && git commit -qam x",
        "git diff > O/p && git checkout -q ours/a.md late && git apply O/p",
        "git checkout -q .; git diff > O/p; git apply O/p",
        "git diff > O/p; git checkout -- . && git merge --ff-only side; git apply -3 O/p",
        "cat > O/p <<'E'\n--- a/ours/a.md\n+++ b/ours/a.md\nE\ngit apply O/p",
        // and each of these after S3025 (S3597): a commit or a reset to HEAD brings no other text, a patch `sed` rewrites is read as
        // `sed` leaves it, and one that is not there is refused by git
        "git reset -q --hard && git commit -qam x && make y; git diff --binary > O/p; git apply O/p",
        "git reset -q HEAD; git diff HEAD -- ours > O/p; git apply O/p",
        "git diff HEAD -- ours > O/q; sed -E 's/one/two/g;s/x/y/' O/q > O/p; git apply --recount O/p",
        "sed s/a.md/b.md/ O/s-a.patch > O/p; git apply O/p",
        "git diff > O/p; sed -i s/one/two/ O/p; git apply O/p",
        "cat > O/p <<'E'\n--- a/x\n+++ b/x\nE\nsed -i s/x/y/ O/p; sed -i s/y/z/ O/p; git apply O/p",
        "git merge --ff-only side 2>&1 | tail -1; git apply -3 O/none.patch",
    ] {
        let t = other.path().to_string_lossy().into_owned();
        let cmd = cmd
            .replace("O/", &format!("{o}/"))
            .replace("cd T ", &format!("cd {t} "))
            .replace("=T;", &format!("={t};"));
        assert_eq!(at(&dir, "", &cmd), None, "{cmd}");
    }
    for cmd in [
        "git diff old > O/p; git apply O/p",
        "git diff old -- $F > O/p; git apply O/p",
        "git diff $(cat rev) > O/p; git apply O/p",
        "git diff --no-prefix > O/p; git apply O/p",
        "git diff > O/p; git apply -p2 O/p",
        "git diff > O/p; git apply --directory=ours O/p",
        // a commit and a reset make the last commit's files another's, and what is HEAD^ now
        "git commit -qam x; git diff HEAD^ > O/p; git apply O/p",
        "git reset -q; git show HEAD^ > O/p; git apply -R O/p",
        "git commit -q --amend; git show > O/p; git apply -R O/p",
        "git reset -q old; git diff > O/p; git apply O/p",
        // a name `sed` puts in, or what it is given not known, or a `sed` that fails
        "sed s,ours/a,docs/gm, O/s-a.patch > O/p; git apply O/p",
        "sed s/x/y/ O/gm.patch > O/p; git apply O/p",
        "git diff old > O/q; sed s/x/y/ O/q > O/p; git apply O/p",
        "git diff -- $(ls) > O/q; sed s/x/y/ O/q > O/p; git apply O/p",
        "git add -N .; git diff > O/p; sed -i s/x/y/ O/p; git apply O/p",
        "make > O/q; sed s/x/y/ O/q > O/p; git apply O/p",
        "sed s/x/y/ O/q > O/p; git diff > O/q; git apply O/p",
        "sed s/x/$Y/ O/s-a.patch > O/p; git apply O/p",
        "sed 's/x/' O/s-a.patch > O/p; git apply O/p",
        "sed s/x/y/ O/none.patch > O/p; git apply O/p",
        "sed s/x/y/ O/s-a.patch O/s-b.patch > O/p; git apply O/p",
        "sed s/x/y/ O/s-a.patch > O/p; cp O/gm.patch O/p; git apply O/p",
        "cd /; sed s/x/y/ O/s-a.patch > O/p; cd -; git apply O/p",
        // one not there that something before it may make
        "make x; git apply O/none.patch",
        "git diff --output=O/none.patch old; git apply O/none.patch",
        "git merge side; git apply none.patch",
        "echo x > $(cat f); git apply O/none.patch",
        "git merge side; git diff HASH > O/p; git apply O/p",
        // each switches to text this tree does not show, a commit's hash telling nothing of it
        "git checkout -qb s old; git diff plain > O/p; git checkout -q main; git apply O/p",
        "git checkout -qB ours old; git diff > O/p; git apply O/p",
        "git switch side && git checkout HASH -- docs",
        "git switch side; git show HASH > O/p; git apply O/p",
        "git fetch; git show HEAD > O/p; git apply O/p",
        "git checkout side; git diff > O/p; git apply O/p",
        "git show HASH:docs/gm.md > O/p; git apply O/p",
        "git diff OLD HASH > O/p; git apply O/p",
        "cat > O/p <<'E'\n--- a/docs/gm.md\n+++ b/docs/gm.md\nE\ngit apply O/p",
        "cp O/gm.patch O/p; git apply O/p",
        "git diff > O/p; echo x >> O/p; git apply O/p",
        "for c in a gm; do git apply O/$c.patch; done",
        "for c in gm s-a; do git apply O/$c.patch; done",
    ] {
        let cmd = cmd
            .replace("O/", &format!("{o}/"))
            .replace("HASH", &hash)
            .replace("OLD", &old);
        assert_eq!(at(&dir, "", &cmd), gm, "{cmd}");
    }
    // one `git add` brings into the diff is not yet tracked when the hook asks
    write(d, "ours/new.md", BLOCK);
    let added = format!("git add -N ours; git diff > {o}/p; git apply -R {o}/p");
    assert_eq!(at(&dir, "", &added), Some("ours/new.md".to_owned()));
    assert_eq!(at(&dir, "docs", &added), Some("ours/new.md".to_owned()));
}

// Catches a linked work tree taken for a repository of its own, whose branches the other's commands move.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
#[test]
fn a_linked_work_tree_shares_its_revisions() {
    let dir = repo("source-under-linked");
    let out = TempDir::new("source-under-linked-tree");
    let tree = out.path().join("b1").to_string_lossy().into_owned();
    git(dir.path(), &["worktree", "add", "-q", "--detach", &tree]);
    let p = format!("{}/p", out.path().display());
    let cmd = |first: &str| format!("git -C {tree} {first}; git diff plain > {p}; git apply {p}");
    assert_eq!(at(&dir, "", &cmd("log")), None);
    let gm = Some("docs/gm.md".to_owned());
    assert_eq!(at(&dir, "", &cmd("branch -f plain old")), gm);
}

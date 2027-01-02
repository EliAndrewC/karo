// A test's scratch worktrees: the checkout, a repository with one commit on `main` whose trees stand under its `.worktrees/`, and its
// other worktrees, aged by hand.

use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

// Run git in `dir`, its repository held in memory (`karo_os::testkit::git`); panics where it fails.
pub(crate) fn git(dir: &Path, args: &[&str]) {
    let ran = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(ran.ok(), "{args:?}");
}

// Set every entry under `path` (and `path`) `days` ago.
pub(crate) fn age(path: &Path, days: u64) {
    let when = SystemTime::now() - Duration::from_secs(days * 86_400);
    let mut stack = vec![path.to_path_buf()];
    while let Some(p) = stack.pop() {
        if p.is_dir() {
            stack.extend(std::fs::read_dir(&p).unwrap().flatten().map(|e| e.path()));
        }
        std::fs::File::open(&p).unwrap().set_modified(when).unwrap();
    }
}

// The pipe at `path`, last written at `when`: opened with `O_NONBLOCK`, since opening it to read waits for a writer otherwise.
pub(crate) fn pipe_at(path: &Path, when: SystemTime) {
    // PROCESS: NONE - Linux's own number for the flag
    const O_NONBLOCK: i32 = 0o4000;
    let opened = std::fs::File::options()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(path);
    opened.unwrap().set_modified(when).unwrap();
}

// A pipe at `path`, it and its directory `days` ago.
pub(crate) fn pipe(path: &Path, days: u64) {
    let dir = path.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    let made = Command::new("mkfifo").arg(path).status();
    assert!(made.is_ok_and(|s| s.success()));
    let when = SystemTime::now() - Duration::from_secs(days * 86_400);
    pipe_at(path, when);
    std::fs::File::open(dir)
        .unwrap()
        .set_modified(when)
        .unwrap();
}

// The registry of the checkout at `mirror` names its coordinator's tree, `.worktrees/coordinator`, which is what marks the layout: the
// directory its trees stand in.
pub(crate) fn layout(mirror: &Path) -> PathBuf {
    use karo_text::builder_pool::{write, Tree, COORDINATOR};
    let own = mirror.join(karo_text::layout::WORKTREES);
    std::fs::create_dir_all(mirror.join(".git")).unwrap();
    std::fs::create_dir_all(own.join(COORDINATOR)).unwrap();
    let entry = Tree {
        tree: own.join(COORDINATOR),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    write(&mirror.join(".git"), &[entry]).unwrap();
    own
}

// A detached worktree on `main` of the checkout at `mirror` (one commit, made on the first call) at `tree`.
pub(crate) fn worktree(mirror: &Path, tree: &Path) -> PathBuf {
    let clone = mirror.to_path_buf();
    if !clone.join("f").exists() {
        std::fs::create_dir_all(&clone).unwrap();
        git(&clone, &["init", "-q", "-b", "main"]);
        std::fs::write(clone.join("f"), "x").unwrap();
        git(&clone, &["add", "f"]);
        git(&clone, &["commit", "-qm", "one"]);
    }
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            tree.to_str().unwrap(),
            "main",
        ],
    );
    tree.to_path_buf()
}

// A clean worktree at `tree`, it and the checkout's worktree records idle `days`.
pub(crate) fn clean(mirror: &Path, tree: &Path, days: u64) -> PathBuf {
    worktree(mirror, tree);
    age(tree, days);
    age(&mirror.join(".git/worktrees"), days);
    tree.to_path_buf()
}

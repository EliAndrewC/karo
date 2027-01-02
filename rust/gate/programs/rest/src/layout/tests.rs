use super::cli;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{Tree, COORDINATOR};
use std::path::{Path, PathBuf};

// A worktree at `tree` of the repository whose common directory is `common`, as git writes one (`gitdir:` naming
// `common/worktrees/<id>`, whose `commondir` is `../..`).
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// `layout <words>` asked at `here`: (stdout, stderr, code).
fn ask(words: &[&str], here: &Path) -> (String, String, i32) {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = cli(&args, here);
    (r.stdout, r.stderr, r.code)
}

// The answer to `layout <words>` at `here`: one path and a newline, exit 0, nothing on stderr.
fn path(words: &[&str], here: &Path) -> PathBuf {
    let (out, err, code) = ask(words, here);
    let at = here.display().to_string();
    assert_eq!((code, err.as_str()), (0, ""), "{words:?} at {at}");
    let line = out.strip_suffix('\n').unwrap_or_default();
    let lines = out.matches('\n').count();
    assert_eq!(lines, 1, "{words:?}: one line and a newline, got {out:?}");
    PathBuf::from(line)
}

// `/karo/.git` is the common directory and every tree is under `.worktrees/`.
// An old path is refused in place of an answer.
#[test]
fn every_name_in_the_new_layout_with_the_coordinator_entry_absent_then_present() {
    let dir = TempDir::new("gate-layout-new");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let checkout = root.join("karo");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    // the entry absent: the checkout is its own coordinator's tree
    assert_eq!(path(&["coordinator"], &b1), checkout);
    let entry = Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common, &[entry]).unwrap();
    for at in [checkout.clone(), coord.clone(), b1.clone()] {
        assert_eq!(path(&["common"], &at), common);
        assert_eq!(path(&["main-checkout"], &at), checkout);
        assert_eq!(path(&["coordinator"], &at), coord);
        assert_eq!(path(&["switch-home"], &at), coord);
        assert_eq!(path(&["carry-tree"], &at), coord);
        for role in ["land", "check", "b2", "pages"] {
            assert_eq!(
                path(&["role-tree", role], &at),
                checkout.join(".worktrees").join(role)
            );
        }
    }
    let old = checkout.join(".clones/mine");
    std::fs::create_dir_all(old.join(".git")).unwrap();
    let (out, err, code) = ask(&["common"], &old);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("since the migration"), "{err}");
}

// A name it does not know, a missing or extra word, or a role that is no single path part: exit 2 with the usage; a path in no
// tree: exit 1 with nothing on its output.
#[test]
fn it_refuses_what_it_does_not_know_and_answers_nothing_outside_a_tree() {
    let dir = TempDir::new("gate-layout-refusals");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    std::fs::create_dir_all(root.join("repo/.git")).unwrap();
    let repo = root.join("repo");
    for words in [
        &[][..],
        &["pool-root"][..],
        &["shape"][..],
        &["common", "extra"][..],
        &["role-tree"][..],
        &["role-tree", ""][..],
        &["role-tree", "a/b"][..],
        &["role-tree", ".."][..],
        &["role-tree", "land", "extra"][..],
    ] {
        let (out, err, code) = ask(words, &repo);
        assert_eq!((code, out.as_str()), (2, ""), "{words:?}");
        let usage = err.starts_with("usage: karo-gate layout ");
        assert!(usage, "{words:?}: {err}");
    }
    let nowhere = root.join("nowhere");
    std::fs::create_dir_all(&nowhere).unwrap();
    let (out, err, code) = ask(&["common"], &nowhere);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("no git tree holds"), "{err}");
    // a name it does not know is refused before the tree is looked for
    assert_eq!(ask(&["bogus"], &nowhere).2, 2);
}

// The binary's door: `layout` reaches this command.
#[test]
fn the_layout_arm_reaches_the_command() {
    let r = crate::cli(&["layout".to_owned()]);
    assert_eq!(r.code, 2);
    assert!(
        r.stderr.starts_with("usage: karo-gate layout "),
        "{}",
        r.stderr
    );
    let here = crate::cli(&["layout".to_owned(), "common".to_owned()]);
    assert_eq!(here.code, 0, "{}", here.stderr);
    assert!(here.stdout.ends_with(".git\n"), "{}", here.stdout);
}

// Would catch: `make where` refused, or a word that is no task's id answered.
#[test]
fn kept_is_told_for_a_reader_with_a_task_or_without() {
    let dir = TempDir::new("gate-layout-kept");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    for words in [&["kept"][..], &["kept", "S3"]] {
        let (out, _, code) = ask(words, &root);
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("the tool's program"), "{out}");
    }
    assert_eq!(ask(&["kept", "notes"], &root).2, 2);
}

// The commit a builder's delta is read from (`start.rs`): a held tree's own start, else develop's merge base, over a scratch repository.
// Its readers are `make builder-checks` and `test --reaching`.

use super::super::start::{base_of, of, run};
use super::fakes::{commit, git, held};

// A repository with one commit on `main`, the scratch directory kept alive by the returned guard.
fn repo(name: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let dir = karo_os::tempdir::TempDir::new(name);
    let root = std::fs::canonicalize(dir.path()).unwrap();
    held(&root);
    std::fs::write(root.join("lib.rs"), "fn f() {}\n").unwrap();
    commit(&root, "first");
    (dir, root)
}

#[test]
fn a_held_tree_s_delta_is_read_from_its_own_start_not_develop_s_merge_base() {
    // a tree taken on staging's tip past develop: read against develop's merge base, its own small change would name every file staged
    // since
    let (_dir, root) = repo("490-t43-start");
    let develop = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["branch", "develop"]);
    std::fs::write(root.join("other.rs"), "fn g() {}\n").unwrap();
    commit(&root, "another task's staged work");
    let head = git(&root, &["rev-parse", "HEAD"]);
    // no start recorded: develop's merge base, the other task's commit read as the tree's own
    assert_eq!(of(&root), Some(develop.clone()));
    assert_eq!(base_of(&root), develop);
    assert_eq!(run(&root, &[]).stdout, format!("{develop}\n"));
    let pool = serde_json::json!({"trees": [{"tree": root, "tasks": ["T43"], "start": "staging", "base": head}]});
    let file = root.join(".git").join(karo_text::builder_pool::FILE);
    std::fs::write(file, pool.to_string()).unwrap();
    assert_eq!(of(&root), Some(head.clone()));
    assert_eq!(base_of(&root), head);
    let reply = run(&root, &[]);
    assert_eq!((reply.stdout, reply.code), (format!("{head}\n"), 0));
}

#[test]
fn with_neither_a_start_nor_develop_there_is_no_base() {
    let (_dir, root) = repo("490-t43-none");
    assert_eq!(of(&root), None);
    assert_eq!(base_of(&root), "HEAD");
    assert_eq!(run(&root, &[]).stdout, "\n");
}

#[test]
fn a_word_after_the_step_is_a_usage_error() {
    let reply = crate::rustc::cli(&["base".to_owned(), "--base".to_owned()]);
    assert_eq!(reply.code, 2);
    assert!(
        reply.stderr.contains("usage: karo-gate rust base"),
        "{}",
        reply.stderr
    );
}

// Would catch a base that changed a check since the build that answers was made read as none, a kept build that holds the change not
// believed, and a new file that git does not track left out.
#[test]
fn what_the_change_owes_is_read_from_its_base_and_what_a_build_lacks_from_its_commit() {
    let (_dir, root) = repo("s3748-asks");
    let put = |at: &str| {
        let at = root.join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, "a\n").unwrap();
    };
    let built = git(&root, &["rev-parse", "HEAD"]);
    put("rust/gate/crates/checks/src/checks/pipe_race.rs");
    put("rust/gate/crates/rustc/new.rs");
    commit(&root, "a base that changed a check");
    let base = git(&root, &["rev-parse", "HEAD"]);
    put("zz.bin");
    let asked = |gate: &str, runner: &str| {
        let reply = run(&root, &["--asks", gate, runner].map(str::to_owned));
        assert_eq!(reply.code, 0);
        reply.stdout
    };
    // with no base the change is read from HEAD
    assert_eq!(asked(&built, &base), " asks merges lacks idents scans \n");
    assert_eq!(asked(&base, &built), " asks merges lacks runner \n");
    git(&root, &["branch", "develop", &built]);
    let all = "asks merges signals tooling lacks idents scans runner \n";
    assert_eq!(asked(&built, &built), format!("{built} {all}"));
    // no commit git knows: every check is asked, and each red counts
    assert!(asked("no-such", "no-such").ends_with(" asks every lacks \n"));
}

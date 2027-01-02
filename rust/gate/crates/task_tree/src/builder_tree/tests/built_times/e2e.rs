// The pool's own release and handout on real `git`, whose index holds each file's time: the git in memory (`told`) keeps none, and would
// write a file anew at each `checkout -f` whatever its time.

use karo_gate_core::ci::fixtures::{commit, git, put};

use super::{aged, time};
use crate::builder_tree::built_times::{given_back, note, put_back};
use crate::builder_tree::run;
use crate::world::{develops, env, layout_world, words};

// Would catch a handout after a release that leaves a source newer than the build made of it, though it holds what that build read (as
// `checkout -f` does to a file whose time was put back behind the index), and one that gives a source a time older than a change the
// build has not seen.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn a_tree_parked_and_handed_out_again_keeps_the_times_its_build_read() {
    let (dir, root) = layout_world("built-times-pool");
    commit(&root, "rust/moved.rs", "one\n");
    commit(&root, "rust/same.rs", "one\n");
    develops(&root);
    let was = git(&root, &["rev-parse", "HEAD"]);
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    let asks = |w: &[&str]| assert_eq!(run(&words(w), &root, &e).code, 0);
    asks(&["take", "T01", "9001"]);
    let old = aged(&b1.join("rust/same.rs"), 3600);
    aged(&b1.join("rust/moved.rs"), 3600);
    put(&dir, "cache/repo.b1/debug/libx.rlib", "");
    aged(&dir.join("cache/repo.b1/debug/libx.rlib"), 1800);
    // parked where both sources say something else, and handed out where one is as it was built
    commit(&root, "rust/same.rs", "two\n");
    commit(&root, "rust/moved.rs", "two\n");
    asks(&["release", "T01", "9001"]);
    assert!(time(&b1.join("rust/same.rs")) > old);
    commit(&root, "rust/same.rs", "one\n");
    develops(&root);
    asks(&["take", "T02", "9001"]);
    assert_ne!(git(&b1, &["rev-parse", "HEAD"]), was);
    assert_eq!(time(&b1.join("rust/same.rs")), old);
    assert!(time(&b1.join("rust/moved.rs")) > old);
}

// Would catch a file left looking changed to git once its time is given back: by `put_back` at once, and after `given_back` by the
// `git status` its caller goes on to, without which the next `checkout -f` would write the file anew.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn a_time_given_back_is_in_the_index_at_once_or_from_the_next_status() {
    let (dir, root) = layout_world("built-times-index");
    let cache = dir.join("cache/coordinator");
    put(&cache, "build.log", "");
    commit(&root, "rust/a.rs", "one\n");
    let a = root.join("rust/a.rs");
    let stale = || git(&root, &["diff-files", "--name-only"]);
    let old = aged(&a, 3600);
    git(&root, &["update-index", "--refresh"]);
    note(&root, &cache, "HEAD");
    // the file written again as a checkout writes it, its new time in the index
    let written = || {
        put(&root, "rust/a.rs", "one\n");
        git(&root, &["update-index", "--refresh"]);
    };
    written();
    assert_eq!((put_back(&root, &cache), time(&a)), (1, old));
    assert_eq!(stale(), "");
    written();
    assert_eq!((given_back(&root, &cache), time(&a)), (1, old));
    assert_eq!(stale(), "rust/a.rs");
    git(&root, &["status", "--porcelain"]);
    assert_eq!(stale(), "");
}

// Catches a file put back where what the noted commit held cannot be read, or beside a launcher's stamp that cannot be removed.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
// SLOW: real git, as the file's other tests
#[test]
fn no_time_is_given_back_where_it_could_be_believed_wrongly() {
    use std::os::unix::fs::PermissionsExt as _;
    let (dir, root) = layout_world("built-times-unsure");
    let cache = dir.join("cache/coordinator");
    put(&cache, "build.log", "");
    commit(&root, "rust/a.rs", "one\n");
    let a = root.join("rust/a.rs");
    aged(&a, 3600);
    git(&root, &["update-index", "--refresh"]);
    note(&root, &cache, "HEAD");
    put(&root, "rust/a.rs", "one\n");
    let kept = cache.join("kept");
    put(&kept, ".tools-b1", "");
    let mode = |m| std::fs::set_permissions(&kept, std::fs::Permissions::from_mode(m)).unwrap();
    mode(0o555);
    let given = given_back(&root, &cache);
    mode(0o755);
    assert_eq!(given, 0);
    let file = crate::builder_tree::tree_git_dir(&root)
        .unwrap()
        .join("built-times");
    let text = std::fs::read_to_string(&file).unwrap();
    let (head, rest) = text.split_once('\n').unwrap();
    let since = head.rsplit_once(' ').unwrap().0;
    std::fs::write(&file, format!("{since} {}\n{rest}", "0".repeat(39) + "1")).unwrap();
    assert_eq!(given_back(&root, &cache), 0);
}

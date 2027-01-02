// `make promotion-fix`'s words; the command's own rules are `lane_tier/src/promotion_fix/tests.rs`.

use std::path::Path;
use std::sync::Mutex;

use karo_gate_core::ci::fixtures::{git, held, put};
use karo_gate_land_base::branches::{DEVELOP, STAGING};
use karo_lane::repair_type::WHY_PROMOTION;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool;
use karo_text::layout::Layout;
use serde_json::json;

use crate::asks::tests::repo;
use crate::lane::tests::ask;

#[test]
fn the_verb_with_no_words_says_its_usage_and_an_unreadable_knob_is_said() {
    let dir = repo("lane-promotion-fix");
    let r = ask(&["promotion-fix"], dir.path());
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("make promotion-fix MSG="), "{}", r.stderr);
    karo_os::testkit::knobs::write(dir.path(), "not json\n");
    let r = ask(&["promotion-fix"], dir.path());
    assert_eq!(r.code, 1, "{}", r.stderr);
    assert!(r.stderr.starts_with("promotion-fix: "), "{}", r.stderr);
}

// Would catch the command handed no way to promotion's tree, so that `develop` moves with no library of the commit in the shared cache (S3765).
// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// SLOW: the whole command is run on a repository in memory, the pool bringing promotion's tree
#[test]
fn promotion_s_own_tree_is_brought_to_the_commit_and_filled_before_develop_moves() {
    // the clone stands a folder down, for its trees are made beside it
    let dir = TempDir::new("lane-promotion-fix-fill");
    let root = &dir.join("clone");
    std::fs::create_dir(root).unwrap();
    held(root, &["-b", "main"]);
    for (name, value) in [("user.email", "t@t"), ("user.name", "t")] {
        git(root, &["config", name, value]);
    }
    put(root, "w.rs", "red\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the start"]);
    let common = root.join(".git");
    for name in [*DEVELOP, *STAGING, "refs/remotes/origin/main"] {
        git(root, &["update-ref", name, "main"]);
    }
    let layout = Layout::from_common(&common);
    let (tree, own) = (
        layout.role_tree("b1"),
        layout.role_tree(builder_pool::CHECK),
    );
    let at = tree.to_string_lossy();
    git(root, &["worktree", "add", "-q", "--detach", &at, "main"]);
    put(&tree, "w.rs", "mended\n");
    let entry = json!({"utc": "2026-12-30T21:00:00Z", "repair": "r9", "feature": "main", "tasks": [], "kind": "integrate",
                       "ejected": [], "batch": "check-7", "why": WHY_PROMOTION, "units": [], "attempt": ""});
    put(&common, "karo-lane/repairs.jsonl", &format!("{entry}\n"));
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "main".to_owned(),
        tasks: vec!["r9".to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common, &[held]).unwrap();
    let brief =
        json!({"event": "brief", "tree": tree, "detail": "main r9", "kind": "fix", "repair": "r9"});
    put(&common, "builder-pool.log", &format!("{brief}\n"));
    let before = git(root, &["rev-parse", *DEVELOP]);
    let fills = Mutex::new(Vec::new());
    let make = |at: &Path, target: &str, _: &Path| {
        if target == "rust-fill" {
            let said = |dir: &Path, name: &str| git(dir, &["rev-parse", name]);
            let fill = (at.to_path_buf(), said(at, "HEAD"), said(at, *DEVELOP));
            fills.lock().unwrap().push(fill);
        }
        0
    };
    let env = |name: &str| (name == "MSG").then(|| "the red mended".to_owned());
    let r = super::with(&common, &tree, &env, (&make, &|_| ()));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let to = git(root, &["rev-parse", *DEVELOP]);
    assert_eq!(fills.into_inner().unwrap(), [(own, to, before)]);
}

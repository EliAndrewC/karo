// The tests on real git: the repository in memory signs nothing and runs no hook.

use super::super::on_git;
use super::*;

#[test]
fn a_lost_swap_whose_merge_does_not_start_puts_the_work_back_on_its_head() {
    on_git();
    let (_dir, root, tree, _staging, main) = main_world("integrate-back-merge", true);
    resolved(&tree);
    // a merge refused before it starts, nothing left unmerged: git's own check of the merged commit's signature
    let (said, other) = back(&tree, &root, |_, root| {
        git(root, &["config", "merge.verifySignatures", "true"]);
    });
    has(&said.stderr, "did not start: ");
    has(&said.stderr, "does not have a GPG signature");
    // the resolution back uncommitted, nothing of the merge in progress
    has(&git(&tree, &["status", "--porcelain"]), "rust/lib.rs");
    let merging = git(&tree, &["rev-parse", "--git-path", "MERGE_HEAD"]);
    assert!(!tree.join(merging).exists());
    // the cause gone, the next run carries it onto the tip that stands
    git(&root, &["config", "--unset", "merge.verifySignatures"]);
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let ps = parents(&root, &tip(&root));
    assert_eq!(ps, [other, main]);
    answered(&root, "r1");
}

// Would catch a repair's code reaching `staging` as its builder left it, which the promotion's format check would then refuse: no other
// step formats it. The stand-in hook writes what it staged, as the real one does.
// Asserts RUST_FORMATTED_ON_COMMIT.once_at_commit.
#[test]
fn a_repair_s_commit_holds_what_the_formatting_hook_staged() {
    on_git();
    let (_dir, root, tree, _staging, main) = main_world("integrate-formatted", true);
    resolved(&tree);
    let hook = tree.join("scripts/git-hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    let script = "#!/bin/sh\necho '// formatted' >> rust/lib.rs\ngit add rust/lib.rs\n";
    karo_gate_core::write_executable(&hook, script);
    git(&root, &["config", "core.hooksPath", "scripts/git-hooks"]);
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(parents(&root, &tip(&root))[1], main);
    let text = git(&root, &["show", &format!("{STAGING}:rust/lib.rs")]);
    assert!(text.ends_with("// formatted"), "{text}");
}

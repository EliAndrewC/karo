// The test on real git: `git hook run` starts the hook, whose own `git add` is in the commit, and the repository in memory runs no hook.

use super::super::on_git;
use super::*;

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

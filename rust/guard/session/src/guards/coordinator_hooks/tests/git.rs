// Git in the coordinator's tree: a git write, and a patch diffed then applied, are judged by the files they name, and a merge or
// a cherry-pick there is the hand carry it is.

use super::{bash, bash_at, edit, pool_tree, put, refused, world};

// A git write of a held file in the clone is judged by the files it names - `checkout <rev> -- <paths>`, `checkout -- <path>`,
// `restore`, `apply`'s patch - and `stash pop`, whose files the hook cannot read, as a write of the clone; what it writes outside
// every rule, the index alone or a pool tree passes.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.git_writes.
#[test]
fn a_git_write_of_a_held_file_is_judged_by_the_paths_it_names() {
    let (dir, clone) = world("git-paths");
    let base = dir.path().canonicalize().unwrap();
    let taken = "git checkout staging -- specs/open/features/464-develop-to-main-tier/tasks.md specs/open/features/464-develop-to-main-tier/plan.md";
    assert!(refused(
        &bash(&clone, taken),
        "BLOCKED: specs/open/features/464-develop-to-main-tier/plan.md"
    ));
    let discard = "git checkout -- rust/gate/crates/task/src/builder_brief.rs 2>/dev/null";
    assert!(refused(
        &bash(&clone, discard),
        "BLOCKED: rust/gate/crates/task/src/builder_brief.rs"
    ));
    let named = format!("git -C {} restore scripts/x.sh", clone.display());
    assert!(refused(
        &bash_at(&clone, &base, &named, 0.0),
        "BLOCKED: scripts/x.sh"
    ));
    assert!(refused(
        &bash(&clone, "git checkout --theirs rust/guard/src/lib.rs"),
        "rust/guard/src/lib.rs"
    ));
    assert!(refused(&bash(&clone, "git checkout -- ."), "BLOCKED: . - "));
    assert!(refused(
        &bash(&clone, "git restore --source=HEAD~1 rust"),
        "BLOCKED: rust - "
    ));
    assert!(refused(&bash(&clone, "git stash pop"), "BLOCKED: . - "));
    assert!(refused(
        &bash(&clone, "git checkout HEAD -- specs"),
        "BLOCKED: specs - a spec or plan"
    ));
    put(&clone.join("dev/x.md"), "x\n");
    put(
        &base.join("held.patch"),
        "--- a/scripts/x.sh\n+++ b/scripts/x.sh\n@@ -1 +1 @@\n-x\n+y\n",
    );
    let apply = format!("git apply {}", base.join("held.patch").display());
    assert!(refused(&bash(&clone, &apply), "BLOCKED: scripts/x.sh"));
    // a patch the same command writes, then applies, does not exist yet at PreToolUse, so it is read by the files its diff names;
    // a patch the hook cannot read is a write of the clone
    let fresh = format!(
        "git diff -- specs/open/features/462-efficiency-backlog/plan.md > {p}; git apply --3way {p}",
        p = base.join("t572-specs.patch").display()
    );
    assert!(refused(
        &bash(&clone, &fresh),
        "BLOCKED: specs/open/features/462-efficiency-backlog/plan.md"
    ));
    let unread = format!("git apply {}", base.join("gone.patch").display());
    assert!(refused(&bash(&clone, &unread), "BLOCKED: . - "));
    // a sole checkout operand on disk is the path it discards to
    put(&clone.join("scripts/x.sh"), "x\n");
    assert!(refused(
        &bash(&clone, "git checkout scripts/x.sh"),
        "BLOCKED: scripts/x.sh"
    ));
    // the escape passes it, as any held write's
    assert!(bash(
        &clone,
        &format!("COORDINATOR_EDIT_OK=\"a hand repair\" {apply}")
    )
    .is_empty());
    // outside every rule: a write of tasks.md, the index alone, a check, a pool tree, a read
    put(
        &base.join("free.patch"),
        "--- a/.tooling/logs/guard-messages.tsv\n+++ b/.tooling/logs/guard-messages.tsv\n",
    );
    // a patch of a file outside the kept files is a write of it, as an edit is
    assert!(refused(
        &bash(
            &clone,
            &format!("git apply {}", base.join("free.patch").display())
        ),
        "BLOCKED: .tooling/logs/guard-messages.tsv - "
    ));
    for free in [
        format!("git apply --check {}", base.join("held.patch").display()),
        format!("git apply --cached {}", base.join("held.patch").display()),
        "git checkout -- .tooling/logs/guard-messages.tsv".to_owned(),
        "git checkout staging -- specs/open/features/464-develop-to-main-tier/tasks.md".to_owned(),
        "git restore --staged rust/guard/src/lib.rs".to_owned(),
        "git stash list".to_owned(),
        format!(
            "git -C {}-t1 checkout -- rust/guard/src/lib.rs",
            clone.display()
        ),
        "git log -- rust/guard/src/lib.rs".to_owned(),
        "git checkout HEAD -- dev".to_owned(),
        format!("git -C {}-t1 checkout -- rust", clone.display()),
    ] {
        assert!(bash(&clone, &free).is_empty(), "{free}");
    }
}

// A patch the same command writes by a lone `git diff -- <files> > p` is read by those files: a pool tree's held plan.md diffed
// into the clone is refused, any other file the coordinator does not keep is refused by its own name, and what the diff's paths
// cannot vouch for stays a write of the clone.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.git_writes.
#[test]
fn a_diff_then_apply_in_one_command_is_judged_by_the_diffs_files() {
    let (dir, clone) = world("git-diffed");
    let base = dir.path().canonicalize().unwrap();
    let t1 = pool_tree(&dir).display().to_string();
    for f in [
        "specs/open/features/462-efficiency-backlog/plan.md",
        ".tooling/logs/guard-messages.tsv",
    ] {
        put(&pool_tree(&dir).join(f), "x\n");
    }
    let p = base.join("t572-specs.patch").display().to_string();
    let held_diff = format!(
        "git -C {t1} diff -- specs/open/features/462-efficiency-backlog/plan.md specs/open/features/462-efficiency-backlog/tasks.md > {p}; \
         wc -l {p}; git apply --3way {p} 2>&1 | tail -3"
    );
    assert!(refused(
        &bash(&clone, &held_diff),
        "BLOCKED: specs/open/features/462-efficiency-backlog/plan.md"
    ));
    // an apply from a subdirectory writes the patch's names from the repository's top, as git does
    let sub_apply = format!(
        "git -C {t1} diff -- specs/open/features/462-efficiency-backlog/plan.md > {p}; cd specs && git apply {p}"
    );
    assert!(refused(
        &bash(&clone, &sub_apply),
        "BLOCKED: specs/open/features/462-efficiency-backlog/plan.md"
    ));
    let free_diff = format!(
        "git diff -- .tooling/logs/guard-messages.tsv > {p}; git checkout -- .tooling/logs/guard-messages.tsv; cd {c} && git apply {p}",
        c = clone.display()
    );
    // .tooling/logs/guard-messages.tsv is no kept file, and the refusal names it, as the diff does, not the clone
    assert!(refused(
        &bash_at(&clone, &pool_tree(&dir), &free_diff, 1000.0),
        "BLOCKED: .tooling/logs/guard-messages.tsv - "
    ));
    // a directory, an appended patch, another strip, no paths, a moved prefix
    let gm = ".tooling/logs/guard-messages.tsv";
    for whole in [
        format!("git -C {t1} diff -- .tooling > {p}; git apply {p}"),
        format!("git -C {t1} diff -- {gm} >> {p}; git apply {p}"),
        format!("git -C {t1} diff -- {gm} > {p}; git apply -p2 {p}"),
        format!("git -C {t1} diff > {p}; git apply {p}"),
        format!("git -C {t1} diff --no-prefix -- {gm} > {p}; git apply {p}"),
        // braces the shell expands to the held plan.md; a root the apply moves
        format!("git -C {t1} diff -- specs/open/features/462-efficiency-backlog/{{plan,tasks}}.md > {p}; git apply {p}"),
        format!("git -C {t1} diff -- plan.md > {p}; git apply --directory=specs/open/features/462-efficiency-backlog {p}"),
    ] {
        assert!(refused(&bash(&clone, &whole), "BLOCKED: . - "), "{whole}");
    }
}

// Rule `COORDINATOR_ONLY_ORCHESTRATES.carries` reads `git merge <rev>` and `git cherry-pick <rev>` in the clone as the hand carry
// they are, asking `CARRY_HERE_OK` as of `make carry`; a merge's or pick's own `--abort`, `--continue` or `--quit`, one in a pool
// tree and `merge-base` carry nothing.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.carries.
#[test]
fn a_git_merge_or_cherry_pick_in_the_clone_is_a_carry() {
    let (dir, clone) = world("git-carry");
    let tree = pool_tree(&dir);
    let merge = bash(
        &clone,
        "git merge --no-edit task/461-T1 > .git/merge-task.log 2>&1",
    );
    assert!(refused(
        &merge,
        "BLOCKED: git merge in the coordinating session's clone"
    ));
    assert!(refused(
        &merge,
        "CARRY_HERE_OK=\"<why: 2+ words, 8+ characters>\" git merge"
    ));
    assert!(refused(&merge, "scripts/sync-with-main.sh sync-in"));
    let pick = format!("git -C {} cherry-pick -n 76e0e224f6", clone.display());
    assert!(refused(
        &bash_at(&clone, &tree, &pick, 0.0),
        "BLOCKED: git cherry-pick"
    ));
    assert!(refused(
        &bash(&clone, "c=abc; git merge --no-edit $c"),
        "BLOCKED: git merge"
    ));
    // the edit's reason does not carry; the carry's does
    let edit_only = "COORDINATOR_EDIT_OK=\"merging the task\" git merge --no-edit task/461-T1";
    assert!(refused(&bash(&clone, edit_only), "BLOCKED: git merge"));
    assert!(bash(
        &clone,
        "CARRY_HERE_OK=\"the bypass the GM gave\" git merge --no-edit task/461-T1"
    )
    .is_empty());
    for free in [
        "git merge --abort".to_owned(),
        "git cherry-pick --continue".to_owned(),
        "git cherry-pick --quit".to_owned(),
        "git merge-base HEAD staging".to_owned(),
        format!(
            "git -C {} merge -q --no-edit -m \"a b\" staging",
            tree.display()
        ),
        "grep -n merge Makefile".to_owned(),
    ] {
        assert!(bash(&clone, &free).is_empty(), "{free}");
    }
}

// A PROJECT'S FIRST TASK, from `make project-add` to its builder at work, in a scratch container with git itself: a tools' tree, a kept build
// of it, a shared folder and the project's repository. Nothing is made between by the test but what a filing makes, the task's file on
// `develop` and `staging`. It stands on the real git, in an `e2e` module, since the steps between the commands are what it is for: the pool
// that `make project-add` makes is read by the pick, the brief and the runner, each of which has its own tests on values.
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few

use std::path::Path;

use karo_gate_core::write_executable;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool;

use super::super::super::{next, pick, DISPATCHED};
use super::super::{git, set, BY, PROGRAM, RUN_DISPATCH};
use crate::dispatch::builder::FIELD;

const NOW: &str = "2026-12-31T20:00:00Z";
const TASK: &str = "---\nid: S1\ntitle: the bread is counted\ndescription: a count of the bread.\ntype: Shop\nkind: local/tooling\nrule: none: a shop\n---\n\n### S1 (a count)\n\n- **Approach**: count it.\n";

fn put(root: &Path, file: &str, text: &str) {
    let at = root.join(file);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// Catches a project added whose first task waits for a step by hand: a pool with no tree that offers none, no coordinator's tree to pick
// from, or a builder's tree without the agent file it is started by (S3351).
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_project_just_added_has_its_first_task_picked_and_its_builder_started() {
    let dir = TempDir::new("first-task");
    let top = dir.path().canonicalize().unwrap();
    let (tools, kept, folder) = (top.join("tools"), top.join("kept"), top.join("shared/shop"));
    let at = top.display();
    let list = format!("shared = \"{at}/shared\"\nfactory = \"tools\"\nother = \"shop\"\n[projects.tools]\npath = \"{at}/tools\"\nfolder = \"tools\"\n[projects.shop]\npath = \"{at}/shop\"\nfolder = \"shop\"\n");
    put(&tools, ".settings/project/projects.toml", &list);
    for file in [
        ".claude/agents/builder.md",
        "docs/instructions/builder/common.md",
    ] {
        put(&kept.join("good/source"), file, "the tools'\n");
    }
    put(&folder, "bread.py", "x = 1\n");
    git(&folder, &["init", "-q", "-b", "main"]);
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "the shop"]);
    let added =
        karo_gate_task::project_add::cli(&["shop".to_owned()], &tools, &["ln"], Some(&kept));
    assert_eq!((added.code, added.stderr.as_str()), (0, ""));
    // its first task is filed
    let common = folder.join(".git");
    let home = karo_text::layout::Layout::from_common(&common).coordinator();
    put(&home, "specs/open/standalone-tasks/S1.md", TASK);
    git(&home, &["add", "-A"]);
    git(&home, &["commit", "-q", "-m", "S1 filed"]);
    for branch in ["develop", "staging"] {
        git(
            &home,
            &["update-ref", &format!("refs/heads/{branch}"), "HEAD"],
        );
    }
    set(&home, RUN_DISPATCH, "runner", BY).unwrap();
    // picked, and briefed by the runner's own command into the pool's first tree
    let (name, cmd) = pick(&common, &[], false).expect("the first task is picked");
    assert_eq!(name, "standalone S1");
    assert!(cmd.contains("builder-brief"), "{cmd}");
    let words = ["S1", "standalone", "fix"].map(str::to_owned);
    // the tests' own environment: the live one starts programs beside it from the running one, here this test again
    let world = karo_gate_task_tree::world::env(&top);
    let brief = karo_gate_task_brief::builder_brief::hinted(&words, &home, &world, "", false);
    assert_eq!(brief.code, 0, "{}", brief.stderr);
    let block = top.join("block");
    std::fs::write(&block, &brief.stdout).unwrap();
    let claude = top.join("claude");
    write_executable(
        &claude,
        "#!/bin/sh\ncat .claude/agents/builder.md docs/instructions/builder/common.md\n",
    );
    let program = claude.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let made = next(
        &common,
        &env,
        NOW,
        Some((name, format!("cat {}", block.display()))),
    );
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["move"], DISPATCHED, "{made:?}");
    let first = folder.join(".worktrees/b1");
    assert_eq!(made[0][FIELD], first.to_string_lossy().as_ref());
    let held = builder_pool::read(&common);
    assert_eq!(
        (held.len(), held[0].holder()),
        (1, "standalone S1".to_owned())
    );
    let out = made[0]["agent_log"].as_str().unwrap().to_owned();
    let read = || std::fs::read_to_string(&out).unwrap_or_default();
    let every = std::time::Duration::from_millis(1);
    karo_base::poll::until(karo_base::poll::HUNG, every, || read().lines().count() == 2);
    assert_eq!(read(), "the tools'\nthe tools'\n");
}

// The links of what the tools gained after a project was made ready, with git itself.

use super::super::ready;
use super::super::tests::{commit, project, put, show, NOW};
use super::{fed, git, linked_since};

const LATER: &str = ".claude/agents/analysis-read.md";

// Catches an agent file the tools gained left unlinked on either branch, work on `staging` lost or carried to `develop` with the links, a
// project's own file of that name replaced, a tree at work touched, and a second call that commits again.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn what_the_tools_gained_since_is_linked_on_both_branches() {
    let (_dir, folder, tools) = project("links-later");
    put(&tools, &format!("good/source/{LATER}"), "the tools'\n");
    assert_eq!(linked_since(&folder, &tools), Ok(0), "not ready yet");
    std::fs::remove_file(tools.join("good/source").join(LATER)).unwrap();
    ready(&folder, &tools, NOW).unwrap();
    let tip = |b: &str| git(&folder, &["rev-parse", b]).unwrap();
    let first = tip("develop");
    assert_eq!(linked_since(&folder, &tools), Ok(0));
    // `staging` ahead of `develop`, with an agent of its own by a name the tools gain too
    let own = ".claude/agents/cook.md";
    git(&folder, &["checkout", "-q", "staging"]).unwrap();
    commit(&folder, own, "theirs\n");
    git(&folder, &["checkout", "-q", "--detach"]).unwrap();
    for file in [LATER, own] {
        put(&tools, &format!("good/source/{file}"), "the tools'\n");
    }
    let said = ready(&folder, &tools, NOW).unwrap();
    assert!(said.contains("; 1 agent files and instructions"), "{said}");
    let link = tools.join("good/source").join(LATER).display().to_string();
    for branch in ["develop", "staging"] {
        assert_eq!(show(&folder, &format!("{branch}:{LATER}")), link);
    }
    assert_eq!(show(&folder, &format!("staging:{own}")), "theirs");
    assert_eq!(show(&folder, &format!("develop:{own}")), "");
    assert_eq!(tip("develop^"), first);
    assert_eq!(tip("staging^2"), tip("develop"));
    assert_eq!(git(&folder, &["status", "--porcelain"]).unwrap(), "");
    // the tree the runner starts a reviewer in
    let home = folder.join(".worktrees/coordinator");
    assert!(home.join(LATER).is_file());
    let now = [tip("develop"), tip("staging")];
    assert_eq!(linked_since(&folder, &tools), Ok(0));
    assert_eq!([tip("develop"), tip("staging")], now);
}

// Catches a link left whose file the tools lost, which a check of the project's own files then fails on; one dropped that is no link of ours, or
// a file of the project's own at its place on the other branch; and a step back of the running build that does not lay it again.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_link_whose_file_the_tools_lost_is_dropped_and_laid_again_on_a_step_back() {
    let (_dir, folder, tools) = project("links-lost");
    let gone = ".claude/agents/fix-reader.md";
    for file in [LATER, gone] {
        put(&tools, &format!("good/source/{file}"), "the tools'\n");
    }
    ready(&folder, &tools, NOW).unwrap();
    let source = tools.join("good/source");
    // on `staging` the project has put a file of its own where a link stood, and has a dead link of its own
    git(&folder, &["checkout", "-q", "staging"]).unwrap();
    std::fs::remove_file(folder.join(LATER)).unwrap();
    let own = ".claude/agents/own.md";
    std::os::unix::fs::symlink("/nowhere", folder.join(own)).unwrap();
    commit(&folder, LATER, "theirs\n");
    git(&folder, &["checkout", "-q", "--detach"]).unwrap();
    for file in [LATER, gone] {
        std::fs::remove_file(source.join(file)).unwrap();
    }
    assert_eq!(linked_since(&folder, &tools), Ok(2));
    let at = |branch: &str, file: &str| show(&folder, &format!("{branch}:{file}"));
    assert_eq!([at("develop", LATER), at("develop", gone)], ["", ""]);
    let left = [LATER, gone, own].map(|f| at("staging", f));
    assert_eq!(left, ["theirs", "", "/nowhere"]);
    let home = folder.join(".worktrees/coordinator");
    assert!(home.join(gone).symlink_metadata().is_err());
    assert_eq!(linked_since(&folder, &tools), Ok(0));
    put(&tools, &format!("good/source/{gone}"), "the tools'\n");
    assert_eq!(linked_since(&folder, &tools), Ok(1));
    assert!(at("staging", gone).ends_with(gone) && home.join(gone).is_file());
}

// Catches one branch moved without the other, and a link laid where `staging` lacks work of `develop`, which would read as merged there.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn links_that_cannot_be_laid_move_neither_branch_and_say_why() {
    let (_dir, folder, tools) = project("links-refused");
    ready(&folder, &tools, NOW).unwrap();
    let tip = |b: &str| git(&folder, &["rev-parse", b]).unwrap();
    let set = |b: &str, to: &str| {
        git(&folder, &["update-ref", &format!("refs/heads/{b}"), to]).unwrap();
    };
    let why = linked_since(&folder, &tools.join("nowhere")).unwrap_err();
    assert!(why.contains("nowhere/good/source"), "{why}");
    put(&tools, &format!("good/source/{LATER}"), "the tools'\n");
    let (both, main) = (tip("develop"), tip("main"));
    set("staging", &main);
    let why = linked_since(&folder, &tools).unwrap_err();
    assert!(why.contains("does not hold"), "{why}");
    assert_eq!((tip("develop"), tip("staging")), (both.clone(), main));
    // and once it does, the next call goes on from there
    set("staging", &both);
    assert_eq!(linked_since(&folder, &tools), Ok(1));
    assert!(tip("develop") == tip("staging") && tip("develop") != both);
    // a file where the folder of the links would stand
    git(&folder, &["rm", "-rq", ".claude"]).unwrap();
    commit(&folder, ".claude", "a file\n");
    let filed = tip("HEAD");
    set("staging", &filed);
    set("develop", &filed);
    let why = linked_since(&folder, &tools).unwrap_err();
    assert!(why.starts_with("git update-index"), "{why}");
    assert_eq!((tip("develop"), tip("staging")), (filed.clone(), filed));
    git(&folder, &["update-ref", "-d", "refs/heads/staging"]).unwrap();
    assert_eq!(linked_since(&folder, &tools), Ok(0));
    let none = karo_gate_task_base::with_git("/nowhere/git", || fed(&folder, None, &["x"], b""));
    assert!(none.unwrap_err().starts_with("git x: "));
}

// Catches a reviewer that the runner starts in the coordinator's tree left without its agent file, and a session's work there moved off.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_coordinators_tree_with_work_in_it_is_left_and_takes_the_links_once_it_has_none() {
    let (_dir, folder, tools) = project("links-held");
    ready(&folder, &tools, NOW).unwrap();
    put(&tools, &format!("good/source/{LATER}"), "the tools'\n");
    let home = folder.join(".worktrees/coordinator");
    let first = git(&home, &["rev-parse", "HEAD"]).unwrap();
    let refused = || {
        let why = linked_since(&folder, &tools).unwrap_err();
        assert!(why.contains("holds work of its own"), "{why}");
        assert!(!home.join(LATER).exists());
    };
    put(&home, "draft.md", "a draft\n");
    refused();
    assert!(show(&folder, &format!("develop:{LATER}")).ends_with(LATER));
    // and with the draft committed there
    commit(&home, "draft.md", "a draft\n");
    refused();
    git(&home, &["checkout", "-q", "--detach", &first]).unwrap();
    assert_eq!(linked_since(&folder, &tools), Ok(0));
    assert!(home.join(LATER).is_file());
}

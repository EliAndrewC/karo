// Which session and which tree the rules hold: the coordinator's tree of the develop branch layout, a registry with no builder's
// tree in it, a tree with no `.git` of its own, and a session the lane's runner started.

use serde_json::json;

use super::{
    ask, bash, edit, event, judge, layout_world, permit, refused, world, Session, TempDir,
    PERMIT_FILE,
};

// Asserts COORDINATOR_ONLY_ORCHESTRATES.main_session_alone.
#[test]
fn the_session_resolves_to_the_coordinators_tree_and_is_held_there() {
    let (_dir, checkout, coord) = layout_world("held", true);
    // the session resolves to the registry's coordinator tree (Session's resolver), so the guard judges there
    let session = Session::with_env(&json!({"session_id": "s1", "cwd": coord}), |_| None);
    assert_eq!(session.clone_dir(), Some(coord.as_path()));
    let input = json!({"file_path": coord.join("rust/guard/src/lib.rs"), "old_string": "x", "new_string": "y"});
    let e = event("Edit", &input, &coord);
    karo_os::log::quiet();
    let got = judge(&e, &session, session.clone_dir(), 1000.0);
    assert!(refused(&got, "BLOCKED: rust/guard/src/lib.rs"));
    assert!(refused(
        &edit(&coord, "specs/open/features/463-x/spec.md"),
        "BLOCKED: specs/open/features/463-x/spec.md"
    ));
    assert!(edit(&coord, "specs/open/features/463-x/tasks.md").is_empty());
    // a builder's tree and the main checkout are no file of the coordinator's tree
    for other in [
        checkout.join(".worktrees/b1/rust/guard/src/lib.rs"),
        checkout.join("rust/guard/src/lib.rs"),
    ] {
        let input = json!({"file_path": other, "old_string": "x", "new_string": "y"});
        let got = ask(&event("Edit", &input, &coord), &coord, 1000.0);
        assert_eq!(got, Vec::new(), "{other:?}");
    }
    // the permit is kept in the common directory, never under the tree's `.git` file
    assert!(bash(&coord, "COORDINATOR_EDIT_OK=\"the layout case\" true").is_empty());
    assert!(checkout.join(".git").join(PERMIT_FILE).is_file());
    assert_eq!(permit(&coord, 1001.0).as_deref(), Some("the layout case"));
    assert!(edit(&coord, "rust/guard/src/lib.rs").is_empty());
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.pool_required.
#[test]
fn a_registry_holding_only_the_coordinators_tree_is_no_pool() {
    // the coordinator's own entry is no builder to hand the work to (the rule a clone with no pool passes by)
    let (_dir, _checkout, coord) = layout_world("alone", false);
    assert!(edit(&coord, "rust/guard/src/lib.rs").is_empty());
    assert!(bash(&coord, "echo y > rust/guard/src/lib.rs").is_empty());
}

// A coordinator's tree with no `.git` of its own is never resolved upward: it gets its `<clone>/.git`, which holds nothing.
#[test]
fn a_tree_with_no_git_of_its_own_is_its_own_dot_git() {
    let d = TempDir::new("coordinator-common-of");
    let bare = d.path().join("no-git");
    std::fs::create_dir_all(&bare).unwrap();
    assert_eq!(super::super::common_of(&bare), bare.join(".git"));
}

// A session the lane's runner started (its environment marker, `karo_lane_facts::agent`) is no coordinator, as a subagent is
// not: its edit of code and its hand carry pass, where the main session's are refused.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.main_session_alone.
#[test]
fn a_session_the_lane_s_runner_started_is_not_the_coordinator() {
    let (_dir, clone) = world("runner-agent");
    assert!(refused(&edit(&clone, "rust/guard/src/lib.rs"), "BLOCKED"));
    karo_text::env::set(karo_lane_facts::agent::ENV, "468-1");
    let (code, carry) = (
        edit(&clone, "rust/guard/src/lib.rs"),
        bash(&clone, "make carry FROM=/x"),
    );
    karo_text::env::unset(karo_lane_facts::agent::ENV);
    assert!(code.is_empty(), "{code:?}");
    assert!(carry.is_empty(), "{carry:?}");
    // nor is a child session (`claude -p --agent builder`), which carries no runner's marker
    let builder = karo_lane_facts::agent::testkit::hook(true);
    let child = edit(&clone, "rust/guard/src/lib.rs");
    drop(builder);
    assert!(child.is_empty(), "{child:?}");
    // the main session, whose hooks carry the same variable, is judged as ever
    let main = karo_lane_facts::agent::testkit::hook(false);
    let held = edit(&clone, "rust/guard/src/lib.rs");
    drop(main);
    assert!(!held.is_empty());
}

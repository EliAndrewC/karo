// Which tree a hold is of: the one its bundle was built from, no other worktree, and none once the tree is handed on.

use std::path::Path;

use serde_json::{json, Value};

use super::super::{
    dispatched_tree, hold, launched, owes_restore, purge, refusal, restore, snapshot, tree_key,
};
use super::{clone_at, dir, feature, running, PLAN};

// A hold is the tree's it was taken in: a clone's worktrees share its check state, so a hold that reached them all would be snapshotted,
// written back and refused on a worktree's own plan. A hold that recorded no root reaches every tree.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_hold_is_written_back_and_refused_in_its_own_tree_alone() {
    let clone = clone_at("tree-clone");
    let other = clone_at("tree-other");
    let budget = "8. **The budget.** One landing.";
    let ours = format!("# plan\n\n## T01 the bath\n\nheld body of the section stands here\n\n{budget}\n\n## T02 other\n\nother text\n\n{budget}\n");
    let theirs = ours.replace("held body", "the other tree's body");
    for (root, plan) in [(&clone, &ours), (&other, &theirs)] {
        std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
        std::fs::write(root.join("specs/open/features/900-a/plan.md"), plan).unwrap();
    }
    let read = |root: &Path| {
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap()
    };
    let mut rooted = running("T01", &[], 900.0);
    rooted["root"] = json!(clone.to_string_lossy());
    let legacy = running("T01", &[], 900.0);
    // the snapshot: none in the other tree, one in the clone
    let mut state = json!({"plan_holds": {"h": rooted}});
    snapshot(&mut state, Some(&other), 1000.0);
    let none_there = state.get("plan_snaps").is_none();
    assert!(none_there, "{state}");
    snapshot(&mut state, Some(&clone), 1000.0);
    let taken = state["plan_snaps"][tree_key(&clone)]["h"][0]
        .as_str()
        .unwrap_or("")
        .contains("held body");
    assert!(taken, "{state}");
    // the write-back: the clone's snapshot under no id is not written over the other tree's plan, and is in the clone
    let mut cross = state.clone();
    let said = restore(&mut cross, Some(&other), "");
    let there = read(&other);
    assert!(said.is_empty() && there == theirs, "{said}");
    std::fs::write(
        clone.join("specs/open/features/900-a/plan.md"),
        ours.replace("held body", "CHANGED body"),
    )
    .unwrap();
    let said = restore(&mut state, Some(&clone), "");
    let restored = said.contains("the held text is written back") && read(&clone) == ours;
    assert!(restored, "{said}");
    // a hold with no root: snapshotted and written back in the other tree
    let mut old = json!({"plan_holds": {"h": legacy}});
    snapshot(&mut old, Some(&other), 1000.0);
    std::fs::write(
        other.join("specs/open/features/900-a/plan.md"),
        theirs.replace("the other", "CHANGED other"),
    )
    .unwrap();
    let said = restore(&mut old, Some(&other), "l");
    let restored = said.contains("the held text is written back") && read(&other) == theirs;
    assert!(restored, "{said}");
    // the refusal judges the plan of the hold's tree: the other tree's own plan is not held, the clone's is from any tree
    let rooted_state = json!({"plan_holds": {"h": state["plan_holds"]["h"].clone()}});
    let edit = |root: &Path, old: &str| json!({"file_path": root.join("specs/open/features/900-a/plan.md"), "old_string": old});
    let own = refusal(
        &rooted_state,
        Some(&other),
        "Edit",
        &edit(&other, "the other tree's body"),
        1000.0,
    );
    let held = refusal(
        &rooted_state,
        Some(&other),
        "Edit",
        &edit(&clone, "held body"),
        1000.0,
    );
    let today = refusal(
        &old,
        Some(&other),
        "Edit",
        &edit(&other, "the other tree's body"),
        1000.0,
    );
    let judged = own.is_empty() && !held.is_empty() && !today.is_empty();
    assert!(judged, "{own} | {held} | {today}");
    // a shell write in the clone: a held heading refuses it and shared text passes, the write-back behind it; one from another tree
    // the clone's hold does not judge - by a relative path it writes that tree's own plan
    let shared = json!({"command": format!("printf '%s\\n' '{budget}' | tee -a specs/open/features/900-a/plan.md")});
    let heading =
        json!({"command": "sed -i '/## T01 the bath/a x' specs/open/features/900-a/plan.md"});
    let shell = |root: &Path, ti: &Value| refusal(&rooted_state, Some(root), "Bash", ti, 1000.0);
    let (here_heading, here_shared) = (shell(&clone, &heading), shell(&clone, &shared));
    let (there_heading, there_shared) = (shell(&other, &heading), shell(&other, &shared));
    let in_clone = !here_heading.is_empty() && here_shared.is_empty();
    assert!(in_clone, "{here_heading} | {here_shared}");
    let in_other = there_heading.is_empty() && there_shared.is_empty();
    assert!(in_other, "{there_heading} | {there_shared}");
}

// A hold is the tree's its bundle was built from: a builder's dispatch runs with the session's clone as its cwd while its bundle is built
// from its worktree's plan, so a hold of the clone would blame a call there for changing the worktree's reviewed section and write the
// clone's plan back. A bundle naming no tree keeps the call's.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_hold_is_the_tree_its_bundle_was_built_from() {
    let clone = clone_at("built-clone");
    let tree = clone_at("built-tree");
    let ours = PLAN.to_owned();
    let theirs = PLAN.replace("held body", "the worktree's body");
    for (root, plan) in [(&clone, &ours), (&tree, &theirs)] {
        std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
        std::fs::write(root.join("specs/open/features/900-a/plan.md"), plan).unwrap();
    }
    let d = dir("built-bundle");
    let bundle = d.join("plan-900-a-T01");
    std::fs::create_dir_all(&bundle).unwrap();
    let prompt = format!("Read {}/MANIFEST.md", bundle.display());
    let manifest = |text: &str| std::fs::write(bundle.join("MANIFEST.md"), text).unwrap();
    // no MANIFEST, or one naming no tree: the call's tree
    let mut state = json!({});
    hold(&mut state, "a", &prompt, 990.0, Some(&clone));
    manifest("# Plan review bundle\n\nno tree named\n");
    hold(&mut state, "b", &prompt, 990.0, Some(&clone));
    let want = json!(clone.to_string_lossy());
    for id in ["a", "b"] {
        assert_eq!(state["plan_holds"][id]["root"], want, "{id}");
    }
    // the tree the bundle was built from, whatever tree the dispatch ran in - and with none
    manifest(&format!(
        "# Plan review bundle\n\nBuilt from the tree `{}`: record the verdict there, by the command below (451 T257).\n",
        tree.display()
    ));
    // the plan-round cap reads it from the prompt; a prompt naming no bundle has none
    assert_eq!(dispatched_tree(&prompt), Some(tree.clone()));
    assert_eq!(dispatched_tree("MODE 4: PLAN REVIEW"), None);
    let mut state = json!({});
    hold(&mut state, "h", &prompt, 990.0, Some(&clone));
    hold(&mut state, "n", &prompt, 990.0, None);
    let want = json!(tree.to_string_lossy());
    for id in ["h", "n"] {
        assert_eq!(state["plan_holds"][id]["root"], want, "{id}");
    }
    state["plan_holds"]
        .as_object_mut()
        .unwrap()
        .shift_remove("n");
    launched(&mut state, "h", "ag", true, "");
    // a call in the clone that changes the clone's own section: nothing snapshotted, nothing blamed, nothing written back
    snapshot(&mut state, Some(&clone), 1000.0);
    assert!(state.get("plan_snaps").is_none(), "{state}");
    let changed = ours.replace("held body", "the clone's own edit");
    std::fs::write(clone.join("specs/open/features/900-a/plan.md"), &changed).unwrap();
    let said = restore(&mut state, Some(&clone), "c");
    let kept = std::fs::read_to_string(clone.join("specs/open/features/900-a/plan.md")).unwrap();
    assert!(said.is_empty() && kept == changed, "{said}");
    // a call in the worktree that changes the reviewed section is written back there
    snapshot(&mut state, Some(&tree), 1000.0);
    std::fs::write(
        tree.join("specs/open/features/900-a/plan.md"),
        theirs.replace("the worktree's body", "CHANGED"),
    )
    .unwrap();
    let said = restore(&mut state, Some(&tree), "w");
    let back = std::fs::read_to_string(tree.join("specs/open/features/900-a/plan.md")).unwrap();
    let restored = said.contains("the held text is written back") && back == theirs;
    assert!(restored, "{said}");
}

// A pool tree handed to another task takes no write-back from the review dispatched in it before. Would catch a hold that knows its tree by
// path alone, which puts the earlier task's text into the new holder's files and refuses the call that did nothing (S3784).
// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
fn a_tree_handed_on_takes_no_write_back() {
    use karo_text::builder_pool::{write, Tree};
    let root = clone_at("hold-handed-on");
    feature(&root);
    let bundle = root.join("plan-900-a-T01");
    std::fs::create_dir_all(&bundle).unwrap();
    let built = format!("Built from the tree `{}`", root.display());
    std::fs::write(bundle.join("MANIFEST.md"), built).unwrap();
    let pool = crate::checks::common_dir(&root);
    std::fs::create_dir_all(&pool).unwrap();
    let held = |task: &str, since: &str| {
        let tree = Tree {
            tree: root.to_path_buf(),
            feature: "900-a".to_owned(),
            tasks: vec![task.to_owned()],
            since: since.to_owned(),
        };
        write(&pool, &[tree]).unwrap();
    };
    held("T01", "2027-01-01T00:00:00Z");
    let mut state = json!({});
    let prompt = format!("Read {}/MANIFEST.md", bundle.display());
    hold(&mut state, "t1", &prompt, 1.0, None);
    launched(&mut state, "t1", "ag", true, "");
    snapshot(&mut state, Some(&root), 2.0);
    let plan = root.join("specs/open/features/900-a/plan.md");
    let parked = PLAN.replace("held body", "parked body");
    std::fs::write(&plan, &parked).unwrap();
    assert!(owes_restore(&state, Some(&root), "call"));
    held("T02", "2027-01-02T00:00:00Z");
    assert!(!owes_restore(&state, Some(&root), "call"));
    assert_eq!(restore(&mut state, Some(&root), "call"), "");
    assert_eq!(std::fs::read_to_string(&plan).unwrap(), parked);
    purge(&mut state, 3.0);
    assert_eq!(state["plan_holds"], json!({}));
}

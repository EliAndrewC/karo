use std::path::Path;

use serde_json::{json, Value};

use super::{
    dispatched_tree, hold, launched, live, owes_restore, purge, refusal, restore, returned,
    snapshot, tree_key,
};
use crate::checks::handle::blocked_text;
use karo_os::testkit::{dir, memory_clone_at as clone_at};

mod places;
mod trees;

const PLAN: &str = "# plan\n\n## T01 the bath\n\nheld body of the section stands here\n\n## T02 other\n\nother text\n";

fn feature(root: &Path) {
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    std::fs::write(root.join("specs/open/features/900-a/plan.md"), PLAN).unwrap();
}

fn running(task: &str, blocks: &[&str], t: f64) -> Value {
    json!({"feature": "900-a", "task": task, "blocks": blocks, "t": t, "state": "running", "aid": "ag"})
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_dispatch_takes_a_hold() {
    let d = dir("hold");
    let bundle = d.join("plan-900-a-T01");
    std::fs::create_dir_all(&bundle).unwrap();
    let mut state = json!({});
    hold(&mut state, "t0", "no bundle", 1.0, None);
    assert_eq!(state, json!({}));
    let prompt = format!("Read {}/MANIFEST.md", bundle.display());
    hold(&mut state, "t1", &prompt, 1.5, None);
    assert_eq!(
        state["plan_holds"]["t1"],
        json!({"feature": "900-a", "task": "T01", "blocks": [], "t": 1.5, "state": "pending"})
    );
    // a task's bundle keyed by its tree, `plan-<feature>-<task>-<8 hex>`, takes the same hold
    let keyed = format!("Read {}/plan-900-a-T01-0123abcd/MANIFEST.md", d.display());
    hold(&mut state, "t5", &keyed, 1.5, None);
    assert_eq!(
        state["plan_holds"]["t5"],
        json!({"feature": "900-a", "task": "T01", "blocks": [], "t": 1.5, "state": "pending"})
    );
    // the tree its call ran in, the one its write-back runs in
    hold(&mut state, "t4", &prompt, 1.5, Some(&d));
    let root = state["plan_holds"]["t4"]["root"].clone();
    assert_eq!(root, json!(d.to_string_lossy()));
    let blocks = d.join("plan-900-a-blocks-x");
    std::fs::create_dir_all(&blocks).unwrap();
    // the key as plan.md holds it, a quote, a backslash and a non-ASCII letter kept; a comment with no digest is no key
    let sha = "0123abcd".repeat(8);
    let text = format!("<!-- block \"## A \"q\"\" sha256 {sha} -->\nnot one\n<!-- block \"x\" sha256\n<!-- block \"k\\z caf\u{e9}\" sha256 {sha} -->\n");
    std::fs::write(blocks.join("blocks.md"), text).unwrap();
    hold(
        &mut state,
        "t2",
        &format!("x {}/MANIFEST.md y", blocks.display()),
        2.0,
        None,
    );
    assert_eq!(
        state["plan_holds"]["t2"]["blocks"],
        json!(["## A \"q\"", "k\\z caf\u{e9}"])
    );
    hold(
        &mut state,
        "t3",
        &format!("{}-gone/plan-900-a-blocks-y/MANIFEST.md", d.display()),
        2.0,
        None,
    );
    assert_eq!(state["plan_holds"]["t3"]["blocks"], json!([]));
    launched(&mut state, "t1", "ag1", true, "");
    launched(&mut state, "nope", "ag1", true, "");
    launched(&mut json!({}), "x", "y", true, "");
    launched(&mut json!({}), "x", "y", false, "");
    assert_eq!(state["plan_holds"]["t1"]["state"], json!("running"));
    returned(&mut state, "ag1");
    returned(&mut json!({}), "ag1");
    assert!(state["plan_holds"].get("t1").is_none());
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
fn a_hold_is_live_or_dead_by_its_age() {
    assert!(live(&running("T01", &[], 100.0), 1000.0));
    assert!(!live(&running("T01", &[], 0.0), 5000.0));
    assert!(!live(&json!({"state": "pending", "t": 0.0}), 10.0));
    let mut state = json!({"plan_holds": {"a": {"state": "pending", "t": 0.0}, "b": {"state": "pending", "t": 950.0}, "c": {"state": "running", "t": 0.0}, "d": {"state": "running", "t": -1000.0}}});
    purge(&mut state, 1000.0);
    // a running hold past HOLD_MAX_S goes too
    let keys: Vec<&String> = state["plan_holds"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["b", "c"]);
    purge(&mut json!({}), 1.0);
}

// Would catch a hold that outlives its review where no hook booked the return (526 T12's round 1, 2026-12-24): its agent's own record
// says it finished, yet the hold refuses a write, or writes the reviewed text back over the next round's.
// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
fn a_hold_whose_agent_finished_unseen_holds_nothing() {
    let root = clone_at("finished");
    feature(&root);
    let meta = root.join("agent-ag.meta.json");
    let plan = root.join("specs/open/features/900-a/plan.md");
    let mut state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let transcript = root.join("agent-ag.jsonl");
    launched(&mut state, "h", "ag", true, &transcript.to_string_lossy());
    assert_eq!(state["plan_holds"]["h"]["meta"], json!(meta));
    // no record, one that cannot be read and one of an agent still at work each leave the hold live
    for record in [None, Some("{"), Some("{\"finished\": false}")] {
        if let Some(r) = record {
            std::fs::write(&meta, r).unwrap();
        }
        assert!(live(&state["plan_holds"]["h"], 1000.0));
    }
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(&plan, PLAN.replace("held body", "CHANGED body")).unwrap();
    assert!(owes_restore(&state, Some(&root), "call"));
    std::fs::write(&meta, "{\"finished\": true}").unwrap();
    assert!(!live(&state["plan_holds"]["h"], 1000.0));
    // the end of a call begun under the hold writes nothing back
    assert!(!owes_restore(&state, Some(&root), "call"));
    assert_eq!(restore(&mut state, Some(&root), "call"), "");
    assert!(std::fs::read_to_string(&plan).unwrap().contains("CHANGED"));
    // and the next call's start drops the hold with its kept text
    snapshot(&mut state, Some(&root), 1001.0);
    assert_eq!(state, json!({"plan_holds": {}}));
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_snapshot_is_written_back_when_held_text_changes() {
    let root = clone_at("restore");
    feature(&root);
    let mut state = json!({"plan_holds": {"h1": running("T01", &[], 900.0), "dead": running("T01", &[], 0.0), "p": {"feature": "x", "state": "pending", "t": 999.0}}});
    snapshot(&mut state, None, 1000.0);
    assert!(state.get("plan_snaps").is_none());
    snapshot(&mut state, Some(&root), 1000.0);
    assert!(state["plan_snaps"][tree_key(&root)]["h1"][0]
        .as_str()
        .unwrap()
        .contains("held body"));
    assert_eq!(state["plan_holds"].as_object().unwrap().len(), 3);
    // kept once a hold and tree: a later call's start takes nothing, and an unchanged end keeps it while the hold is open
    let kept = state["plan_snaps"].clone();
    snapshot(&mut state, Some(&root), 1500.0);
    assert_eq!(state["plan_snaps"], kept);
    assert_eq!(restore(&mut state, Some(&root), "unrelated"), "");
    let unchanged = restore(&mut state, Some(&root), "call");
    assert_eq!(unchanged, "");
    assert_eq!(state["plan_snaps"], kept);
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        PLAN.replace("held body", "CHANGED body"),
    )
    .unwrap();
    let msg = restore(&mut state, Some(&root), "again");
    assert!(
        msg.contains("T01's section of specs/open/features/900-a/plan.md")
            && msg.contains("(agent ag)")
    );
    assert!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md"))
            .unwrap()
            .contains("held body")
    );
    let mut none = json!({"plan_snaps": {"x": {"gone": ["a"]}}, "plan_holds": {"h1": running("T01", &[], 1.0)}});
    assert_eq!(restore(&mut none, None, "x"), "");
    assert!(none.get("plan_snaps").is_none());
    let mut other_snap = json!({"plan_snaps": {"keep": {"h1": []}, "drop": {"gone": []}}, "plan_holds": {"h1": running("T01", &[], 1.0)}});
    restore(&mut other_snap, None, "absent");
    assert!(
        other_snap["plan_snaps"].get("keep").is_some()
            && other_snap["plan_snaps"].get("drop").is_none()
    );
    assert_eq!(restore(&mut json!({}), Some(&root), "x"), "");
    let mut gone_hold = json!({"plan_snaps": {"x": {"gone": ["a"]}}});
    assert_eq!(restore(&mut gone_hold, Some(&root), "x"), "");
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_held_block_is_written_back() {
    let root = clone_at("blocks");
    feature(&root);
    let mut state =
        json!({"plan_holds": {"h": running("", &["## T01 the bath", "## T02 other"], 900.0)}});
    snapshot(&mut state, Some(&root), 1000.0);
    let edited = PLAN
        .replace("held body", "X body")
        .replace("other text", "Y text");
    std::fs::write(root.join("specs/open/features/900-a/plan.md"), &edited).unwrap();
    let msg = restore(&mut state, Some(&root), "c");
    assert!(msg.contains("2 block(s) of specs/open/features/900-a/plan.md"));
    assert_eq!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap(),
        PLAN
    );
    let mut one_same =
        json!({"plan_holds": {"h": running("", &["## T01 the bath", "## T02 other"], 900.0)}});
    snapshot(&mut one_same, Some(&root), 1000.0);
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        PLAN.replace("other text", "Y text"),
    )
    .unwrap();
    assert!(!restore(&mut one_same, Some(&root), "c").is_empty());
    assert_eq!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap(),
        PLAN
    );
    // a held block's heading renamed: the blocks left are not paired by order, which would write T01's old text over T02's block
    let mut renamed =
        json!({"plan_holds": {"h": running("", &["## T01 the bath", "## T02 other"], 900.0)}});
    snapshot(&mut renamed, Some(&root), 1000.0);
    let tub = PLAN.replace("## T01 the bath", "## T01 the tub");
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        tub.replace("other text", "Y text"),
    )
    .unwrap();
    let msg = restore(&mut renamed, Some(&root), "c");
    let renamed_plan =
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap();
    assert_eq!(renamed_plan, tub, "{msg}");
    let named = msg.contains(
        "written back: `## T02 other`; NOT written back: `## T01 the bath` (gone from the plan)",
    );
    assert!(named, "{msg}");
    std::fs::write(root.join("specs/open/features/900-a/plan.md"), PLAN).unwrap();
    let mut missing_plan = json!({"plan_holds": {"h": {"feature": "no", "task": "T01", "t": 1.0, "state": "running"}}, "plan_snaps": {"c": {"h": ["old"]}}});
    assert_eq!(restore(&mut missing_plan, Some(&root), "c"), "");
    let mut gone_task =
        json!({"plan_holds": {"h": running("T09", &[], 1.0)}, "plan_snaps": {"c": {"h": ["old"]}}});
    let msg = restore(&mut gone_task, Some(&root), "c");
    let gone = msg.contains("T09's section")
        && msg.contains("NOTHING of it is written back: `old` (gone from the section)");
    assert!(gone, "{msg}");
    let mut empty_before =
        json!({"plan_holds": {"h": running("T01", &[], 1.0)}, "plan_snaps": {"c": {"h": []}}});
    let msg = restore(&mut empty_before, Some(&root), "c");
    let added = msg.contains("T01's section") && msg.contains("NOTHING of it is written back: `## T01 the bath` (new to the section since the call began)");
    assert!(added, "{msg}");
    assert_eq!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap(),
        PLAN
    );
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one hold walked through every way a write can reach it"
)]
fn a_write_to_held_text_is_refused() {
    let root = clone_at("refusal");
    feature(&root);
    let plan = root
        .join("specs/open/features/900-a/plan.md")
        .to_string_lossy()
        .into_owned();
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let check = |tool: &str, ti: Value, at: f64| refusal(&state, Some(&root), tool, &ti, at);
    assert_eq!(refusal(&state, None, "Edit", &json!({}), 1.0), "");
    assert!(check(
        "Edit",
        json!({"file_path": plan, "old_string": "held body"}),
        1000.0
    )
    .contains("(agent ag)"));
    assert!(check(
        "Edit",
        json!({"file_path": plan, "old_string": "body of the"}),
        1000.0
    )
    .contains("running"));
    assert_eq!(
        check(
            "Edit",
            json!({"file_path": plan, "old_string": "other text"}),
            1000.0
        ),
        ""
    );
    assert_eq!(
        check("Edit", json!({"file_path": plan, "old_string": ""}), 1000.0),
        ""
    );
    assert_eq!(
        check(
            "Edit",
            json!({"file_path": "/elsewhere", "old_string": "held body"}),
            1000.0
        ),
        ""
    );
    let writes = check(
        "Write",
        json!({"file_path": plan, "content": "new"}),
        1000.0,
    );
    assert!(writes.contains("T01's section"));
    let keep = format!("x{PLAN}");
    assert_eq!(
        check("Write", json!({"file_path": plan, "content": keep}), 1000.0),
        ""
    );
    assert!(check(
        "MultiEdit",
        json!({"file_path": plan, "old_string": "held body"}),
        1000.0
    )
    .contains("running"));
    assert_eq!(check("Bash", json!({"command": "ls"}), 1000.0), "");
    assert_eq!(
        check(
            "Bash",
            json!({"command": "sed -i s/a/b/ specs/open/features/900-a/plan.md"}),
            1000.0
        ),
        ""
    );
    assert!(check(
        "Bash",
        json!({"command": "sed -i 's/## T01 the bath/x/' specs/open/features/900-a/plan.md"}),
        1000.0
    )
    .contains("running"));
    assert!(check(
        "Bash",
        json!({"command": "tee specs/open/features/900-a/plan.md # held body of the section stands here"}),
        1000.0
    )
    .contains("running"));
    assert!(check("Bash", json!({"command": "python3 -c 'open(\"x\", \"w\")' specs/open/features/900-a/plan.md \"held body of the\""}), 1000.0).contains("running"));
    assert_eq!(check("Read", json!({"file_path": plan}), 1000.0), "");
    let late = check(
        "Edit",
        json!({"file_path": plan, "old_string": "held body"}),
        3000.0,
    );
    // a dead hold refuses nothing and offers no escape: `purge` drops it at a hooked call's start
    assert_eq!(late, "");
    let pending = json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 999.0, "state": "pending"}}});
    let said = refusal(
        &pending,
        Some(&root),
        "Edit",
        &json!({"file_path": plan, "old_string": "held body"}),
        1000.0,
    );
    assert!(said.contains("a dispatch not yet launched"));
    // no escape passes it, so the hook offers none
    assert_eq!(blocked_text(&said), format!("BLOCKED: {said}\n"));
    let never = json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 0.0, "state": "pending"}}});
    assert_eq!(
        refusal(
            &never,
            Some(&root),
            "Edit",
            &json!({"file_path": plan, "old_string": "held body"}),
            1000.0,
        ),
        ""
    );
    let empty_block = json!({"plan_holds": {"h": {"feature": "900-a", "blocks": ["## nope"], "t": 999.0, "state": "running"}}});
    assert_eq!(
        refusal(
            &empty_block,
            Some(&root),
            "Edit",
            &json!({"file_path": plan, "old_string": "held body"}),
            1000.0,
        ),
        ""
    );
    let block = json!({"plan_holds": {"h": running("", &["## T01 the bath"], 999.0)}});
    assert!(refusal(
        &block,
        Some(&root),
        "Edit",
        &json!({"file_path": plan, "old_string": "held body"}),
        1000.0,
    )
    .contains("1 block(s)"));
    assert_eq!(
        refusal(&json!({}), Some(&root), "Edit", &json!({}), 1.0),
        ""
    );
}

// An Edit is refused when its text overlaps the held section, the section's end exclusive, so that an edit of the next section's heading
// passes.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn an_edit_is_held_only_where_it_overlaps_the_section() {
    let root = clone_at("boundary");
    feature(&root);
    let plan = root
        .join("specs/open/features/900-a/plan.md")
        .to_string_lossy()
        .into_owned();
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let edit = |old: &str| {
        refusal(
            &state,
            Some(&root),
            "Edit",
            &json!({"file_path": plan, "old_string": old}),
            1000.0,
        )
    };
    // (old_string, refused): the end and the start themselves are outside; the last held byte, a start before it running in, a start
    // inside running past it, and the heading itself are inside
    let cases = [
        ("## T02 other", false),
        ("# plan\n\n", false),
        ("# plan\n\n## T01 the bath", true),
        ("\n## T02 other", true),
        ("here\n\n## T02", true),
        ("## T01 the bath", true),
    ];
    let misjudged: Vec<&(&str, bool)> = cases
        .iter()
        .filter(|(old, refused)| edit(old).contains("T01's section") != *refused)
        .collect();
    assert_eq!(misjudged, Vec::<&(&str, bool)>::new());
}

// A shell write is refused on text standing only in the held section where the write-back would catch the rest - a live hold and a
// foreground call - and on any held text otherwise. Text every section shares would refuse a write to another section.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_shell_write_on_shared_text_is_refused_only_where_nothing_writes_it_back() {
    let root = clone_at("shared");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    let budget = "8. **The budget.** One landing.";
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        format!("# plan\n\n## T01 the bath\n\nheld body of the section stands here\n\n{budget}\n\n## T02 other\n\nother text\n\n{budget}\n"),
    )
    .unwrap();
    let shared = format!("printf '%s\\n' '{budget}' | tee -a specs/open/features/900-a/plan.md");
    let unique = "tee specs/open/features/900-a/plan.md # held body of the section stands here";
    let heading = "sed -i 's/## T01 the bath/x/' specs/open/features/900-a/plan.md";
    let pending = json!({"feature": "900-a", "task": "T01", "t": 990.0, "state": "pending"});
    let dead = running("T01", &[], -1000.0);
    // (hold, command, run_in_background, refused)
    let cases = [
        (running("T01", &[], 900.0), shared.as_str(), false, false),
        (
            running("", &["## T01 the bath"], 900.0),
            shared.as_str(),
            false,
            false,
        ),
        (running("T01", &[], 900.0), shared.as_str(), true, true),
        (pending.clone(), shared.as_str(), false, true),
        (dead, shared.as_str(), false, false),
        (running("T01", &[], 900.0), unique, false, true),
        (
            running("", &["## T01 the bath"], 900.0),
            unique,
            false,
            true,
        ),
        (running("T01", &[], 900.0), heading, false, true),
        (pending, unique, true, true),
    ];
    // the cases misjudged, by their place in `cases`
    let misjudged: Vec<usize> = (0..cases.len())
        .filter(|&i| {
            let (h, cmd, bg, refused) = &cases[i];
            let state = json!({"plan_holds": {"h": h}});
            let ti = json!({"command": cmd, "run_in_background": bg});
            refusal(&state, Some(&root), "Bash", &ti, 1000.0).is_empty() == *refused
        })
        .collect();
    assert_eq!(misjudged, Vec::<usize>::new());
    // a task's own headings apart in the plan: each place it stands is cut out, so text the rest holds too passes
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        format!("# plan\n\n## T01 the bath\n\nheld body\n\n{budget}\n\n## T02 other\n\n{budget}\n\n## T01 notes\n\nmore\n"),
    )
    .unwrap();
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let ti = json!({"command": shared});
    assert_eq!(refusal(&state, Some(&root), "Bash", &ti, 1000.0), "");
    // a plan gone holds nothing to judge
    std::fs::remove_file(root.join("specs/open/features/900-a/plan.md")).unwrap();
    assert_eq!(refusal(&state, Some(&root), "Bash", &ti, 1000.0), "");
}

// A held section rolled over into a `plan/` part is held there - an Edit of the part through it refused, a change written back into the
// part, named by the part's path.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_held_section_in_a_rolled_over_part_is_held_there() {
    use karo_records::features::archive::plan_parts::{END, MARK};
    let root = clone_at("parts");
    let d = root.join("specs/open/features/900-a");
    std::fs::create_dir_all(d.join("plan")).unwrap();
    std::fs::write(
        d.join("plan.md"),
        format!("# plan\n\n{MARK}\n- `plan/01-t01.md`\n{END}\n\n## T02 other\n\nother text\n"),
    )
    .unwrap();
    let body = "<!-- Part 1 -->\n\n## T01 the bath\n\nheld body of the section stands here\n\n";
    std::fs::write(d.join("plan/01-t01.md"), body).unwrap();
    let part = d.join("plan/01-t01.md").to_string_lossy().into_owned();
    let mut state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let ti = json!({"file_path": part, "old_string": "held body"});
    assert!(refusal(&state, Some(&root), "Edit", &ti, 1000.0).contains("(agent ag)"));
    let shell = |c: String| refusal(&state, Some(&root), "Bash", &json!({"command": c}), 1000.0);
    assert!(shell(format!("echo \"held body of the\" > {part}")).contains("running"));
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(
        d.join("plan/01-t01.md"),
        body.replace("held body", "CHANGED body"),
    )
    .unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    assert!(msg.contains("of specs/open/features/900-a/plan/01-t01.md while"),);
    assert_eq!(
        std::fs::read_to_string(d.join("plan/01-t01.md")).unwrap(),
        body
    );
}

// A held plan whose feature stands in a folder by its state (`specs/open/features/`) is judged and written back there, and named by that
// path.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_held_section_of_a_moved_feature_is_written_back_where_it_stands() {
    let root = karo_os::tempdir::TempDir::new("planhold-moved");
    let plan = root.join("specs/open/features/900-a/plan.md");
    std::fs::create_dir_all(plan.parent().unwrap()).unwrap();
    std::fs::write(&plan, PLAN).unwrap();
    let mut state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let ti = json!({"file_path": plan, "old_string": "held body"});
    let said = refusal(&state, Some(&root), "Edit", &ti, 1000.0);
    let running = " in feature 900-a's plan.md is running (agent ag)";
    assert!(said.contains(running), "{said}");
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(&plan, PLAN.replace("held body", "CHANGED body")).unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    let at = "of specs/open/features/900-a/plan.md while";
    assert!(msg.contains(at), "{msg}");
    assert_eq!(std::fs::read_to_string(&plan).unwrap(), PLAN);
}

// One call that changes the held text of two reviews has both written back and both named, and nothing is left for a later call's end to
// find. Would catch a restore that stops at the first hold it wrote back, the second section left changed and unnamed.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn one_call_that_changed_two_held_sections_has_both_written_back() {
    let root = karo_os::tempdir::TempDir::new("planhold-two");
    feature(&root);
    let plan = root.join("specs/open/features/900-a/plan.md");
    let mut state =
        json!({"plan_holds": {"h1": running("T01", &[], 900.0), "h2": running("T02", &[], 900.0)}});
    snapshot(&mut state, Some(&root), 1000.0);
    let both = PLAN
        .replace("held body", "CHANGED body")
        .replace("other text", "CHANGED text");
    std::fs::write(&plan, both).unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    assert_eq!(std::fs::read_to_string(&plan).unwrap(), PLAN);
    let named = msg.contains("T01's section of") && msg.contains("T02's section of");
    assert!(named && msg.lines().count() == 2, "{msg}");
    // the text is written back already, so the hook offers no escape
    assert_eq!(blocked_text(&msg), format!("BLOCKED: {msg}\n"));
    assert_eq!(restore(&mut state, Some(&root), "later"), "");
}

// The first held section's heading is gone and the second is changed: the first is named as not written back, the second is written back,
// and neither is named again. A text kept under the call's own id and its tree's both, of one hold, is answered once.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_held_section_gone_does_not_keep_the_next_from_its_write_back() {
    let root = karo_os::tempdir::TempDir::new("planhold-gone-two");
    feature(&root);
    let plan = root.join("specs/open/features/900-a/plan.md");
    let mut state =
        json!({"plan_holds": {"h1": running("T01", &[], 900.0), "h2": running("T02", &[], 900.0)}});
    snapshot(&mut state, Some(&root), 1000.0);
    let kept = state["plan_snaps"][tree_key(&root)].clone();
    state["plan_snaps"]["call"] = kept;
    let gone = PLAN.replace(
        "## T01 the bath\n\nheld body of the section stands here\n\n",
        "",
    );
    std::fs::write(&plan, gone.replace("other text", "CHANGED text")).unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    assert_eq!(std::fs::read_to_string(&plan).unwrap(), gone);
    let named = msg.contains("T01's section of") && msg.contains("T02's section of");
    assert!(named && msg.lines().count() == 2, "{msg}");
    assert_eq!(restore(&mut state, Some(&root), "later"), "");
}

// Catches a verdict laid to a review of another task, feature or tree, to one that has died, or to one of two that both read the text.
// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
fn the_review_recording_a_verdict_is_the_one_running_on_its_blocks() {
    let root = dir("reviewer");
    let of = |holds: Value, keys: &[&str]| {
        let state = json!({ "plan_holds": holds });
        super::reviewer(&state, &root, "900-a", keys, 10.0)
    };
    let some = Some("ag".to_owned());
    let own = running("T01", &[], 1.0);
    assert_eq!(of(json!({"a": own}), &["## T01 the bath"]), some);
    assert_eq!(of(json!({"a": own}), &["### T02, T01 (bundle)"]), some);
    assert_eq!(of(json!({"a": own}), &["## T02 other", "## Summary"]), None);
    let wide = running("", &["## Summary"], 1.0);
    assert_eq!(of(json!({"a": wide}), &["## Summary"]), some);
    assert_eq!(of(json!({"a": wide}), &["## Other"]), None);
    assert_eq!(of(json!({"a": own, "b": own}), &["## T01 the bath"]), None);
    let changed = |field: &str, to: Value| {
        let mut h = own.clone();
        h[field] = to;
        of(json!({"a": h}), &["## T01 the bath"])
    };
    assert_eq!(changed("feature", json!("901-b")), None);
    assert_eq!(changed("root", json!("/elsewhere")), None);
    assert_eq!(changed("t", json!(-2000.0)), None);
    assert_eq!(changed("aid", json!("")), None);
    assert_eq!(super::reviewer(&json!({}), &root, "900-a", &[], 10.0), None);
}

// A source folder named `plan` is no part of a plan, and each way to name one is. Would catch the refusal of 2026-12-24, of a script that
// wrote `rust/gate/crates/plan/src/plan/task/` and named the feature and the held heading beside it.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_source_folder_named_plan_is_no_plan() {
    let root = clone_at("folder");
    feature(&root);
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let refused = |file: &str| {
        let ti = json!({"command": format!("cd specs/open/features/900-a; sed -i 's/## T01 the bath/x/' {file}")});
        !refusal(&state, Some(&root), "Bash", &ti, 1000.0).is_empty()
    };
    for other in ["crates/plan/src/plan/task/tests.rs", "src/plan/task.rs"] {
        assert!(!refused(other), "{other}");
    }
    for plan in [
        "plan.md",
        "./plan/01-t01.md",
        "./plan/*",
        "\"./plan/$f\"",
        "$(ls ./plan/)/x ./plan/",
    ] {
        assert!(refused(plan), "{plan}");
    }
}

// Would catch the end of a call that took a snapshot passed over as owing nothing, and one with no tree asked for a text kept for a tree.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_call_s_end_owes_a_restore_for_its_own_snapshot_and_none_with_no_tree() {
    let state = json!({"plan_snaps": {"c": {}}});
    assert!(owes_restore(&state, None, "c"));
    assert!(!owes_restore(&state, None, "d"));
}

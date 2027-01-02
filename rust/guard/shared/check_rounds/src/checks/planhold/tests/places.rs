// A held section that stands in several places of the plan: written back and judged in each.

use serde_json::{json, Value};

use super::super::{refusal, restore, snapshot, tree_key};
use super::{clone_at, running};

// T01's section stands in two places: its own heading and Approach together, its part B past T02.
const SPLIT: &str = "# plan\n\n## T01 the bath\n\nheld body of the section stands here\n\n### T01 Approach\n\nthe approach held too\n\n## T02 other\n\nother text\n\n## T01 part B\n\nthe far part of the held section\n";

// The plan after `edit` of SPLIT under a live T01 hold, and the write-back's answer.
fn split_after(
    name: &str,
    edit: impl Fn(&str) -> String,
    before: Option<Value>,
) -> (String, String) {
    let root = clone_at(name);
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    let plan = root.join("specs/open/features/900-a/plan.md");
    std::fs::write(&plan, SPLIT).unwrap();
    let mut state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    snapshot(&mut state, Some(&root), 1000.0);
    if let Some(b) = before {
        state["plan_snaps"][tree_key(&root)]["h"] = b;
    }
    std::fs::write(&plan, edit(SPLIT)).unwrap();
    let msg = restore(&mut state, Some(&root), "c");
    (std::fs::read_to_string(&plan).unwrap(), msg)
}

// A task whose own headings stand apart is written back in each place it stands, and the answer says what it restored: the section joined
// stands nowhere in the plan, so replacing that would restore nothing.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_split_section_is_written_back_in_each_place() {
    let far = |p: &str| p.replace("the far part", "CHANGED far part");
    let near = |p: &str| p.replace("the approach held", "CHANGED approach");
    let both = |p: &str| far(&near(p));
    for (name, edit) in [
        ("split-far", &far as &dyn Fn(&str) -> String),
        ("split-near", &near),
        ("split-both", &both),
    ] {
        let (plan, msg) = split_after(name, edit, None);
        assert_eq!(plan, SPLIT, "{name}: {msg}");
        let says = msg.contains("the held text is written back") && msg.contains("T01's section");
        assert!(says, "{name}: {msg}");
    }
    let (plan, msg) = split_after(
        "split-name",
        |p| p.replace("## T01 part B", "## T01 part C"),
        None,
    );
    assert_eq!(plan, SPLIT, "{msg}");
    let (plan, msg) = split_after(
        "split-gone-near",
        |p| p.replace("### T01 Approach\n\n", ""),
        None,
    );
    assert_eq!(plan, SPLIT, "{msg}");
    let named = msg.contains("in `## T01 the bath`") && msg.contains("1 of its 2 places");
    assert!(named, "{msg}");
}

// A write is judged against each place a split section stands, not their joined text, which stands nowhere in the plan: judged by that, a
// Write of the plan unchanged would be refused, an Edit running into the far place would go unseen, and a live foreground shell write on
// text every section shares would be refused for such a section alone.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_split_section_is_judged_in_each_place() {
    let root = clone_at("split-refusal");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    let budget = "8. **The budget.** One landing.";
    let body = SPLIT.replace("other text\n", &format!("other text\n\n{budget}\n"))
        + &format!("\n{budget}\n");
    let path = root.join("specs/open/features/900-a/plan.md");
    std::fs::write(&path, &body).unwrap();
    let plan = path.to_string_lossy().into_owned();
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let shared = format!("printf '%s\\n' '{budget}' | tee -a specs/open/features/900-a/plan.md");
    let far = body.replace("the far part", "CHANGED far part");
    let near = body.replace("the approach held", "CHANGED approach");
    // (tool, input, refused)
    let cases = [
        ("Write", json!({"file_path": plan, "content": body}), false),
        ("Write", json!({"file_path": plan, "content": far}), true),
        ("Write", json!({"file_path": plan, "content": near}), true),
        (
            "Edit",
            json!({"file_path": plan, "old_string": "other text\n\n8. **The budget.** One landing.\n\n## T01 part B"}),
            true,
        ),
        (
            "Edit",
            json!({"file_path": plan, "old_string": "approach held too\n\n## T02 other"}),
            true,
        ),
        (
            "Edit",
            json!({"file_path": plan, "old_string": "the far part"}),
            true,
        ),
        (
            "Edit",
            json!({"file_path": plan, "old_string": "other text"}),
            false,
        ),
        ("Bash", json!({"command": shared}), false),
        (
            "Bash",
            json!({"command": shared, "run_in_background": true}),
            true,
        ),
        (
            "Bash",
            json!({"command": "sed -i 's/## T01 part B/x/' specs/open/features/900-a/plan.md"}),
            true,
        ),
    ];
    // the cases misjudged, by their place in `cases`
    let misjudged: Vec<usize> = (0..cases.len())
        .filter(|&i| {
            let (tool, ti, refused) = &cases[i];
            refusal(&state, Some(&root), tool, ti, 1000.0).is_empty() == *refused
        })
        .collect();
    assert_eq!(misjudged, Vec::<usize>::new());
}

// The first held heading gone leaves the text under it outside the section, and the next heading heads the place: writing the old text over
// that place would stand the held body twice, so nothing is written back and the answer says so.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_first_heading_gone_is_not_written_twice() {
    let cut = |p: &str| p.replace("## T01 the bath\n\n", "");
    let (plan, msg) = split_after("split-gone-first", cut, None);
    let kept = cut(SPLIT);
    assert_eq!(plan, kept, "{msg}");
    let nothing =
        msg.contains("NOTHING of it is written back: `## T01 the bath` (gone from the section)");
    assert!(nothing, "{msg}");
}

// A held heading gone from the plan restores the places still standing and names the one it could not, and a write that restores nothing
// says so: no text is dropped or duplicated.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_place_no_write_back_can_find_is_named() {
    let cut = |p: &str| {
        p.replace("## T01 part B\n\n", "")
            .replace("held body", "CHANGED body")
    };
    let (plan, msg) = split_after("split-gone-far", cut, None);
    let kept = cut(SPLIT).replace("CHANGED body", "held body");
    assert_eq!(plan, kept, "{msg}");
    let partial = msg.contains("written back: `## T01 the bath`")
        && msg.contains("NOT written back: `## T01 part B` (gone from the section)");
    assert!(partial, "{msg}");
    let legacy = Some(json!([karo_os::plan_text::task_sections(SPLIT)["T01"]]));
    let (plan, msg) = split_after(
        "split-legacy",
        |p| p.replace("the far part", "CHANGED far part"),
        legacy,
    );
    let unchanged = SPLIT.replace("the far part", "CHANGED far part");
    assert_eq!(plan, unchanged, "{msg}");
    let nothing = msg.contains("NOTHING of it is written back")
        && !msg.contains("the held text is written back");
    assert!(nothing, "{msg}");
}

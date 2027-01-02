// A builder's direct read of a plan file, refused naming `make plan-section`, and what passes.

use serde_json::json;

use super::{put, refusal, world};

// A builder's Read, Grep or shell read of a plan file is refused naming `make plan-section` for its task.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_builder_s_read_of_a_plan_file_is_refused_naming_make_plan_section() {
    let w = world("plan", &["T06"], "");
    let plan = w.tree.join("specs/open/features/470-x/plan.md");
    put(&plan, "# Plan\n\n### T06 (why)\n\nthe section\n");
    let read = json!({"file_path": plan});
    let said = w.ask("a1", "Read", &read, &w.tree);
    let text = refusal(&said).expect("refused");
    assert!(text.contains("make plan-section T=T06 F=470"), "{text}");
    assert!(text.contains(&plan.display().to_string()), "{text}");
    // the escape states its reason rule, as the escape's own refusal does
    let rule = "=\"<reason: 2+ words, 8+ characters>\" in the command, or `PLAN_READ_OK: <reason>` in the brief.";
    assert!(text.contains(rule), "{text}");
    let grep = json!({"pattern": "T06", "path": plan, "output_mode": "content"});
    assert!(refusal(&w.ask("a1", "Grep", &grep, &w.tree)).is_some());
    assert!(refusal(&w.bash(&format!("sed -n 1,40p {}", plan.display()))).is_some());
    // a glob and a recursive search of the feature's directory reach its plan
    let dir = w
        .tree
        .join("specs/open/features/470-x")
        .display()
        .to_string();
    assert!(refusal(&w.bash(&format!("grep -rn T06 {dir}/*.md"))).is_some());
    let search = json!({"pattern": "T06", "path": dir, "output_mode": "content"});
    assert!(refusal(&w.ask("a1", "Grep", &search, &w.tree)).is_some());
    // a read of another file, a Grep for file names, and the main session pass
    let tasks = json!({"file_path": w.tree.join("specs/open/features/470-x/tasks.md")});
    assert!(w.ask("a1", "Read", &tasks, &w.tree).is_empty());
    let names = json!({"pattern": "T06", "path": plan});
    assert!(w.ask("a1", "Grep", &names, &w.tree).is_empty());
    assert!(w.ask("", "Read", &read, &w.tree).is_empty());
    // an agent with no marker
    assert!(w.ask("a3", "Read", &read, &w.tree).is_empty());
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_plan_read_escapes_with_a_reason_in_the_command_or_the_brief() {
    let w = world("plan-escape", &["T06"], "");
    put(
        &w.tree.join("specs/open/features/470-x/plan.md"),
        "### T06 (why)\n",
    );
    let plan = w
        .tree
        .join("specs/open/features/470-x/plan.md")
        .display()
        .to_string();
    let why = w.bash(&format!(
        "grep -n T06 {plan}  # PLAN_READ_OK: the section has no heading"
    ));
    assert!(why.is_empty(), "{why:?}");
    let bare = w.bash(&format!("grep -n T06 {plan}  # PLAN_READ_OK"));
    assert!(refusal(&bare).is_some_and(|t| t.contains("no reason")));
    // the form the refusal prints, before the searcher it refused
    let said = w.bash(&format!(
        "PLAN_READ_OK=\"the section has no heading\" grep -n T06 {plan}"
    ));
    assert!(said.is_empty(), "{said:?}");
    let short = w.bash(&format!("PLAN_READ_OK=\"ok\" grep -n T06 {plan}"));
    assert!(refusal(&short).is_some_and(|t| t.contains("no reason")));
    // the session's grant opens the Read and Grep tools
    let g = world(
        "plan-grant",
        &["T06"],
        "PLAN_READ_OK: the job audits the plan's headings\n",
    );
    put(
        &g.tree.join("specs/open/features/470-x/plan.md"),
        "### T06 (why)\n",
    );
    let read = json!({"file_path": g.tree.join("specs/open/features/470-x/plan.md")});
    assert!(g.ask("a1", "Read", &read, &g.tree).is_empty());
}

// plan-section cannot print a `### Step <n>` section of a plan with no task heading, nor another feature's plan: neither read is refused.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_plan_read_plan_section_cannot_serve_passes() {
    let w = world("plan-unserved", &["T06"], "");
    let own = w.tree.join("specs/open/features/470-x/plan.md");
    put(&own, "### Step 2 - the resolver\n\nT06 builds it.\n");
    put(
        &w.tree.join("specs/open/features/451-x/plan.md"),
        "### T06 (why)\n",
    );
    for file in [own, w.tree.join("specs/open/features/451-x/plan.md")] {
        let said = w.ask("a1", "Read", &json!({ "file_path": file }), &w.tree);
        assert!(said.is_empty(), "{file:?}");
    }
    // a design part with no task section passes; the task's own unfilled stub, in the next part, does not
    for (part, text, free) in [
        ("01-design.md", "### D1 - the map (T06)\n", true),
        (
            "02-t06.md",
            "### T06 (<why: the finding or measurement that files it>)\n",
            false,
        ),
    ] {
        let file = w.tree.join("specs/open/features/470-x/plan").join(part);
        put(&file, text);
        let said = w.ask("a1", "Read", &json!({ "file_path": file }), &w.tree);
        assert_eq!(refusal(&said).is_none(), free, "{part}");
    }
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_read_with_a_limit_passes_before_its_section_s_edit() {
    let w = world("plan-tier", &["T06"], "");
    let plan = w.tree.join("specs/open/features/470-x/plan.md");
    put(&plan, "# Plan\n\n### T06 (why)\n");
    let part = json!({"file_path": plan, "offset": 1, "limit": 20});
    assert!(w.ask("a1", "Read", &part, &w.tree).is_empty());
    // the whole file is still refused
    let whole = json!({"file_path": plan});
    assert!(refusal(&w.ask("a1", "Read", &whole, &w.tree)).is_some());
}

// A plan read `make plan-section` does not serve leaves the same command's writes judged: the read is no pass for them.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_plan_read_beside_a_write_outside_its_tree_is_still_confined() {
    let w = world("plan-write", &["T06"], "");
    put(
        &w.tree.join("specs/open/features/451-x/plan.md"),
        "### T06 (why)\n",
    );
    let said = w.bash(&format!(
        "sed -n 1,5p {}/specs/open/features/451-x/plan.md; echo x > notes.txt",
        w.tree.display()
    ));
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&format!("cd {}", w.tree.display())), "{text}");
}

// A builder resolving its hand-in's conflict reads the conflicted lines of its plan file: plan-section prints no conflict.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_plan_file_in_conflict_is_read_freely() {
    let w = world("plan-conflict", &["T06"], "");
    let plan = w.tree.join("specs/open/features/470-x/plan.md");
    put(
        &plan,
        "### T06 (why)\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> 56d06270b6 (x)\n",
    );
    assert!(w
        .ask("a1", "Read", &json!({ "file_path": plan }), &w.tree)
        .is_empty());
    let sed = format!("sed -n 1,40p {}", plan.display());
    assert!(w.bash(&sed).is_empty());
}

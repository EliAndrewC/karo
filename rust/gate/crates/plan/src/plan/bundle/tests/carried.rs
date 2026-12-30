// What a bundle carries for the ids and decisions a block cites.

use super::*;

#[test]
fn spec_amendments_map_each_id_to_its_section() {
    let got = spec_amendments(SPEC);
    assert_eq!(
        got.into_iter().collect::<Vec<_>>(),
        [
            ("FR-002".to_owned(), 1),
            ("FR-003".to_owned(), 2),
            ("SC-009".to_owned(), 2)
        ]
    );
}

#[test]
fn a_requirement_written_as_a_heading_is_cited_whole() {
    let spec = "## Requirements\n\n### FR-006 - the reason outside the file\n\nThe body.\n\n- (c) a clause\n\n### FR-007 - next\n\nx\n\n- **SC-008** (FR-006): done.\n";
    let got = requirements(spec);
    assert_eq!(
        got["FR-006"],
        "### FR-006 - the reason outside the file\n\nThe body.\n\n- (c) a clause\n"
    );
    assert_eq!(got["SC-008"], "- **SC-008** (FR-006): done.\n");
    assert_eq!(got.len(), 3);
}

// A requirement written with no list dash (`**FR-007** ...`, `**FR-004 - title.** ...`, as many older specs write some) is carried with its
// text, to the next requirement or heading. A dashed item or a heading of the same id still wins over a bold line restating it. An indented
// sub-item with its own id (`FR-005a`) is read too.
#[test]
fn a_requirement_with_no_list_dash_is_cited_with_its_text() {
    let spec = "## Requirements\n\n**FR-001** The bench MUST refuse a guard,\nnaming FR-002.\n\nIts own paragraph.\n\n**FR-002 - what a failed proof does.** The field.\n**FR-009a** lettered.\n\n**SC-003a** (`done`) the median.\n\n- **FR-010** dashed beside them.\n\n**FR-010, PROVEN rather than assured** commentary.\n\n- **FR-012** parent.\n  - **FR-012a** its sub-item.\n    continued.\n\nA paragraph of the section.\n\n### FR-006 - a guard file's reason\n\n**FR-006 - restated in bold.** under it.\n\n### FR-007 - next\n\nx\n\n## After\n\n**FR-011** last.\n";
    let got = requirements(spec);
    assert_eq!(
        got["FR-001"],
        "**FR-001** The bench MUST refuse a guard,\nnaming FR-002.\n\nIts own paragraph.\n"
    );
    assert_eq!(
        got["FR-002"],
        "**FR-002 - what a failed proof does.** The field.\n"
    );
    assert_eq!(got["FR-009a"], "**FR-009a** lettered.\n");
    assert_eq!(got["SC-003a"], "**SC-003a** (`done`) the median.\n");
    assert_eq!(got["FR-010"], "- **FR-010** dashed beside them.\n");
    // an indented sub-item with its own id is carried as a list item, its parent keeping it too
    assert_eq!(
        got["FR-012"],
        "- **FR-012** parent.\n  - **FR-012a** its sub-item.\n    continued.\n"
    );
    assert_eq!(
        got["FR-012a"],
        "  - **FR-012a** its sub-item.\n    continued.\n"
    );
    assert_eq!(
        got["FR-006"],
        "### FR-006 - a guard file's reason\n\n**FR-006 - restated in bold.** under it.\n"
    );
    assert_eq!(got["FR-011"], "**FR-011** last.\n");
    assert_eq!(got.len(), 10);
}

// Another feature's dashless requirement arrives under its feature's line, never as NOT FOUND.
#[test]
fn another_feature_s_dashless_requirement_is_carried_from_it() {
    let (root, dir) = feature();
    let other = root.join("specs/open/features/239-x");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("spec.md"), "## Requirements\n\n**FR-006** Before.\n\n**FR-007** The bench MUST refuse a guard whose decision it cannot import.\n\n**FR-008** After.\n").unwrap();
    let out = scratch("out");
    let body = "## T15 - x\n\n`bench` TAKES ANY GUARD: FR-007 of feature 239 refused a guard; 239's FR-004 is not there.\n";
    let m = build(&dir, &out, "T15", &under(&[("## T15 - x", body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    assert!(cited.contains("<!-- feature 239 -->\n**FR-007** The bench MUST refuse a guard whose decision it cannot import.\n"));
    assert!(!cited.contains("FR-007**: NOT FOUND") && !cited.contains("**FR-008** After."));
    assert!(cited
        .contains("<!-- feature 239 -->\n- **FR-004**: NOT FOUND - feature 239-x holds no FR-004"));
}

#[test]
fn a_list_of_this_feature_s_ids_is_not_read_as_another_feature_s() {
    let body = "## D1 - the rule (FR-001, FR-002)\n\nfeature 383 FR-043 is another feature's; feature 407 FR-007 is ours.\n";
    let kept = QUALIFIED.replace_all(body, |q: &Captures<'_>| {
        if &q[1] == "407" {
            q[2].to_owned()
        } else {
            String::new()
        }
    });
    let ids: Vec<String> = IDS
        .captures_iter(&kept)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    assert_eq!(ids, ["D1", "FR-001", "FR-002", "FR-007"]);
}

#[test]
fn a_task_s_own_decision_label_is_not_the_spec_s_decision() {
    // a section's own labels, `T256-D1`, name none of the spec's decisions
    let n = super::super::named(
        "- T256-D1 THE ROUTE: as D3 says, and FR-002; T12a-D2b beside it.\n",
        "999",
        &[],
    );
    assert_eq!(super::super::ids_in(&n.bare), ["D3", "FR-002"]);
    assert_eq!(expand_ranges("T256-D1 and D1-D2"), " and D1, D2");
}

#[test]
fn every_written_form_of_a_decision_is_read() {
    let plan = "**D83 - a knot gathered.** body\n\n- **D96 - the tread off a wall.** body\n\n- **D121** The rows released.\n\n- **D7 The placed-house index**: body\n\n**D8.** `make hooks-test` body\n\n**Dx** not one\n- D9 - THE BINARY FROM ITS OWN TREE: body\n  its second line\n- D10 - NEXT: body\n- D11 is not a decision\n";
    let got = paragraphs(plan, &DECISION);
    let mut keys: Vec<&String> = got.keys().collect();
    keys.sort();
    assert_eq!(keys, ["D10", "D121", "D7", "D8", "D83", "D9", "D96"]);
    assert_eq!(
        got["D9"],
        "- D9 - THE BINARY FROM ITS OWN TREE: body\n  its second line\n"
    );
    assert_eq!(got["D121"], "- **D121** The rows released.\n");
}

#[test]
fn a_cited_range_is_written_out_id_by_id() {
    assert_eq!(
        expand_ranges("D5 (FR-005-FR-007)"),
        "D5 (FR-005, FR-006, FR-007)"
    );
    assert_eq!(
        expand_ranges("FR-001 to FR-003; SC-002 to 004"),
        "FR-001, FR-002, FR-003; SC-002, SC-003, SC-004"
    );
    assert_eq!(
        expand_ranges("FR-007-FR-005 and FR-001 to FR-099"),
        "FR-007-FR-005 and FR-001 to FR-099"
    );
    assert_eq!(
        expand_ranges("(D1-D4; FR-001 to FR-002)"),
        "(D1, D2, D3, D4; FR-001, FR-002)"
    );
    assert_eq!(expand_ranges("D5 to D3"), "D5 to D3");
}

#[test]
fn a_cited_measurement_is_carried_whole() {
    let dir = scratch("measured");
    std::fs::write(dir.join("measurements.json"), r#"{"hooks-bash": {"value": "26 guards", "method": "bash -x", "n": 3}, "other": {"value": "x"}, "not": 3}"#).unwrap();
    let got = measured(
        &dir,
        &["per `m:hooks-bash`, and `m:hooks-bash` again, and `m:missing` and `m:not`"],
    );
    assert!(
        got.contains("### m:hooks-bash")
            && got.contains("- **method**: bash -x")
            && got.contains("- **n**: 3")
            && !got.contains("other")
    );
    assert_eq!(got.matches("### m:").count(), 1);
    assert_eq!(measured(&dir, &["no figure"]), "");
    std::fs::write(dir.join("measurements.json"), "not json").unwrap();
    assert_eq!(measured(&dir, &["`m:hooks-bash`"]), "");
}
// A decision past a megabyte of plan: the decisions are read from plan.md and plan-done.md together, and under `fancy_regex`'s default step
// limit `DECISION`'s search (a lookahead runs it in the backtracking VM, about one step a character) gives up with an error past 1,000,000
// bytes. Its iterators repeat that error without advancing, so a scan that passed over it would spin without end; the wait here is bounded so
// that such a scan fails the test.
#[test]
fn a_decision_past_a_megabyte_of_plan_is_read() {
    let text = format!(
        "- **D1** - the first.\n\n{}- **D2** - the last.\n",
        "plain words of a finished section\n".repeat(30_000)
    );
    let (tx, rx) = std::sync::mpsc::channel();
    let _scan = std::thread::spawn(move || tx.send(paragraphs(&text, &DECISION)));
    let found = rx
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the decisions' scan spun past its bound");
    assert_eq!(
        found.keys().map(String::as_str).collect::<Vec<_>>(),
        ["D1", "D2"]
    );
}

// A decision is carried whole, its lists included, to the next decision or heading. The fixture is a real plan's D14 to D17, where a cut at
// the first blank line stops D15 at its colon and D16 at "Two things make the comparison real:", and a reviewer would judge each without
// its bullets.
#[test]
fn a_decision_is_carried_whole_with_its_lists() {
    let plan = include_str!("../fixtures/451-d14-d17.md");
    let got = paragraphs(plan, &DECISION);
    let d15 = got["D15"].as_str().unwrap();
    assert!(d15.starts_with("**D15 - The deferral's form**"));
    assert!(
        d15.contains("- **Both ids name an OPEN task**")
            && d15.contains("- **Judged once, at the decision.**")
    );
    assert!(d15.ends_with("No\nopen section of any plan is refused by it today (R9).\n"));
    let d16 = got["D16"].as_str().unwrap();
    assert!(d16.contains("Two things make the comparison real:\n\n- **Every check runs to its own end in both runs.**"));
    assert!(d16.contains("- **Findings are compared, not checks.**"));
    assert!(d16.ends_with("`QUICK_OK` on `make task-add` escapes, through `$(LOGESCAPE)`.\n"));
    // the last decision stops at the next heading, and each stops at the next decision
    assert!(got["D17"].as_str().unwrap().ends_with("never a gate).\n"));
    assert!(!got["D14"].as_str().unwrap().contains("D15 - "));
}

// A list item - an FR or SC, a decision written as a bullet - runs on across a blank line only into its own indented lines, and stops at a
// heading with no blank line before it.
#[test]
fn a_list_item_runs_on_into_its_indented_lines_only() {
    let spec = "- **FR-004**: What owes what:\n\n  | a | b |\n  |---|---|\n\n- **FR-005** next\n  its line\n\nA paragraph of the section, not the item's.\n\n- **FR-041** The sweep.\n  classed\n### Amendment 7\n\n- **FR-042** x";
    let got = requirements(spec);
    assert_eq!(
        got["FR-004"],
        "- **FR-004**: What owes what:\n\n  | a | b |\n  |---|---|\n"
    );
    assert_eq!(got["FR-005"], "- **FR-005** next\n  its line\n");
    assert_eq!(got["FR-041"], "- **FR-041** The sweep.\n  classed\n");
    assert_eq!(got["FR-042"], "- **FR-042** x\n");
    let plan = "- D9 - THE RULE: body\n\n\n  - its own clause\n\n- not D9's\n";
    assert_eq!(
        paragraphs(plan, &DECISION)["D9"],
        "- D9 - THE RULE: body\n\n\n  - its own clause\n"
    );
}

// A decision named as another feature's is carried from that feature and never from the reviewed one. The fixture is a real section, which
// names "feature 204 D5", "feature 204 spec D5, D6", a bare "D5's form" and "; D6 (unknown resolves toward main)", and "house style's D11",
// beside a reviewed feature with a D5, D6 and D11 of its own. Feature 204 keeps its decisions in its spec (no plan.md).
#[test]
fn another_feature_s_decisions_are_carried_from_it_never_from_this_one() {
    let root = repo();
    let dir = root.join("specs/open/features/451-x");
    let other = root.join("specs/open/features/204-guards");
    for d in [&dir, &other] {
        std::fs::create_dir_all(d).unwrap();
    }
    let ours = "# Plan\n\n**D5 - OURS FIVE.** x\n\n**D6 - OURS SIX.** x\n\n**D11 - OURS ELEVEN.** x\n\n**D3 - OURS THREE.** x\n";
    std::fs::write(dir.join("plan.md"), ours).unwrap();
    for d in ["specs/open/features/777-a", "specs/open/features/777-b"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    std::fs::write(
        dir.join("spec.md"),
        "## Requirements\n\n- **FR-013**: Performance work goes first.\n- **FR-002**: Ours.\n",
    )
    .unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    std::fs::write(
        other.join("spec.md"),
        format!(
            "## Decisions\n\n{}",
            include_str!("../fixtures/204-d5-d6.md")
        ),
    )
    .unwrap();
    let out = scratch("out");
    let section = include_str!("../fixtures/451-t42.md");
    let m = build(
        &dir,
        &out,
        "T42",
        &under(&[("the section of T42", section)]),
        &[],
        "h",
    )
    .unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    assert!(
        !cited.contains("OURS ELEVEN")
            && cited.matches("OURS FIVE").count() == 1
            && cited.matches("OURS SIX").count() == 1
    );
    // the bare "D5's form" and "; D6 (unknown resolves toward main)" carry 451's text only under the line saying they may mean either
    assert!(cited.contains("<!-- feature 451's D5, cited bare; the blocks also name feature 204's D5, so a bare D5 may mean either -->\n**D5 - OURS FIVE.**"));
    assert!(cited.contains("<!-- feature 451's D6, cited bare; the blocks also name feature 204's D6, so a bare D6 may mean either -->\n**D6 - OURS SIX.**"));
    assert!(cited.contains("<!-- feature 204 -->\n- **D5 - `python3 -c` remains a write.**"));
    assert!(cited.contains("<!-- feature 204 -->\n- **D6 - unknown resolves toward main.**"));
    assert!(cited.contains("- **D11**: NOT FOUND - named as house style's"));
    assert!(cited.contains("FR-013**: Performance work goes first."));
    // every other form: a bare number, a requirement of a feature with no such id, a feature with no directory, a list after "and";
    // and the possessives that name this feature's own documents still carry its own decisions
    let body = "## T05\n\n204 D5 holds, and feature 204's D5 and D6; 449 FR-023 and 123 D1 are named; the claims gate's FR-010 too. The plan's D3 and this feature's FR-002 are ours, the reviewed feature's FR-013 too, T31's D11 too; a gate's FR-020 is not; 777 D1 is twice.\n";
    let m = build(&dir, &out, "T05", &under(&[("T05", body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    assert!(!cited.contains("OURS FIVE") && !cited.contains("OURS SIX"));
    assert_eq!(cited.matches("<!-- feature 204 -->").count(), 2);
    assert!(cited.contains("- **FR-023**: NOT FOUND - no feature 449 in this tree"));
    assert!(cited.contains("- **D1**: NOT FOUND - no feature 123 in this tree"));
    assert!(cited.contains("- **FR-010**: NOT FOUND - named as claims gate's"));
    assert!(cited.contains("OURS THREE") && cited.contains("- **FR-002**: Ours."));
    // a task's decision is read from that task's section, never the plan's
    let t31 = "<!-- feature 451 T31 -->\n- **D11**: NOT FOUND - feature 451-x has no T31 section";
    assert!(cited.contains(t31) && !cited.contains("OURS ELEVEN"));
    assert!(cited.contains("- **FR-020**: NOT FOUND - named as gate's"));
    assert!(
        cited.contains("- **FR-013**: Performance work goes first.")
            && !cited.contains("reviewed feature's")
    );
    assert!(cited.contains(
        "- **D1**: NOT FOUND - feature 777 is found twice in this tree: 777-a (open), 777-b (open)"
    ));
    std::fs::create_dir_all(root.join("specs/open/features/449-a")).unwrap();
    std::fs::write(
        root.join("specs/open/features/449-a/spec.md"),
        "- **FR-001**: x\n",
    )
    .unwrap();
    let m = build(
        &dir,
        &out,
        "T06",
        &under(&[(
            "T06",
            "449 FR-023 is cited; the style's FR-013; FR-013 bare.\n",
        )]),
        &[],
        "h",
    )
    .unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    assert!(cited.contains("- **FR-023**: NOT FOUND - feature 449-a holds no FR-023 in its spec.md or that file's parts, plan.md or plan-done.md"));
    assert!(cited.contains("<!-- feature 451's FR-013, cited bare; the blocks also name style's FR-013, so a bare FR-013 may mean either -->\n- **FR-013**: Performance"));
}

// A block citing another feature's requirement does not answer this feature's amendment holding the same id.
#[test]
fn another_feature_s_id_answers_no_amendment_of_this_one() {
    let (_root, dir) = feature();
    let spec = "## Requirements\n\n- **FR-001** x\n\n### Amendment 2 - second\n\n- **FR-023** the amended one\n";
    std::fs::write(dir.join("spec.md"), spec).unwrap();
    std::fs::write(
        dir.join("request.md"),
        "> original\n\n## Amendment 1 (a)\n\n> one\n\n## Amendment 2 (b)\n\n> two\n",
    )
    .unwrap();
    let out = scratch("out");
    let m = build(
        &dir,
        &out,
        "T07",
        &under(&[("T07", "449 FR-023 and FR-001.\n")]),
        &[],
        "h",
    )
    .unwrap();
    assert!(read(m.parent().unwrap(), "request.md").contains("> one"));
}

// An index line is the requirement's first sentence whole, its wrapped lines joined; a sentence past `INDEX_CAP` is cut at a word and
// marked, never cut silently.
#[test]
fn an_index_line_is_carried_whole() {
    let (_root, dir) = feature();
    let spec = "## Requirements\n\n- **FR-009**: `make decide` refuses a plan section whose found-and-left item defers a defect unless it states why the defect is not\n  fixed in this task, its filed task id and its order (\"lands before ...\"); and refuses a section whose fix names a class of defect\n  (every writer, every form, every file of a kind) without a line saying how every instance of the class was found, labeled as an\n  observation with its method.\n- **FR-010**: The three slowest hook suites are split.\n  1. a numbered clause\n- **FR-013**: Performance work goes first:\n  - its first clause\n- **FR-014**: The `a. b` span is code. Its second sentence.\n- **FR-016**: Each kind (e.g. a well) is drawn, cf. the sty. Then more.\n- **FR-017**: A list ... of things is kept, vs. none. More.\n- **FR-018**: A plain word ends here. then the sentence runs on. Then a new one.\n- **FR-030**: Kinds (e.g. `well`) are drawn. More.\n- **FR-031**: A thing (it runs. Here it ends) and more.\n- **FR-015**: word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word.\n\n### FR-020 A heading one\n\nits body\n";
    std::fs::write(dir.join("spec.md"), spec).unwrap();
    let out = scratch("out");
    let m = build(
        &dir,
        &out,
        "T08",
        &under(&[("T08", "nothing cited")]),
        &[],
        "h",
    )
    .unwrap();
    let index = read(m.parent().unwrap(), "spec-index.md");
    assert!(index.starts_with("# Every other requirement, its first sentence on one line (past 420 characters cut at a word and marked [...])\n\n"));
    assert!(index.contains("\n- **FR-009**: `make decide` refuses a plan section whose found-and-left item defers a defect unless it states why the defect is not fixed in this task, its filed task id and its order (\"lands before ...\"); and refuses a section whose fix names a class of defect (every writer, every form, every file of a kind) without a line saying how every instance of the class was found, labeled as an observation with its method.\n"));
    assert!(index.contains("\n- **FR-010**: The three slowest hook suites are split.\n- **FR-013**: Performance work goes first:\n- **FR-014**: The `a. b` span is code. [...]\n"));
    // a `.` before a lowercase word ends no sentence, whatever came before it
    assert!(index
        .contains("\n- **FR-018**: A plain word ends here. then the sentence runs on. [...]\n"));
    // an abbreviation or an ellipsis before a lowercase word ends no sentence
    assert!(index.contains("\n- **FR-016**: Each kind (e.g. a well) is drawn, cf. the sty. [...]\n- **FR-017**: A list ... of things is kept, vs. none. [...]\n"));
    let marked = index
        .lines()
        .find(|l| l.starts_with("- **FR-015**"))
        .unwrap();
    assert!(marked.ends_with(" word [...]") && marked.chars().count() <= 420 + 6);
    assert!(index.contains("\n### FR-020 A heading one\n"));
    // by construction: every line shorter than its requirement's lead paragraph ends marked
    for text in requirements(spec).values().filter_map(Value::as_str) {
        let (line, whole) = (super::super::lead(text), super::super::paragraph(text));
        assert!(line == whole || line.ends_with(" [...]"), "{line}");
    }
    // a line shorter than its lead paragraph always ends marked, whatever ended it: "e.g." before a backtick, a `.` inside an open
    // parenthesis
    assert!(index
        .contains("\n- **FR-030**: Kinds (e.g. [...]\n- **FR-031**: A thing (it runs. [...]\n"));
}

// A number then a task's possessive names that feature's id ("444 T20's FR-043", "433 T01's D3b"): it is carried from that feature or named
// NOT FOUND, never dropped as this feature's.
#[test]
fn a_number_then_a_task_s_possessive_names_that_feature_s_id() {
    let (root, dir) = feature();
    let other = root.join("specs/open/features/444-x");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("spec.md"), "- **FR-043**: THEIRS.\n").unwrap();
    let out = scratch("out");
    let body = "As 444 T20's FR-043 says; 449 T233's FR-005, and D1 and D3 in 999's sections; 204 D5, and FR-002 of feature 999; 123 D9 and FR-003 of feature 999; 123 D8 of the plan's; 433 T01's D3b too; 449 T233's FR-023 and FR-024; 999 T02's FR-001 is ours.\n";
    let m = build(&dir, &out, "T09", &under(&[("T09", body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    // the run stops at ", and D1 and D3 in 999's sections"
    let own = "449 T233's FR-023 and FR-024, and D1 and D3 in 999's sections of T42 and T44.\n";
    let k = build(&dir, &out, "T10", &under(&[("T10", own)]), &[], "h").unwrap();
    let mine = read(k.parent().unwrap(), "spec-cited.md");
    assert!(
        mine.contains("D1 - shared.")
            && mine.contains("D3 - the well.")
            && mine.contains("- **FR-024**: NOT FOUND")
            && !mine.contains("- **D1**: NOT FOUND")
    );
    assert!(cited.contains("<!-- feature 444 -->\n- **FR-043**: THEIRS."));
    // a task's decision is that task's section's
    assert!(cited.contains("<!-- feature 433 T01 -->\n- **D3b**: NOT FOUND"));
    assert!(cited.contains("<!-- feature 449 -->\n- **FR-024**: NOT FOUND"));
    assert!(cited.contains("FR-001 The sty."));
    // a feature number's run stops at a clause naming another source, so 449 is not asked for the D1 the clause gives to 999
    assert!(
        !cited.contains("- **D1**: NOT FOUND")
            && !cited.contains("- **D3**: NOT FOUND")
            && !cited.contains("- **FR-002**: NOT FOUND")
    );
    assert!(
        cited.contains("D1 - shared.")
            && cited.contains("D3 - the well.")
            && cited.contains("FR-002 The well.")
    );
    assert!(
        cited.contains("FR-003 Unrelated")
            && cited.contains("- **D9**: NOT FOUND")
            && cited.contains("- **D8**: NOT FOUND")
    );
}

// Ids inside a clause naming another feature by its number ("FR-010 of feature 134", "spec D1 of feature 207", "FR-025 of 132") are that
// feature's: carried from it or named NOT FOUND, never this feature's same-named id.
#[test]
fn ids_in_a_clause_naming_another_feature_are_that_feature_s() {
    let (root, dir) = feature();
    let other = root.join("specs/open/features/134-x");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("spec.md"), "- **FR-001**: THEIRS.\n").unwrap();
    std::fs::write(
        other.join("plan.md"),
        "**D1 - their baseline.** The last full run.\n",
    )
    .unwrap();
    let out = scratch("out");
    let cited_of = |task: &str, body: &str| {
        let m = build(&dir, &out, task, &under(&[(task, body)]), &[], "h").unwrap();
        read(m.parent().unwrap(), "spec-cited.md")
    };
    // a bare id, then the clause, in the shapes real plans write
    let bare = cited_of("T11", "A second serialization (FR-001 of feature 134); the baseline (spec D1 of feature 134); FR-002 of 132.\n");
    assert!(bare.contains("<!-- feature 134 -->\n- **FR-001**: THEIRS."));
    assert!(bare.contains("<!-- feature 134 -->\n**D1 - their baseline.**"));
    assert!(bare
        .contains("<!-- feature 132 -->\n- **FR-002**: NOT FOUND - no feature 132 in this tree"));
    assert!(
        !bare.contains("The sty.") && !bare.contains("D1 - shared.") && !bare.contains("its lane")
    );
    // a number's run cut at a clause naming another feature: the part after the cut is the clause's
    let cut = cited_of("T12", "449 T233's FR-003, and D3 in 134's sections.\n");
    assert!(cut.contains("<!-- feature 449 -->\n- **FR-003**: NOT FOUND"));
    assert!(cut.contains("<!-- feature 134 -->\n- **D3**: NOT FOUND - feature 134-x holds no D3"));
    assert!(!cut.contains("Something else") && !cut.contains("the well."));
    // this feature's run cut so: its own ids carried, the clause's taken from the clause's feature
    let own = cited_of("T13", "999's FR-001, FR-003, and D1 in 134's sections.\n");
    assert!(own.contains("The sty.") && own.contains("Something else"));
    assert!(
        own.contains("<!-- feature 134 -->\n**D1 - their baseline.**")
            && !own.contains("D1 - shared.")
    );
    // a clause naming this feature is its own: carried, unmarked
    let mine = cited_of("T14", "D3 and FR-002 of feature 999.\n");
    assert!(mine.contains("D3 - the well.") && mine.contains("its lane") && !mine.contains("<!--"));
}

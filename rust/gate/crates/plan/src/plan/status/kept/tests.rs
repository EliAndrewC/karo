use karo_gate_core::ci::fixtures::{plan_files, task_files};
use serde_json::{json, Value};

use super::super::super::history::History;
use super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::super::tests::{feature_at, git, repo};
use super::super::delta_keys;
use super::*;
use karo_records::features::review_record;

const PLAN: &str = "# p\n\n## Shared\n\nthe well\n\n## D3 - a rule\n\nz\n\n## D4 - another\n\ny\n\n### T05 the bath\n\n- a tub\n";

fn at(key: &str) -> String {
    let all = blocks(PLAN);
    block_digest(&all.iter().find(|(k, ..)| k == key).unwrap().1)
}

fn on(sha: &str, verdict: &str) -> Value {
    json!({"sha256": sha, "verdict": verdict})
}

// Catches a verdict given in one tree unseen in the next, and one given on another text of a block taken for this plan's.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn each_tree_reads_the_verdict_on_the_text_it_holds() {
    let root = repo();
    let tree = json!({
        "blocks": {"## Shared": on(&at("## Shared"), "CLEAR")},
        "tasks": {"T08": {"as": "procedure", "verdict": "CLEAR"}},
    });
    let bath = json!({"verdict": "CLEAR", "section_sha256": digest(task_sections(PLAN)["T05"].as_bytes())});
    let dir = feature_at(&root, Some(PLAN), Some(&tree), "243-x");
    task_files(&dir, "- [ ] T05 a\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "develop"]);
    let own = json!({
        "blocks": {
            "preamble": on(&at("preamble"), "CLEAR"),
            "## Shared": on(&at("## Shared"), "BLOCKED"),
            "## D4 - another": on("another text", "BLOCKED"),
            "## D7 - in another tree": on("d7", "CLEAR"),
        },
        "tasks": {"T09": {}},
        "earlier": {
            "blocks": {
                "## D4 - another": [on("a third", "BLOCKED"), on(&at("## D4 - another"), "CLEAR")],
                "## D3 - a rule": [on(&at("## D3 - a rule"), "CLEAR")],
            },
            "tasks": {"T05": [bath]},
        },
        "block_reviews": [{"verdict": "BLOCKED"}],
        "process_rules": {"T05": {}},
        "rule_rounds": [{}],
        "second_reads": {"T05": {}},
        "second_plan_reads": {"T05": {"verdict": "CLEAR"}},
    });
    let path = review_record::path(&dir);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, own.to_string()).unwrap();
    let read = super::super::super::once::record(&dir);
    assert_eq!(read["blocks"]["## D4 - another"]["verdict"], "CLEAR");
    assert_eq!(read["blocks"]["## D3 - a rule"]["verdict"], "CLEAR");
    assert_eq!(read["blocks"]["## Shared"]["verdict"], "BLOCKED");
    assert_eq!(read["tasks"]["T05"]["verdict"], "CLEAR");
    assert_eq!(read["tasks"]["T09"], json!({}));
    assert!(read["tasks"].get("T08").is_none());
    // the fields no judge of a text asks are not copied: the record as it is written has them
    // Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
    let fields: Vec<&String> = read.as_object().unwrap().keys().collect();
    assert_eq!(fields, ["blocks", "tasks", "second_plan_reads"]);
    let as_written = super::super::super::once::written_record(&dir);
    assert_eq!(as_written["block_reviews"], own["block_reviews"]);
    // the block another tree added is no removal of this one's; one this tree's own commit held is
    let owed = || delta_keys(&dir, &History::new(&dir.join("plan.md"), "HEAD"));
    assert_eq!(owed(), ["## Shared"]);
    let cut = PLAN.replace("## D4 - another\n\ny\n\n", "");
    plan_files(&dir, cut);
    assert_eq!(owed(), ["(removed) ## D4 - another", "## Shared"]);
}

// Catches a checked-in `plan-review.json` beside the plan read as the feature's review where no record stands outside git.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn a_checked_in_record_is_not_read_at_the_tree() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "243-x");
    std::fs::write(dir.join(review_record::FILE), "{\"blocks\": {}}").unwrap();
    assert_eq!(reviewed(&dir).as_ref(), &None);
}

// Catches a record read through its plan where nothing asks it, one that is no JSON hidden, and a map the record lacks.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn a_record_alone_is_read_as_it_is() {
    let unasked = || -> [Rc<String>; 2] { unreachable!("no other entry to give way to") };
    let text = |s: &str| Some(s.to_owned());
    assert_eq!(at_texts(None, unasked), None);
    assert_eq!(at_texts(text("own"), unasked), Some(Err("own".to_owned())));
    assert_eq!(at_texts(text("{ }"), unasked), Some(Ok(Rc::new(json!({})))));
    let plan = || [PLAN, ""].map(|t| Rc::new(t.to_owned()));
    let shared = on(&at("## Shared"), "CLEAR");
    let own = json!({"earlier": {"blocks": {"## Shared": [shared.clone()]}}});
    let read = at_texts(text(&own.to_string()), plan).unwrap().unwrap();
    assert_eq!(read["blocks"], json!({"## Shared": shared}));
    // an entry kept in another form is none to take
    let own = json!({"blocks": {}, "earlier": {"blocks": {"## Shared": "CLEAR"}, "tasks": []}});
    let read = at_texts(text(&own.to_string()), plan).unwrap().unwrap();
    assert_eq!(read.as_ref(), &json!({"blocks": {}}));
}

// Catches a BLOCKED verdict on the feature plan's preamble read as one on every task's section, which refused each small change.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_blocked_preamble_blocks_no_task_s_section() {
    let root = repo();
    let record = json!({"blocks": {"preamble": on("old", "BLOCKED")}, "tasks": {}});
    let dir = feature_at(&root, Some(PLAN), Some(&record), "243-x");
    let section = &task_sections(PLAN)["T05"];
    assert_eq!(super::super::small_blocked(&dir, "T05", section), None);
}

// Catches the record, 12 MB for the standalone tasks, parsed again by each question that one tick asks of it; and a record that is no JSON no longer said by its text.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn a_held_call_parses_the_record_once_for_every_question() {
    let root = repo();
    let blocked = json!({"blocks": {"### T05 the bath": on("old", "BLOCKED")}, "tasks": {}});
    let dir = feature_at(&root, Some(PLAN), None, "243-x");
    let path = review_record::path(&dir);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, blocked.to_string()).unwrap();
    let section = &task_sections(PLAN)["T05"];
    PARSES.set(0);
    super::super::super::once::held_reads(|| {
        assert!(super::super::owed_for(&dir, &["T05"]).is_some());
        assert!(super::super::owed(&dir).is_some());
        assert!(super::super::small_blocked(&dir, "T05", section).is_some());
        let second = super::super::super::second::owed(&dir, "T05", Some(section));
        assert_eq!(second, None);
        assert_eq!(super::super::super::once::record(&dir).as_ref(), &blocked);
        // none of these asks is of the whole record
        // Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
        assert_eq!(PARSES.get(), 0);
        let own = super::super::super::once::written_record(&dir);
        assert_eq!(own.as_ref(), &blocked);
    });
    assert_eq!(PARSES.get(), 1);
    std::fs::write(&path, "no json").unwrap();
    assert_eq!(reviewed(&dir).as_ref(), &Some(Err("no json".to_owned())));
    assert!(super::super::owed(&dir).unwrap().1.contains("is not JSON"));
}

// Catches a verdict that a held call has written and its next reader does not see: `make decide` clears a mended rule, then asks whether that
// rule is still owed its review. No record reads as null.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn a_record_written_in_a_held_call_is_read_again() {
    use super::super::super::once::{held_reads, record, written_record};
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "243-x");
    let own = json!({"tasks": {"T05": {"verdict": "CLEAR"}}});
    held_reads(|| {
        assert_eq!(written_record(&dir).as_ref(), &Value::Null);
        assert_eq!(record(&dir).as_ref(), &json!({}));
        super::super::super::record::store(&dir, &json!({}), &own).unwrap();
        assert_eq!(written_record(&dir)["tasks"], own["tasks"]);
        assert_eq!(record(&dir)["tasks"], own["tasks"]);
    });
}

// Catches a field cut short or run into the next, by a quote, a brace or a comma inside a text; and a text that is no JSON object read as one.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn a_record_is_cut_at_its_fields() {
    let own = json!({"a \"b\"": "x}, \\\" {", "n": -1.5, "none": null, "all": [{"k": "]"}, []], "o": {"p": {}}, "tasks": {"T1": {"a": "}"}, "T2": {"b": [2]}}});
    for text in [
        own.to_string(),
        format!("\n{}\n", serde_json::to_string_pretty(&own).unwrap()),
    ] {
        let value = |at: &Range<usize>| serde_json::from_str::<Value>(&text[at.clone()]).unwrap();
        let cut = Cut::of(text.clone()).fields.unwrap();
        let read = cut.iter().map(|(name, p)| (name.clone(), value(&p.at)));
        assert_eq!(Value::Object(read.collect()), own);
        // a map read by its entries is cut at them
        let (_, tasks) = cut.iter().find(|(name, _)| name == "tasks").unwrap();
        let within = tasks.within.as_ref().unwrap();
        assert_eq!(value(&within[1].1.at), own["tasks"]["T2"]);
    }
    assert!(Cut::of(" { } ".to_owned()).fields.unwrap().is_empty());
    for no_object in [
        "",
        "[1]",
        "{",
        "{1: 2}",
        "{\"a\"}",
        "{\"a\": }",
        "{\"a\": 1",
        "{\"a\": 1,}",
        "{\"a\": 1} 2",
        "{\"a\": 1 \"b\": 2}",
        "{\"tasks\": {\"T1\"}}",
    ] {
        let held = Cut::of(no_object.to_owned()).fields.is_none();
        assert!(held, "{no_object}");
    }
}

// Catches a reader of a few entries that parses the whole record for them, is given another task's, or finds none where the record is no object.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn a_reader_of_few_entries_is_given_those_alone() {
    use super::super::super::once::written_of;
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "243-x");
    let path = review_record::path(&dir);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let asked = [
        ("process_rules", Some("T05")),
        ("rule_rounds", None),
        ("second_reads", None),
    ];
    assert_eq!(written_of(&dir, &asked).as_ref(), &Value::Null);
    let own = json!({
        "tasks": {"T05": {}},
        "process_rules": {"T04": {"verdict": "BLOCKED"}, "T05": {"verdict": "CLEAR"}},
        "rule_rounds": [{"task": "T04"}],
    });
    std::fs::write(&path, own.to_string()).unwrap();
    PARSES.set(0);
    let few =
        json!({"process_rules": {"T05": {"verdict": "CLEAR"}}, "rule_rounds": [{"task": "T04"}]});
    assert_eq!(written_of(&dir, &asked).as_ref(), &few);
    assert_eq!(PARSES.get(), 0);
    // a field of another form is given as it is
    std::fs::write(&path, "{\"process_rules\": [1]}").unwrap();
    assert_eq!(written_of(&dir, &asked)["process_rules"], json!([1]));
    std::fs::write(&path, "[1]").unwrap();
    assert_eq!(written_of(&dir, &asked).as_ref(), &json!([1]));
}

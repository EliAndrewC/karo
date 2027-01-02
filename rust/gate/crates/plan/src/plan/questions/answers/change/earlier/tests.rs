// What `make plan-section` shows of the earlier attempts at a task's rule.

use karo_gate_core::ci::fixtures::{plan_files, put, task_files};
use karo_os::tempdir::TempDir;

use super::super::super::super::super::rule_history::ENTRY_FORM;
use super::super::super::super::super::show::show;
use super::super::tests::{block, WHOLE};

// What `make plan-section` prints of T07 of the tree `at`, its box `mark`, its rule `field` and its section the six answered as `said`.
fn printed(at: &TempDir, (mark, field): (&str, &str), said: [&str; 6]) -> String {
    let dir = at.join("specs/open/features/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    let line = format!("- [{mark}] T07 [kind: local/tooling] [rule: {field}] a\n");
    task_files(&dir, format!("# Tasks\n\n{line}"));
    plan_files(&dir, format!("# Plan\n{}", block(said)));
    show(&dir, "T07", false, false)
}

const SHOWN: &str = "WHAT WAS TRIED BEFORE";

// Would catch a builder shown its task with no word of the earlier attempts at its rule, its own entry among them, the decision's others
// counted wrong, an attempt cut from its `Reopens` line, or the list printed again once question 2 is answered.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn a_task_is_shown_with_what_was_tried_before_at_its_rule_until_it_is_answered() {
    let tree = TempDir::new("change-earlier");
    let mut open = WHOLE;
    open[1] = "<what you saw>";
    let rule = (" ", "serves A.one; serves B.two");
    let said = printed(&tree, rule, open);
    assert!(said.contains("A.one: NOT READ, no history"), "{said}");
    let own = "## Mine (999 T07)\n\n`one`\n\n";
    let tried = "## Tried (S5)\n\n`one`\n- **Reopens**: a case.\n\n## Beside (S6)\n";
    put(&tree, "docs/process/A/history.md", &format!("{own}{tried}"));
    let said = printed(&tree, rule, open);
    let first = "A.one: 1 to read first; 1 more in its decision, which `make decide` shows\n- A: Tried (S5) [whole] docs/process/A/history.md:5\n`one`\n- **Reopens**: a case.\nB.two: 0 to read first; 0 more";
    assert!(said.contains(first), "{said}");
    assert!(!printed(&tree, rule, WHOLE).contains(SHOWN));
    assert!(!printed(&tree, ("x", rule.1), open).contains(SHOWN));
}

// Would catch a task whose field names no rule yet left with no word of the history, and one that has said why it names none shown one.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn a_rule_not_settled_is_asked_for_and_none_is_shown_nothing() {
    let tree = TempDir::new("change-earlier-unsettled");
    let mut open = WHOLE;
    open[1] = "";
    let said = printed(&tree, (" ", "unsettled"), open);
    assert!(said.contains("==> T07: its field `rule` names no rule yet"));
    let said = printed(&tree, (" ", "none: a file split alone"), open);
    assert!(!said.contains(SHOWN) && !said.contains("names no rule yet"));
}

// Would catch a builder sent to the card for the rule's words or to an `ident.json` for the form of a trigger, the share of past cases asked of
// a rule only served, a citation, an entry or a clock field left for the first red run to tell, and entries shown whole without end, or one past the room left out where it should stand by its heading.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn the_rule_its_entries_and_the_trigger_s_form_are_shown_whole_within_the_room() {
    let tree = TempDir::new("change-earlier-whole");
    let mut open = WHOLE;
    open[1] = "";
    put(
        &tree,
        "docs/process/A/CLAUDE.md",
        "x\n\n- `one`: its words,\n  wrapped.\n",
    );
    let long = "word ".repeat(1_100);
    let of = |day: &str| {
        format!("## Of {day} (2026-12-{day})\n\n`one` {long}\n- **Reopens**: never.\n\n")
    };
    put(&tree, "docs/process/A/history.md", &(of("01") + &of("02")));
    let said = printed(&tree, (" ", "changes A.one"), open);
    assert!(said.contains("- A: Of 02 (2026-12-02) [whole]"), "{said}");
    assert!(said.contains(
        "- A: Of 01 (2026-12-01) [names the rule] docs/process/A/history.md:1\n  Reopens: never.\n"
    ));
    assert!(said.contains("Its card says: its words, wrapped.\n"));
    let owes = "naming 999 T07 in each rule's history.md; the line `PROCESS: A.one` above";
    assert!(said.contains(owes) && said.contains("\"clock\": <true for a time"));
    let form = "\"task\": \"F999.T07\", \"rule\": \"one\", \"past_cases\"";
    assert!(said.contains(form) && said.contains("docs/process/A/ident.json"));
    assert!(!printed(&tree, (" ", "serves A.one"), open).contains("past_cases"));
}

// Would catch a builder left to open its rule's pages to learn where the entry, the trigger and the rule's words go; a command given for a page
// that is not there or a list it would break; the form of an entry left out, or given again for each history; and the trigger asked of a second rule, or one history named twice.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn the_places_to_write_are_given_as_commands_that_open_no_page() {
    let tree = TempDir::new("change-earlier-place");
    let mut open = WHOLE;
    open[1] = "";
    let rules = (" ", "changes A.one; serves A.two; serves B.three");
    assert!(!printed(&tree, rules, open).contains("WHERE TO WRITE"));
    put(
        &tree,
        "docs/process/A/CLAUDE.md",
        "x\n\n- `one`: its words,\n  wrapped.\n- `two`: more.\n",
    );
    put(&tree, "docs/process/A/history.md", "## Tried (S5)\n");
    put(&tree, "docs/process/B/history.md", "## Other (S6)\n");
    let inline = "{\"triggers\": [{\"kind\": \"x\"}]}\n";
    put(&tree, "docs/process/A/ident.json", inline);
    assert!(!printed(&tree, rules, open).contains("sed -i"));
    let ident = "{\n  \"triggers\": [\n    {\"kind\": \"x\"}\n  ]\n}\n";
    put(&tree, "docs/process/A/ident.json", ident);
    put(&tree, "docs/process/B/ident.json", ident);
    let said = printed(&tree, rules, open);
    let places = said.split("WHERE TO WRITE").nth(1).unwrap();
    assert_eq!(
        places.matches("cat >> docs/process/A/history.md").count(),
        1
    );
    assert_eq!(
        places.matches("cat >> docs/process/B/history.md").count(),
        1
    );
    assert_eq!(places.matches(ENTRY_FORM).count(), 1);
    assert!(places.contains("lines 3-4 of docs/process/A/CLAUDE.md"));
    assert!(places.contains("lines 5-5 of docs/process/A/CLAUDE.md"));
    assert_eq!(places.matches("sed -i").count(), 1);
    // the command as it is printed, run on the page
    put(&tree, "mine", "    {\"kind\": \"looks\"},\n");
    let command = places.split('`').find(|c| c.starts_with("sed")).unwrap();
    let command = command.replace("<the file>", "mine");
    let ran = std::process::Command::new("bash")
        .args(["-c", &command])
        .current_dir(&*tree)
        .status();
    assert!(ran.unwrap().success());
    let text = std::fs::read_to_string(tree.join("docs/process/A/ident.json")).unwrap();
    let read: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(read["triggers"][0]["kind"], "looks");
}

// Would catch a feature's task written into its trigger with a space, which no reading of the triggers takes.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn the_trigger_s_form_names_a_feature_s_task_by_one_word() {
    let named = super::Named {
        way: super::Way::Serves,
        ident: "A".to_owned(),
        rule: "one".to_owned(),
        sentence: String::new(),
    };
    assert!(super::form("529 T05", &named).contains("F529.T05"));
    assert!(super::form("S12", &named).contains("S12"));
}

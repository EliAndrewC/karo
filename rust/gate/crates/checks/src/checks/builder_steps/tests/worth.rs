// Whether a step pays for itself, weighed by a program from its row's figures.

use serde_json::{json, Value};

use super::super::{list, readers, worth};
use super::{answered, git, told, World};

const STEP: &str = "builder-done: apply";

// The list with the row of [`STEP`] at 3 minutes a day where `develop` has 1, and `set` put on it.
fn with(w: &World, set: &[(&str, Value)]) {
    let mut rows = w.rows();
    rows[1] = row(set);
    w.list(&rows);
}

fn row(set: &[(&str, Value)]) -> Value {
    let mut row = answered(STEP, 3.0);
    for (k, v) in set {
        row[*k] = v.clone();
    }
    row
}

fn faults(count: u32, days: u32, from: &str) -> (&'static str, Value) {
    let f = json!({"what": "w", "count": count, "days": days, "when": "without", "min_each": 2.5, "from": from});
    ("faults", f)
}

// The eight steps of S2582 stand behind these cases: a row that counts nothing, a fault seen once, a count that its source does not hold, and a price
// over what it saves were each adopted by one reader and refused by another.
// Asserts BUILDER_STEP_WEIGHED.worth_weighed, BUILDER_STEP_WEIGHED.own_page_told.
#[test]
fn a_step_whose_figures_do_not_pay_is_filed_with_no_reader_asked() {
    // the list itself is read as a file that holds both numbers
    let read = |f: &str| match f {
        "docs/more.md" => Some("1 of 2.5; 1,200 of 2.5.\n".to_owned()),
        "docs/counted.md" | super::LIST => Some("4 faults of 2.5 minutes each\n".to_owned()),
        _ => None,
    };
    let page = json!(10_000);
    for (set, want) in [
        (vec![("faults", Value::Null)], "does not say what it saves"),
        (
            vec![("faults", json!({"what": " ", "count": 4}))],
            "does not say what it saves",
        ),
        (vec![("bytes", page.clone())], "a page its \"runs_day\""),
        // the 325 refused filings of common-end.md, whose readers were told the form
        (
            vec![(
                "faults",
                json!({"what": "w", "count": 4, "days": 1, "when": "despite", "min_each": 2.5, "from": "docs/counted.md"}),
            )],
            "came despite it",
        ),
        (vec![faults(1, 1, "docs/more.md")], "a fault seen once"),
        (vec![faults(5, 1, "docs/counted.md")], "does not hold both"),
        (vec![faults(4, 1, "docs/none.md")], "does not hold both"),
        (vec![faults(4, 1, super::LIST)], "does not hold both"),
        (
            vec![faults(4, 4, "docs/counted.md")],
            "takes builders 3.0 minutes a day and saves them 2.5",
        ),
        // 10,000 bytes at 300 briefs a day are 14.6 minutes, whatever its row says
        (
            vec![("bytes", page.clone()), ("runs_day", json!(300))],
            "takes builders 14.6 minutes a day and saves them 10.0",
        ),
    ] {
        let said = worth::refusal(&row(&set), &read).unwrap_or_default();
        assert!(said.contains(STEP) && said.contains(want), "{want}: {said}");
    }
    let shown = [("waited", json!("parallel")), ("shown", json!("s"))];
    let beside = [&shown[..], &[faults(4, 40, "docs/counted.md")]].concat();
    for set in [
        vec![],
        vec![faults(1200, 900, "docs/more.md")],
        vec![("bytes", page), ("runs_day", json!(100))],
        // beside the work it holds nobody up
        beside,
    ] {
        assert_eq!(worth::refusal(&row(&set), &read), None);
    }
    // the check files the refusal, the change that adds the row is told it, and no reader is asked; one that pays goes to a reader
    let w = World::new("steps-worth");
    git(w.root(), &["checkout", "-q", "--detach"]);
    let want = "takes builders 3.0 minutes a day and saves them 2.5";
    with(&w, &[faults(4, 4, "docs/counted.md")]);
    w.filed(&[STEP, want]);
    let said = told(&w);
    assert!(said.contains(want) && said.lines().count() == 1, "{said}");
    git(w.root(), &["commit", "-qam", "a row"]);
    assert!(readers::unread(w.root(), "HEAD").is_empty());
    git(w.root(), &["reset", "-q", "--hard", "develop"]);
    with(&w, &[faults(4, 1, "docs/counted.md")]);
    w.filed(&["no reader has adopted"]);
    assert_eq!(told(&w), "");
}

// Would catch a reader left to look for the row by itself, one told of figures or of an earlier verdict that are not its to judge, and a step once taken
// out that it is not told of.
// Asserts BUILDER_STEP_WEIGHED.worth_weighed.
#[test]
fn a_reader_is_told_what_its_two_questions_turn_on_and_no_more() {
    let w = World::new("steps-shown");
    let row = r#"{"step":"builder-done: apply","does":"d","catches":"c","faults":{"what":"w","count":4}}"#;
    let want = format!(
        "What their rows say:\n{row}\nThe steps that are out:\n- builder-checks: rust lint: d\nThe steps that stand:\n"
    );
    let said = readers::shown(w.root(), "HEAD", &[STEP]);
    let stand = said.strip_prefix(&want).unwrap_or_default();
    assert!(
        stand.contains("- brief: d\n") && !stand.contains(STEP),
        "{said}"
    );
    let how = "Read a file by `git show HEAD:<path>`: this tree may be older.";
    assert!(stand.ends_with(how), "{said}");
}

// Would catch a step the GM ruled stays being filed to be taken out for its cost, sent to a reader, or left dear with no task to cheapen it.
// Asserts BUILDER_STEP_WEIGHED.worth_weighed.
#[test]
fn a_step_the_gm_ruled_stays_is_asked_only_for_the_task_that_cheapens_it() {
    let read = |_: &str| Some("4 faults of 2.5 minutes each\n".to_owned());
    let open = |id: &str| id == "T2";
    let his = ("returned", json!("the GM 2027-01-01: \"it stays\""));
    let refused = (
        "judged",
        json!({"verdict": "refuse", "by": "r1", "key": "other"}),
    );
    let dear = row(&[faults(4, 4, "docs/counted.md"), his.clone(), refused]);
    assert!(worth::ruled(&dear) && !worth::ruled(&row(&[])));
    let said = worth::uncheapened(&dear, &read, &open).unwrap_or_default();
    assert!(said.contains(STEP) && said.contains("\"task\""), "{said}");
    let mut named = dear.clone();
    named["task"] = json!("T2");
    assert_eq!(worth::uncheapened(&named, &read, &open), None);
    let paying = row(&[faults(4, 1, "docs/counted.md"), his]);
    assert_eq!(worth::uncheapened(&paying, &read, &open), None);
    // the ask alone is filed, and neither a reader nor the builder's note has anything of the row
    let (rows, before) = ([dear], [answered(STEP, 1.0)]);
    let mut found = list::Found::default();
    let moves = || -> Vec<Value> { Vec::new() };
    list::verdicts(
        std::path::Path::new("/nowhere"),
        &rows,
        &before,
        &moves,
        &mut found,
    );
    assert!(
        found.filed.len() == 1 && found.filed[0].1.contains("\"task\""),
        "{:?}",
        found.filed
    );
    assert!(list::told_refused(&rows, &before, &read).is_empty());
    assert!(readers::unread_of(&rows, &before, &read).is_empty());
}

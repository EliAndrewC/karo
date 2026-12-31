// The labels a filing is given: worked out where its files or its opening clause settle them, else asked.

use super::asks::{by_hand, laid, last, ANSWERS};
use super::own_file::AGAIN;

// A title whose description alone names a label's thing.
const PASSING: &str = "a hook is told twice";

// Would catch: a label not written, one guessed from a passing word, a question where the files settle it, one asked of a task that names
// no label's thing, an answer lost, and a word that is no label taken.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn a_filing_s_labels_are_worked_out_or_asked() {
    let (_dir, root) = laid("labels-filed");
    crate::held::labels_put(&root);
    let file = |title: &str, files: &'static str, labels: &'static str| {
        let mut env = ANSWERS.to_vec();
        env.retain(|(k, _)| *k != "TASK_DESCRIPTION");
        let seen = if title == PASSING {
            "seen on the status line"
        } else {
            "why"
        };
        env.extend([("TASK_FILES", files), ("TASK_LABELS", labels), AGAIN]);
        env.push(("TASK_DESCRIPTION", seen));
        let said = by_hand(&root, &["--form", "file"], title, &env);
        let at = said.stdout.split(" filed in ").nth(1);
        let text =
            at.map(|rel| std::fs::read_to_string(root.join(rel.lines().next().unwrap())).unwrap());
        (text.unwrap_or_default(), said)
    };
    let field = |text: &str| {
        let own = text.lines().find(|l| l.starts_with("labels: "));
        own.unwrap_or_default().to_owned()
    };
    let page = "the ttt page names the day";
    assert_eq!(field(&file(page, "", "").0), "labels: ttt");
    assert_eq!(field(&file("a plain wish", "", "").0), "");
    let (_, asked) = file(PASSING, "", "");
    assert_eq!(asked.code, 2, "{}", asked.stdout);
    assert!(
        asked.stderr.contains("is the task about that"),
        "{}",
        asked.stderr
    );
    assert!(last(&asked).contains("LABELS="), "{}", asked.stderr);
    let (touching, said) = file(PASSING, ".settings/status-line.jinja", "");
    assert_eq!(field(&touching), "labels: status-line", "{}", said.stderr);
    assert_eq!(field(&file(PASSING, "", "none").0), "labels: none");
    let two = file("the status line shows the ttt", "", "ttt,status-line").0;
    assert_eq!(field(&two), "labels: ttt, status-line");
    let (_, no) = file(page, "", "tt");
    assert!(
        no.code == 2 && no.stderr.contains("`tt`, which is no label"),
        "{}",
        no.stderr
    );
}

// Would catch: the field that a SECTION= file's own header gives written twice, or not held to the labels there are.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn a_drafted_field_stands() {
    let (_dir, root) = laid("labels-drafted");
    crate::held::labels_put(&root);
    let env = |_: &str| None;
    let asked =
        |drafted| super::super::label::asked(&root, "the ttt page", Some(drafted), (&env, true));
    assert_eq!(asked("status-line"), Ok(String::new()));
    assert!(asked("gone").unwrap_err().contains("`gone`"));
}

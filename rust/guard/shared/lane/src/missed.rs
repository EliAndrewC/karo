// The record of what our question lists let through, one row a miss, which two sides write: the escalation guard, where the GM had to
// correct something (`escalation_hooks/miss.rs`, whose head names a row's fields), and the hand-in, where a serious bug got past the checks.
// The builder that mends such a bug knows its cause, so its message says which question should have caught it, on a line [`LINE`].
//
// A question is named by its page and its number. Where no list asks it yet it is `new-<a few words>`, and its misses are counted under
// that name until there are enough to add it.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question

use std::io::Write as _;
use std::path::Path;

use serde_json::Value;

use crate::owed_due::locked;

// The record, in the clone's common git directory.
pub const FILE: &str = "karo-question-misses.jsonl";
// Where the lists' pages stand.
pub const LISTS: &str = "docs/process/question-lists";
// What a row that a bug opened says in its field `from`; a correction of the GM's has none.
pub const BUG: &str = "bug";
// How the message of a serious bug's mend opens the line that names the question.
pub const LINE: &str = "Missed by: ";
const NEW: &str = "new-";

fn plain(name: &str) -> bool {
    let fits = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
    !name.is_empty() && name.bytes().all(fits)
}

// Whether `q` names a question that no list asks yet.
#[must_use]
pub fn is_new(q: &str) -> bool {
    q.strip_prefix(NEW).is_some_and(plain)
}

// Why question `q` of `list` is none of the lists in the tree at `root`.
//
// # Errors
// A page that is not there, or a number that names no question of it.
pub fn known(root: &Path, list: &str, q: &str) -> Result<(), String> {
    let text = if plain(list) {
        std::fs::read_to_string(root.join(LISTS).join(format!("{list}.md"))).unwrap_or_default()
    } else {
        String::new()
    };
    let head = format!("## {q}. ");
    if text
        .lines()
        .any(|l| l.starts_with(&head) || (is_new(q) && l.starts_with("| # |")))
    {
        return Ok(());
    }
    Err(format!("LIST=\"{list}\" Q=\"{q}\" is no question of {LISTS}/: LIST= is a page's name there, as hooks, and Q= the number of its question, or new-<two or three words> where no list asks it yet"))
}

// The question the message `msg` names on its line [`LINE`], as its page, its number and why it did not catch the bug; None where the line
// says `none`.
//
// # Errors
// No such line, or one that names no question or no reason.
pub fn said(root: &Path, msg: &str) -> Result<Option<(String, String, String)>, String> {
    let line = msg.lines().find_map(|l| l.strip_prefix(LINE));
    let (what, why) = line.and_then(|l| l.split_once(": ")).unwrap_or_default();
    // FLOOR OF NO ESCAPE: the reason on a commit message's line of the question that missed a bug
    if why.split_whitespace().count() < 2 {
        return Err("no such line stands in MSG with a reason of two words or more".to_owned());
    }
    if what == "none" {
        return Ok(None);
    }
    let (list, q) = what.split_once(' ').unwrap_or_default();
    known(root, list, q)?;
    Ok(Some((list.to_owned(), q.to_owned(), why.trim().to_owned())))
}

// Adds `row` to the record under `common`; whether it was written.
#[must_use]
pub fn add(common: &Path, row: &Value) -> bool {
    locked(common, || {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(common.join(FILE));
        file.and_then(|mut f| f.write_all(format!("{row}\n").as_bytes()))
            .is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use karo_os::tempdir::TempDir;

    // Catches a line with no reason, a question there is not, or a page outside the lists taken for an answer, and `none` refused.
    // Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
    #[test]
    fn a_mend_s_message_names_the_question_that_should_have_caught_the_bug() {
        let d = TempDir::new("missed-said");
        std::fs::create_dir_all(d.join(LISTS)).unwrap();
        let page = "# Hooks\n\n| # | The question | New |\n|---|---|---|\n\n## 2. Is it right?\n";
        std::fs::write(d.join(LISTS).join("hooks.md"), page).unwrap();
        let ask = |line: &str| said(&d, &format!("S1: a mend\n\n{line}\n\nDecisions: none"));
        let named = |q: &str| {
            Ok(Some((
                "hooks".to_owned(),
                q.to_owned(),
                "it was not asked".to_owned(),
            )))
        };
        assert_eq!(ask("Missed by: hooks 2: it was not asked"), named("2"));
        assert_eq!(
            ask("Missed by: hooks new-who-waits: it was not asked"),
            named("new-who-waits")
        );
        assert_eq!(ask("Missed by: none: a test catches it"), Ok(None));
        for line in [
            "",
            "Missed by: none",
            "Missed by: none: no",
            "Missed by: hooks: it was not asked",
            "Missed by: hooks 3: it was not asked",
            "Missed by: ../hooks 2: it was not asked",
            "Missed by: hooks new-: it was not asked",
        ] {
            assert!(ask(line).is_err(), "{line}");
        }
    }

    // Catches a row that takes another's place, and one said to be written that was not.
    // Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
    #[test]
    fn a_row_is_added_after_those_that_stand() {
        let d = TempDir::new("missed-add");
        let row = |n: u8| serde_json::json!({ "n": n });
        assert!(add(&d, &row(1)) && add(&d, &row(2)));
        let text = std::fs::read_to_string(d.join(FILE)).unwrap();
        assert_eq!(text, "{\"n\":1}\n{\"n\":2}\n");
        assert!(!add(&d.join("none"), &row(3)));
    }
}

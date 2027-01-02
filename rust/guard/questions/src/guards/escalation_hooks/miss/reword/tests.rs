// The record, the lists' pages, and `git` and `make` as the test has them answer.

use std::cell::RefCell;
use std::rc::Rc;

use karo_hooks::protocol::Reply;
use karo_os::tempdir::TempDir;
use karo_os::testkit;
use serde_json::{json, Value};

use super::super::{cli, file, rows, write_rows};
use super::{HISTORY, INDEX};

const HOOKS: &str = "docs/process/question-lists/hooks.md";
const PAGE: &str = "# Hooks\n\nThese two questions.\n\n| # | The question | New |\n|---|---|---|\n| 1 | Is it needed? | yes |\n| 2 | Is it right? | yes |\n\n## 1. Is it needed?\n\nOne.\n\n## 2. Is it right?\n\nTwo.\n";
const SINCE: &str = "2026-01-01T00:00:00Z";
const SECOND: &str = "## 2. Is it right?\n\nTwo, said clearly.\n";
const ADDED: &str = "| Who waits? | yes |\n## Who waits?\n\n- **SETTLED BY**: a name.\n- **DEEPER WHEN**: none.\n- **From**: rows 1 and 2.\n";

struct World {
    d: TempDir,
    made: Rc<RefCell<Vec<String>>>,
}

// One row a miss: whether a bug opened it, its question, and what it was sent to.
fn row((bug, q, sent): (bool, &str, &str)) -> Value {
    let mut row = json!({"utc": SINCE, "state": "named", "words": "Why?", "work": "a hook", "list": "hooks", "q": q, "why": "it was not asked", "answered": "2026-02-01T00:00:00Z"});
    if bug {
        row["from"] = json!("bug");
    }
    if !sent.is_empty() {
        row["sent"] = json!(sent);
    }
    row
}

impl World {
    // `takes` says whether `make file-staged` commits; a path of `dirty` holds an edit.
    fn new(misses: &[(bool, &str, &str)], takes: bool, dirty: &'static str) -> Self {
        karo_os::log::quiet();
        let d = TempDir::new("guard-reword");
        let w = Self {
            d,
            made: Rc::default(),
        };
        let index = "- `hooks.md` - the two questions.\n- `aim.md` - the rest.\n";
        let task = "---\nid: S7\ntitle: reword it\ntype: Rule text\n---\n";
        for (rel, text) in [
            (".git/HEAD", "ref: refs/heads/main\n"),
            (HOOKS, PAGE),
            (INDEX, index),
            (HISTORY, "## Old (2026-01-01, S1, `x`)\n"),
            ("specs/open/standalone-tasks/S7.md", task),
            ("docs/process/question-lists/aim.md", PAGE),
        ] {
            w.put(rel, text);
        }
        let rows: Vec<Value> = misses.iter().map(|m| row(*m)).collect();
        assert!(write_rows(&file(&w.d), &rows));
        let (root, made) = (w.d.to_path_buf(), w.made.clone());
        testkit::program("make", move |_, args| {
            made.borrow_mut().push(args.join(" "));
            match args[0] {
                "task-add" => testkit::says(0, "S90 filed"),
                "file-staged" if !takes => testkit::says(2, "the lane is held"),
                _ => testkit::says(0, ""),
            }
        });
        testkit::program("git", move |_, args| match args[0] {
            "diff" => testkit::says(i32::from(args.last().is_some_and(|p| **p == *dirty)), ""),
            _ if takes => {
                let rel = args[1].trim_start_matches("HEAD:").to_owned();
                testkit::says(
                    0,
                    &std::fs::read_to_string(root.join(rel)).unwrap_or_default(),
                )
            }
            _ => testkit::says(0, ""),
        });
        w
    }

    fn put(&self, rel: &str, text: &str) {
        let path = self.d.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn text(&self, rel: &str) -> String {
        std::fs::read_to_string(self.d.join(rel)).unwrap()
    }

    fn run(&self, args: &[&str]) -> Reply {
        let at = self.d.to_string_lossy().into_owned();
        let mut all = vec![args[0].to_owned(), at];
        all.extend(args[1..].iter().map(|a| (*a).to_owned()));
        cli(&all).unwrap()
    }

    fn reword(&self, list: &str, q: &str, text: &str) -> Reply {
        self.put("new.txt", text);
        self.run(&["question-reword", list, q, "new.txt"])
    }

    fn close(&self) -> String {
        let reply = self.run(&["question-day", SINCE, "", "0.91"]);
        assert_eq!(reply.code, 0, "{}", reply.stderr);
        std::fs::read_to_string(reply.stdout.trim()).unwrap()
    }

    fn listed(&self) -> String {
        self.run(&["question-misses"]).stdout
    }

    fn sent(&self) -> Vec<String> {
        rows(&file(&self.d))
            .iter()
            .map(|r| r["sent"].as_str().unwrap_or_default().to_owned())
            .collect()
    }
}

const HIS: (bool, &str, &str) = (false, "2", "");
const BUG: (bool, &str, &str) = (true, "2", "");

// Catches a question reworded at each bug, or not at the GM's second correction.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn two_misses_with_the_gm_s_or_three_of_bugs_call_for_new_words() {
    for (misses, due) in [
        (&[HIS][..], false),
        (&[HIS, HIS], true),
        (&[HIS, BUG], true),
        (&[BUG, BUG], false),
        (&[BUG, BUG, BUG], true),
    ] {
        let w = World::new(misses, true, "");
        let listed = w.listed();
        let told = listed.contains("due new words: question 2 of hooks, by #1, #");
        assert_eq!(told, due, "{misses:?}");
        let reply = w.reword("hooks.md", "2", SECOND);
        assert_eq!(reply.code == 0, due, "{}", reply.stderr);
        assert_eq!(reply.stderr.contains("is not due new words"), !due);
    }
}

// Catches an edit that leaves its page, the history or the record as it was, takes more than one commit, or is offered again.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_day_s_light_edits_go_in_with_one_commit() {
    let new = |bug| (bug, "new-who-waits", "");
    let w = World::new(&[HIS, BUG, new(false), new(false)], true, "");
    assert_eq!(w.reword("hooks", "2", SECOND).code, 0);
    assert_eq!(w.reword("hooks", "new-who-waits", ADDED).code, 0);
    assert!(!w.listed().contains("due new words"));
    assert_eq!(w.text(HOOKS), PAGE);
    let day = w.close();
    let held =
        day.contains("Given new words: question 2 of hooks, for #1, #2.") && !day.contains("NOT");
    assert!(held, "{day}");
    let page = w.text(HOOKS);
    let held_2 = page.contains("Two, said clearly.\n\n## 3. Who waits?")
        && page.contains("These three questions.");
    assert!(held_2, "{page}");
    assert!(w
        .text(INDEX)
        .starts_with("- `hooks.md` - the three questions.\n"));
    let history = w.text(HISTORY);
    assert!(history.contains("\n\n## The daily helper gave new words to question 2 of `hooks.md`, question 3 of `hooks.md` ("), "{history}");
    assert!(history.contains("a light edit of question 2 of `hooks.md`, after rows #1, #2 of `make question-misses`. **The cause**: it was not asked\n"));
    let made = w.made.borrow().clone();
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(
        made[0].contains("MSG=chore: the daily helper's light edits") && made[0].contains(HISTORY)
    );
    let sent = w.sent();
    assert!(
        sent[0].starts_with("reworded:") && sent[0] == sent[1] && sent[2].starts_with("added:")
    );
    assert_eq!(rows(&file(&w.d))[3]["q"], "3");
    let listed = w.listed();
    let held_3 =
        listed.contains("light edits of the last 7 days: 2, 1 with a bug among their misses");
    assert!(held_3, "{listed}");
    assert!(listed.contains("the helper of 2026-01-01T00:00:00Z: 0.91 dollars for 3 rows answered and 2 light edits"), "{listed}");
}

// Catches an edit said to be in that the lane declined, its words left on the page, and its misses lost.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn an_edit_that_does_not_come_in_is_taken_back_and_filed() {
    for (dirty, why) in [
        ("", "the lane is held"),
        (HOOKS, "hooks.md held an edit not committed"),
        (HISTORY, "history.md held an edit"),
    ] {
        let w = World::new(&[HIS, HIS], false, dirty);
        w.reword("hooks", "2", SECOND);
        let day = w.close();
        let held_2 = day.contains("NOT given new words: question 2 of hooks, for #1, #2: ")
            && day.contains(why);
        assert!(held_2, "{day}");
        assert!(day.contains("S90 is to write them, for #1, #2"), "{day}");
        assert_eq!(
            (w.text(HOOKS).as_str(), w.sent()),
            (PAGE, vec!["S90".to_owned(); 2])
        );
        assert!(!w.text(HISTORY).contains("daily helper"));
        assert!(rows(&file(&w.d))[0].get("now").is_none());
    }
}

// Catches an open task that a light edit does left open, one a builder is to do taken from it, and a task filed beside one that stands.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn an_open_task_that_only_rewords_is_folded_in() {
    let w = World::new(&[(false, "2", "S7")], true, "");
    assert!(w.listed().contains("by #1, in place of the open S7"));
    assert_eq!(w.reword("hooks", "2", SECOND).code, 0);
    w.close();
    let made = w.made.borrow().clone();
    let held = made[1].starts_with("task-withdraw F=standalone T=S7 WHY=");
    assert!(held, "{made:?}");
    assert_eq!(made.len(), 3);
    let w = World::new(&[(false, "2", "S7"), HIS], true, "");
    w.close();
    assert_eq!(
        (w.sent(), w.made.borrow().len()),
        (vec!["S7".to_owned(); 2], 0)
    );
    let w = World::new(&[(false, "2", "S7")], true, "");
    let mut all = rows(&file(&w.d));
    all[0]["full"] = json!(true);
    write_rows(&file(&w.d), &all);
    assert!(!w.listed().contains("due new words"));
}

// Catches a due question that needs a tool given light words by a later run, a second task filed for it, and one marked by no task there is.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_due_question_that_needs_more_than_words_is_a_builder_s() {
    let w = World::new(&[(false, "2", "S7"), HIS], true, "");
    w.put(
        "specs/open/standalone-tasks/S9.md",
        "---\nid: S9\ntitle: a tool\ntype: Rule text\n---\n",
    );
    assert_eq!(w.reword("hooks", "2", SECOND).code, 0);
    let full = |file: &str, task: &str| w.run(&["question-reword", "hooks", "2", file, task]);
    assert!(full("new.txt", "S9").stderr.contains("not both"));
    assert!(full("", "S55").stderr.contains("is no task of this tree"));
    let said = full("", "S9").stdout;
    let held = said.contains("is a builder's, for #1, #2: S9 does it");
    assert!(held, "{said}");
    assert!(full("", "S9").stderr.contains("is not due new words"));
    let day = w.close();
    let held_2 = !day.contains("new words") && w.made.borrow().is_empty();
    assert!(held_2, "{day}");
    assert_eq!(
        (w.sent(), w.text(HOOKS).as_str()),
        (vec!["S7".to_owned(), "S9".to_owned()], PAGE)
    );
    assert!(!w.listed().contains("due new words"));
}

// Catches a task the helper answered a new row with taken for a light edit by the older rows it had, and withdrawn.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_task_chosen_as_full_for_one_row_is_full_for_all_it_has() {
    for (list, q) in [("hooks", "2"), ("", "")] {
        let w = World::new(&[(false, "2", "S7"), HIS], true, "");
        let mut all = rows(&file(&w.d));
        all[1] = json!({"utc": SINCE, "state": "open", "words": "Why?", "work": "a hook"});
        write_rows(&file(&w.d), &all);
        assert!(w.listed().contains("in place of the open S7"));
        assert_eq!(w.run(&["question-miss", "2", list, q, "", "S7"]).code, 0);
        assert!(!w.listed().contains("due new words"));
        assert!(w
            .reword("hooks", "2", SECOND)
            .stderr
            .contains("is not due new words"));
        w.close();
        assert!(w.made.borrow().is_empty(), "{:?}", w.made.borrow());
    }
}

// Catches a question reworded for a third time, and its next miss told to nobody.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_question_reworded_twice_goes_to_the_session() {
    let w = World::new(
        &[
            (false, "2", "reworded:2026-01-02"),
            (false, "2", "S8"),
            HIS,
            HIS,
        ],
        true,
        "",
    );
    let task = |rel: &str, more: &str| {
        w.put(
            &format!("specs/{rel}/standalone-tasks/S8.md"),
            &format!("---\nid: S8\ntitle: reword it\ntype: Rule text\n{more}---\n"),
        );
    };
    // a task still open, or withdrawn, has reworded nothing
    task("open", "");
    assert!(w.listed().contains("due new words"));
    std::fs::remove_file(w.d.join("specs/open/standalone-tasks/S8.md")).unwrap();
    task("closed", "withdrawn: 2026-01-03: moot\n");
    assert!(w.listed().contains("due new words"));
    task("closed", "");
    assert!(w
        .reword("hooks", "2", SECOND)
        .stderr
        .contains("was reworded 2 times and missed again"));
    let day = w.close();
    let held = day.contains(
        "FOR YOU TO DECIDE: question 2 of hooks was reworded 2 times and missed again (#4)",
    );
    assert!(held, "{day}");
    assert!(w.made.borrow().is_empty());
    let mut all = rows(&file(&w.d));
    all[3]["state"] = json!("open");
    write_rows(&file(&w.d), &all);
    let said = w
        .run(&["question-miss", "4", "hooks", "2", "it was not asked"])
        .stdout;
    let held_2 = said.contains("reworded 2 times already: leave it");
    assert!(held_2, "{said}");
}

// Catches a draft that names no question, is no light edit, cannot be read or kept, or takes its page over the bar.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_draft_that_is_no_light_edit_is_refused() {
    let w = World::new(
        &[HIS, HIS, (false, "new-x", ""), (false, "new-x", "")],
        true,
        "",
    );
    let mut all = rows(&file(&w.d));
    all.extend([2, 3].map(|i: usize| {
        let mut r = all[i].clone();
        r["list"] = json!("aim");
        r
    }));
    write_rows(&file(&w.d), &all);
    let refused = |list: &str, q: &str, text: &str, why: &str| {
        let said = w.reword(list, q, text);
        assert!(
            said.code == 2 && said.stderr.contains(why),
            "{}",
            said.stderr
        );
    };
    refused("hooks", "9", SECOND, "is no question of");
    refused("hooks", "2", "## 2. Another?", "its first line must be");
    refused("hooks", "new-x", "| Who? |", "FILE= opens with");
    refused("aim", "new-x", ADDED, "a rule changed");
    refused(
        "hooks",
        "2",
        &format!("{SECOND}{}", "x".repeat(20_000)),
        "over its bar of 20000",
    );
    let none = w.run(&["question-reword", "hooks", "2", "none.txt"]);
    assert!(none.stderr.contains("could not be read"));
    std::fs::create_dir(file(&w.d).with_extension("jsonl.tmp")).unwrap();
    refused("hooks", "2", SECOND, "the record could not be written");
}

// Would catch a rewording that drops a marking comment a tool reads.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question
#[test]
fn a_rewording_keeps_the_question_s_marking_comment() {
    let old = "## A question\n<!-- MARK: kept -->\nOld words.\n";
    let why = super::text::faulty(old, "## A question\nNew words.\n").unwrap();
    assert!(why.contains("it lost `<!-- MARK: kept -->`"), "{why}");
}

// `make`, every target answering but `failing`.
fn make_but(failing: &'static str) {
    testkit::program("make", move |_, args| match args[0] {
        a if a == failing => testkit::says(2, "the lane is held"),
        "task-add" => testkit::says(0, "S90 filed"),
        _ => testkit::says(0, ""),
    });
}

// Catches a record that could not be written passed over in silence, at the edits and at a task filed in their place.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_record_that_cannot_be_written_is_said_on_the_day_s_page() {
    let locked = |w: &World| std::fs::create_dir(file(&w.d).with_extension("jsonl.tmp")).unwrap();
    let w = World::new(&[HIS, HIS], true, "");
    assert_eq!(w.reword("hooks", "2", SECOND).code, 0);
    locked(&w);
    let day = w.close();
    let held = day.contains("These edits: the record could not be written");
    assert!(held, "{day}");
    let w = World::new(&[HIS, HIS], true, "");
    locked(&w);
    let day = w.close();
    let held_2 = day.contains("for #1, #2, but the record could not be written");
    assert!(held_2, "{day}");
}

// Catches a task done that stays open with nothing said, a question nobody can be given said to have words, and a sent row sent again.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn what_make_refuses_is_said_and_a_question_already_sent_is_left() {
    let w = World::new(&[(false, "2", "S7")], true, "");
    assert_eq!(w.reword("hooks", "2", SECOND).code, 0);
    make_but("task-withdraw");
    let day = w.close();
    let held_2 = day.contains("S7, now done, could not be withdrawn: the lane is held");
    assert!(held_2, "{day}");
    let w = World::new(&[HIS, HIS], true, "");
    make_but("task-add");
    let day = w.close();
    assert!(day.contains("its task could not be filed"), "{day}");
    let w = World::new(&[(false, "2", "S7"), (false, "2", "S7")], true, "");
    w.close();
    assert_eq!(w.sent(), ["S7", "S7"]);
}

// Catches the parts of a history rolled over left out of the commit that holds the history.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_history_rolled_over_goes_in_with_its_parts() {
    let w = World::new(&[HIS, HIS], true, "");
    let entry = format!(
        "## An entry (2026-01-01, S1, `x`)\n\n{}\n\n",
        "Why it was. ".repeat(80)
    );
    w.put(HISTORY, &entry.repeat(40));
    assert_eq!(w.reword("hooks", "2", SECOND).code, 0);
    w.close();
    let made = w.made.borrow().clone();
    let held = made[0].contains("GM_ESCALATIONS_FILTERED/history/01.md");
    assert!(held, "{made:?}");
}

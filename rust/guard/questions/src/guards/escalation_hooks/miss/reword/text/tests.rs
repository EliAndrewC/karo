use super::{faulty, laid, section};

const PAGE: &str = "# Hooks\n\nThere are two questions.\n\n| # | The question | When | New | Small |\n|---|---|---|---|---|\n| 1 | Is it needed? | before | yes | yes |\n| 2 | Is it right? | after | yes | if touched |\n\n# The questions\n\n## 1. Is it needed?\n\n- **SETTLED BY**: a look.\n\n<!-- PROCESS: X_Y.z -->\n## 2. Is it right?\n\n- **SETTLED BY**: `make look`.\n- **DEEPER WHEN**: no.\n- **From**: RN-1. Answers RN-1.\n\n# Left out\n";
const NEW: &str = "| Who waits? | before | yes | no |\n\n## Who waits?\n\n- **SETTLED BY**: a name.\n- **DEEPER WHEN**: none is known.\n- **From**: rows 3 and 9 of `make question-misses`.";

// Catches a section that takes the next question's mark or the page's end, and a question that is not there found.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_question_is_read_from_its_title_to_its_last_line() {
    assert_eq!(
        section(PAGE, "1").unwrap(),
        "## 1. Is it needed?\n\n- **SETTLED BY**: a look."
    );
    assert!(section(PAGE, "2").unwrap().ends_with("Answers RN-1."));
    assert_eq!(section(PAGE, "3"), None);
}

// Catches a rewording that changes what open tasks and tools read, or makes the question run a tool, let through.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_rewording_changes_the_question_s_words_alone() {
    let old = section(PAGE, "2").unwrap();
    let with = |from: &str, to: &str| faulty(old, &old.replacen(from, to, 1));
    assert_eq!(
        with("no.", "somebody waits, as `make question-misses` shows."),
        None
    );
    for (from, to, why) in [
        ("no.", "no.", "as it stands"),
        ("right", "wrong", "its first line must be"),
        ("DEEPER WHEN", "Deeper", "it lost `- **DEEPER WHEN**`"),
        (" Answers RN-1.", "", "it lost `Answers RN-1`"),
        ("no.", "no.\n\n## 3. More?", "a second title"),
        ("no.", "`make how-sure` says so.", "run `make how-sure`"),
        ("no.", "no \u{2014} never.", "a hyphen"),
    ] {
        let said = with(from, to).unwrap();
        assert!(said.contains(why), "{said}");
    }
}

// Catches a question added with no row, a wrong number or a stale count, and one that would break its page's table.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_question_is_added_with_its_row_its_number_and_the_count() {
    let (page, n, words) = laid(PAGE, "new-who-waits", ("", NEW)).unwrap();
    assert_eq!(n, "3");
    assert!(words.starts_with("## 3. Who waits?\n\n- **SETTLED BY**"));
    assert!(page.contains("There are three questions."));
    let held = page.contains("if touched |\n| 3 | Who waits? | before | yes | no |\n\n# The");
    assert!(held, "{page}");
    let held_2 = page.contains(&format!("Answers RN-1.\n\n{words}\n\n# Left out\n"));
    assert!(held_2, "{page}");
    let bad = |page: &str, from: &str, to: &str| {
        laid(page, "new-x", ("", &NEW.replacen(from, to, 1))).unwrap_err()
    };
    for (from, to, why) in [
        ("| no |", "| no | no |", "FILE= opens with"),
        ("| yes | no |", "| yes | maybe |", "the cell `maybe`"),
        ("| before |", "| late |", "the cell `late`"),
        ("- **From**", "- From", "lacks a line `- **From**"),
        ("a name.", "`make look`.", "run `make look`"),
    ] {
        let said = bad(PAGE, from, to);
        assert!(said.contains(why), "{said}");
    }
    assert!(bad("# No table\n", "", "").contains("no table"));
    assert!(bad(&PAGE.replace("## 2. ", "## "), "", "").contains("no section"));
    assert!(bad(&PAGE.replace("two questions", "nine questions"), "", "").contains("counts nine"));
    assert!(laid(&PAGE.replace("two questions", "some"), "new-x", ("", NEW)).is_ok());
}

// Catches a draft put over words that somebody changed since.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_draft_is_put_over_the_words_it_was_made_from() {
    let old = section(PAGE, "1").unwrap();
    let (page, n, _) = laid(PAGE, "1", (old, "## 1. Is it needed?\n\nNew.")).unwrap();
    assert!(n == "1" && page.contains("needed?\n\nNew.\n\n<!--"));
    assert!(laid(&page, "1", (old, "x")).is_err() && laid(&page, "1", ("", "x")).is_err());
}

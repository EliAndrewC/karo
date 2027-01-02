// The words of each filing a program makes by itself, as `make task-add`'s variables under their `TASK_` names: built here, where
// `task_add`'s tests file each through its real checks, since a filer's own tests stand in a `make` that takes anything (S3713). A
// program that files puts its words here, or beside `watch_filing`, `busy_day` and `hand_over`, which are filed there too.

use karo_text::task_parts::{described, titled};

// The variables of one filing.
pub type Words = Vec<(&'static str, String)>;

fn words(title: String, about: String, rest: &[(&'static str, &str)]) -> Words {
    let mut all = vec![("TASK_TITLE", title), ("TASK_DESCRIPTION", about)];
    all.extend(rest.iter().map(|(k, v)| (*k, (*v).to_owned())));
    all
}

// A task on the text of the question lists, from the rows that `population` says.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
fn lists_task(title: String, about: String, population: &str) -> Words {
    let rest = [
        ("TASK_TYPE", "Rule text"),
        ("TASK_SORT", "changed"),
        ("TASK_KIND", "docs/tooling"),
        ("TASK_PRIORITY", "no"),
        ("TASK_RESEARCH", "rendering"),
        ("TASK_ORIGIN", "new"),
        ("TASK_FIGURES", "none: the rows are read, not counted"),
        ("TASK_POPULATION", population),
        ("TASK_BEFORE", "nothing waits for it"),
        (
            "TASK_RULE",
            "serves GM_ESCALATIONS_FILTERED.correction_names_question",
        ),
        (
            "TASK_PURPOSE",
            "no: a question reworded by its own count of misses",
        ),
    ];
    words(title, about, &rest)
}

// The task that rewords question `q` of `list`, a page of the folder `lists`, which let through the rows `ids`.
#[must_use]
pub fn reworded(lists: &str, list: &str, q: &str, ids: &str) -> Words {
    let title = format!("question {q} of the list {list} gets new words, for it let through things it should have caught");
    let about = format!("Question {q} of {lists}/{list}.md let through what stands in rows {ids} of make question-misses, and the daily helper gave it no new words. It is reworded, or added where its name is new-<words>, so that it would have caught them all, by their words and why it missed each.");
    lists_task(
        title,
        about,
        "the misses of the one question, all of them read",
    )
}

// The task that names the question for each of the rows `ids`, which stood `days` days.
#[must_use]
pub fn left_open(lists: &str, ids: &str, days: u64) -> Words {
    let title = titled(&format!(
        "the GM's corrections {ids} are given the question that should have caught each"
    ));
    let about = described(&format!("They stood for {days} days with no question of {lists}/ named. Name the question that should have caught each, and add or reword what the lists lack. The rows, by make question-misses, are {ids}."));
    lists_task(title, about, "the rows it names, all of them read")
}

// The task of the test `name` of `krate`, which failed in the batch `id` and passed run again, put at `place` (`first` or `no`).
#[must_use]
pub fn failed_test(id: &str, (krate, name): (&str, &str), place: &str) -> Words {
    let title = titled(&format!("`{name}` in {krate} fails now and then"));
    let about = described(&format!("In {id} the test `{name}` of {krate} failed and then passed when run again alone, so what makes it fail is found and mended."));
    let rest = [
        ("TASK_KIND", "local/tooling"),
        ("TASK_BLOCKING", "0"),
        ("TASK_TYPE", "Check"),
        ("TASK_SORT", "a test"),
        ("TASK_LANDS_CODE", "the test, or the code it tests"),
        ("TASK_DOCS_MINUTES", "0"),
        ("TASK_FILES", krate),
        // the test's name may speak of time or memory, of which a filing is asked whether it is a speed-up
        ("TASK_SPEEDUP", "no: a failed test's own filing"),
        // a test decides nothing drawn, and searches nothing
        ("TASK_RESEARCH", "rendering"),
    ];
    let mut all = words(title, about, &rest);
    // its place first, as the command to file it by hand tells it
    all.insert(0, ("TASK_PRIORITY", place.to_owned()));
    all
}

// What the count of a landed speed-up on develop's two kept builds came to, where it owes a task.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Counted {
    NoGain,
    Unread,
}

// The task that the count of `of`'s speed-up owes.
// PROCESS: HOOK_AND_GUARD_BRANCH.kept_builds_counted
#[must_use]
pub fn kept_count(of: &str, what: Counted) -> Words {
    let (title, about) = match what {
        Counted::NoGain => (
            format!("{of}'s speed-up of the tools saved less than it was to, and is taken out again"),
            format!("{of} landed a change to make a tool faster. Counted on develop's two kept builds, before it and with it, the instructions fell by less than the least it named. Its code is taken out again, or what it saves that no count of instructions sees is shown."),
        ),
        Counted::Unread => (
            format!("{of}'s speed-up of the tools could not be counted, and is counted by hand"),
            format!("{of} landed a change to make a tool faster, and its count on develop's two kept builds gave no number. What left it unread is mended, and the change is counted by hand, then kept or taken out."),
        ),
    };
    let rest = [
        ("TASK_KIND", "local/tooling"),
        (
            "TASK_RULE",
            "serves HOOK_AND_GUARD_BRANCH.kept_builds_counted",
        ),
        ("TASK_PRIORITY", "no"),
        ("TASK_BLOCKING", "0"),
        ("TASK_TYPE", "Measurement"),
        ("TASK_SORT", "two compared"),
        ("TASK_ORIGIN", "new"),
        ("TASK_LANDS_CODE", "the tool, where the change is taken out"),
        ("TASK_DOCS_MINUTES", "0"),
        // it speaks of a speed-up that has landed, and is none
        ("TASK_SPEEDUP", "no: a kept count's own filing"),
        ("TASK_RESEARCH", "rendering"),
    ];
    words(titled(&title), described(&about), &rest)
}

// A note of one line folded into the open task `into`, whose place becomes `place`.
#[must_use]
pub fn note(place: &str, line: String, into: &str) -> Words {
    vec![
        ("TASK_PRIORITY", place.to_owned()),
        ("TASK_TITLE", line),
        ("TASK_FOLD_INTO", into.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a filing whose words lose what they are of: the rows, the test, or the task a note goes into. Whether `make
    // task-add` takes them is asked in `task_add`'s `tests/program_filings.rs`.
    // Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
    #[test]
    fn each_filing_says_what_it_is_of() {
        let said = |w: &Words, name: &str| w.iter().find(|(k, _)| *k == name).unwrap().1.clone();
        let one = reworded("lists", "aim", "3", "#1, #2");
        assert!(said(&one, "TASK_DESCRIPTION").contains("Question 3 of lists/aim.md"));
        let left = left_open("lists", "#4", 2);
        assert!(said(&left, "TASK_TITLE").contains("#4"));
        let test = failed_test("check-1", ("rust/a", "x::y"), "no");
        assert_eq!(said(&test, "TASK_FILES"), "rust/a");
        let none = kept_count("S12", Counted::NoGain);
        assert!(said(&none, "TASK_TITLE").starts_with("S12's speed-up"));
        let unread = kept_count("S12", Counted::Unread);
        assert!(said(&unread, "TASK_DESCRIPTION").contains("counted by hand"));
        assert_eq!(
            said(&note("first", "seen".to_owned(), "S7"), "TASK_FOLD_INTO"),
            "S7"
        );
    }
}

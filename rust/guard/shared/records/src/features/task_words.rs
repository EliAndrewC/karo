// WHAT A TASK SAYS OF ITSELF, IN THREE PARTS: its title (what it is), its description (enough to understand it and to know a duplicate) and
// its details (what only its builder needs, in the file's text). A task's line has the first two, [`ABOUT`] between them, so whatever reads
// a line by its words reads both. What lists tasks for a person or a model shows the title alone, by [`shown`].
//
// A task filed before had one long title for all three: it has no [`ABOUT`], is read whole by its words, and is cut where it is listed.
// PROCESS: TASK_IS_ITS_OWN_FILE.three_parts

// What stands between the title and the description on a line.
pub const ABOUT: &str = " [description] ";
// The most characters of a title that a list shows (a GUESS): our own tools cut one at 80, 100 or 120 before.
// PROCESS: TASK_IS_ITS_OWN_FILE.three_parts
pub const SHOWN: usize = karo_text::task_parts::TITLE;

// `title` with its `description`, "" for none, as a line has the two.
#[must_use]
pub fn joined(title: &str, description: &str) -> String {
    if description.is_empty() {
        title.to_owned()
    } else {
        format!("{title}{ABOUT}{description}")
    }
}

// The title and the description of `words`, a line or the end of one; the second is "" where it has none.
#[must_use]
pub fn parted(words: &str) -> (&str, &str) {
    words.split_once(ABOUT).unwrap_or((words, ""))
}

// `words` as a list shows them: without the description, and cut at [`SHOWN`] characters.
#[must_use]
pub fn shown(words: &str) -> String {
    let title = parted(words).0;
    match title.char_indices().nth(SHOWN) {
        Some((at, _)) => format!("{}...", &title[..at]),
        None => title.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a list that shows the description, or an old title of two thousand characters whole; and a reader by words that loses either part.
    // Asserts TASK_IS_ITS_OWN_FILE.three_parts.
    #[test]
    fn a_list_shows_the_title_alone_and_a_line_has_both() {
        let line = joined("a hook is slow", "it reads every log twice");
        assert_eq!(
            parted(&line),
            ("a hook is slow", "it reads every log twice")
        );
        assert_eq!(shown(&line), "a hook is slow");
        assert_eq!(joined("alone", ""), "alone");
        assert_eq!(parted("alone"), ("alone", ""));
        let old = "\u{e9}".repeat(SHOWN);
        assert_eq!(shown(&old), old);
        assert_eq!(shown(&format!("{old}x")), format!("{old}..."));
    }
}

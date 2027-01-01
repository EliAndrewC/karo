// WHAT A STOPPED BUILDER'S LAST WORDS SAY, read for the builder briefed again in its tree: the handoff they name, and whether
// they leave work open. A headless builder stopped at its context cap names its handoff by its session's id alone
// (`877e6b34-....md`), so the file's name does not tie it to the task, and the final message, which ends with its path, does.
// Without these words the next builder could be told that no handoff was left, and after a green check that the hand-in is next,
// with work still owed.

use std::path::{Path, PathBuf};

// The handoff under `common` that the words `said` name last, whatever path they give for its folder; none where they name none
// on file.
pub(super) fn named(common: &Path, said: &str) -> Option<PathBuf> {
    let dir = common.join("karo-handoffs");
    said.split_whitespace()
        .rev()
        .filter_map(|w| w.rsplit_once("karo-handoffs/")?.1.split_once(".md"))
        .map(|(stem, _)| dir.join(format!("{stem}.md")))
        .find(|p| p.is_file())
}

// Whether the stopped builder left work open. The first of its `words` (its final message, then its report) that [`unmet`] can
// read decides. Where it can read neither, a handoff left (`handed`) means that the builder did, since one is written for work
// still to be done.
pub(super) fn open(words: [&str; 2], handed: bool) -> bool {
    words.into_iter().find_map(unmet).unwrap_or(handed)
}

// Whether `text` says its stop point is not met: by its `STATE:` line, which reads as met where it lacks `not met`, or with no
// such line by the words `STOP POINT NOT met` anywhere. None where the text has neither.
fn unmet(text: &str) -> Option<bool> {
    let bare = text.replace(['*', '`'], "").to_lowercase();
    let state = bare
        .lines()
        .find(|l| l.trim_start_matches(['#', ' ']).starts_with("state:"));
    state.map_or_else(
        || bare.contains("stop point not met").then_some(true),
        |l| Some(l.contains("not met")),
    )
}

#[cfg(test)]
mod tests {
    use super::open;

    // Catches a stop point told as not met in the builder's own marks or outside a STATE line being read as met, and words that say
    // nothing of it being read as work left open.
    // Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
    #[test]
    fn work_is_open_where_the_words_say_so_or_a_handoff_alone_does() {
        for (said, left) in [
            ("", false),
            ("The check is green.", false),
            ("**STATE:** 477 T16; STOP POINT met; nothing staged", false),
            (
                "**STATE:** 477 T16; STOP POINT **NOT** met: the review",
                true,
            ),
            ("I stop here, the STOP POINT NOT met.", true),
        ] {
            assert_eq!(open([said, ""], false), left, "{said}");
            // the final message decides before the report, which decides before a handoff
            assert_eq!(open(["", said], false), left, "{said}");
        }
        assert!(open(["The check is green.", ""], true));
        assert!(!open(["STATE: met", "STATE: NOT met"], true));
    }
}

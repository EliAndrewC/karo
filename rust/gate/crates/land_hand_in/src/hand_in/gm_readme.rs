// A README is the GM's to write, so a hand-in that adds, changes or removes one is refused. `scripts/git-hooks/commit-msg` asks it of every
// commit a session makes; the hand-in asks of the files it already holds, since its own commit may skip git's hooks. Both read the
// same line of the message, so one answer clears both.

use karo_base::escape::enough;

// The line of the message that holds the GM's words for an edit he handed over.
// ESCAPE OWES NO RECORD: README_OK - the line stands in the commit's message, which the history keeps
const TOKEN: &str = "README_OK:";

// Whether a path is a README: the whole name, in any case, alone or with one extension.
fn named(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let Some(rest) = name.strip_prefix("readme") else {
        return false;
    };
    let ending = |e: &str| !e.is_empty() && e.bytes().all(|b| b.is_ascii_alphanumeric());
    rest.is_empty() || rest.strip_prefix('.').is_some_and(ending)
}

// Why the commit of `files` with `message` may not be made, or None.
// PROCESS: README_WRITTEN_BY_GM.readme_refused, README_WRITTEN_BY_GM.gm_delegated_escape
pub(super) fn refusal(files: &[String], message: &str) -> Option<String> {
    // git quotes a path with a letter outside ASCII
    let bare = files.iter().map(|f| f.trim_matches('"'));
    let found: Vec<&str> = bare.filter(|f| named(f)).collect();
    let mut given = message.lines().filter_map(|l| l.strip_prefix(TOKEN));
    if found.is_empty() || given.any(|why| enough(why.trim())) {
        return None;
    }
    let shown = found.iter().take(5).copied().collect::<Vec<_>>().join(", ");
    Some(format!("a README is the GM's to write, and this work changes {}: {shown} - take it out of the work (git checkout HEAD -- <file>, or rm a new one); what a session must know goes in a CLAUDE.md, or a document one names. Where the GM handed this edit over, give MSG a line of its own: {TOKEN} <his words>", found.len()))
}

#[cfg(test)]
mod tests {
    use super::{named, refusal};

    // Would catch a README the project gains or loses let through by its case or its ending, or a file that only holds the word refused.
    // Asserts README_WRITTEN_BY_GM.readme_refused.
    #[test]
    fn a_readme_is_known_by_its_whole_name() {
        for path in ["README.md", "docs/readme", "a/Readme.rst"] {
            assert!(named(path), "{path}");
        }
        for path in [
            "readme-hooks.sh",
            "README/a.md",
            "README.",
            "README.md.txt",
            "a.md",
        ] {
            assert!(!named(path), "{path}");
        }
    }

    // Would catch a refusal that no words of the GM's clear, or that a bare token does.
    // Asserts README_WRITTEN_BY_GM.gm_delegated_escape.
    #[test]
    fn the_gm_s_words_in_the_message_clear_it() {
        let files = [
            "a.md".to_owned(),
            "\"docs/\\303\\251/README.md\"".to_owned(),
        ];
        for message in [
            "S1: x",
            "S1: x\n\nREADME_OK:",
            "S1: x README_OK: update the table",
        ] {
            let why = refusal(&files, message).unwrap();
            assert!(why.contains("changes 1: docs/") && why.contains("README_OK: <his words>"));
        }
        assert_eq!(
            refusal(&files, "S1: x\n\nREADME_OK: update the table"),
            None
        );
        assert_eq!(refusal(&files[..1], "S1: x"), None);
    }
}

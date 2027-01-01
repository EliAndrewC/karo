// WHICH LINES NAME A PROCESS DECISION: a `PROCESS:` line that cites it, and a test's `Asserts` line that states a rule.

// Whether `text` names `ident` as a whole word.
fn names(text: &str, ident: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|w| w == ident)
}

// Whether `text` has a `PROCESS:` line citing `ident` as a whole word (`NO_POLLING_TOO` is no citation of `NO_POLLING`).
#[must_use]
pub fn cites(text: &str, ident: &str) -> bool {
    text.lines()
        .filter_map(|l| l.split_once("PROCESS:").map(|(_, rest)| rest))
        .any(|rest| names(rest, ident))
}

// What follows `Asserts` on a comment's line opening with it (`// Asserts X_Y.one.`, its marker there or already cut); none for
// any other line. The one reading of the form, for all of `check process-idents`.
#[must_use]
pub fn asserted(line: &str) -> Option<&str> {
    line.trim_start_matches(['/', '#', ' '])
        .strip_prefix("Asserts ")
}

#[cfg(test)]
mod tests {
    use super::cites;

    // Would catch a decision read as cited by a line that names another whose name opens with its own, or that is no `PROCESS:` line.
    #[test]
    fn a_citation_names_the_ident_as_a_whole_word() {
        assert!(cites("// PROCESS: A_B, `X_Y`", "X_Y"));
        assert!(!cites("X_Y\n// PROCESS: X_Y_TOO", "X_Y"));
    }
}

// WHERE A PROCESS CHANGE IS WRITTEN in its decision's pages, given as commands that need none of them opened.
//
// WHY: the hand-in asks each such change for an entry in the history and a trigger in the `ident.json`. Shown the form of both and no place for
// either, 143 of the 157 builders who read their rule's history in a day wrote in it, and 131 of 152 in the `ident.json` (S2955, 2026-12-29).
// Shown the place and no form of an entry, builders went on running `tail` on the history to copy its last one (S3144, 2026-12-30).

use std::path::Path;

use super::super::rule::{card_path, HOME};

// A history entry to fill in, as it stands in the page: its lines open at the margin, so that they can be copied as they are. The check of the
// histories (`process_idents/format.rs`) is run on it in that crate's tests, so the form shown is one that it takes.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
pub const ENTRY_FORM: &str = "\
## <what was decided, in one sentence> (<YYYY-MM-DD>, <task>, `<rule>`)

- **Weighed**: <a first attempt at this trouble; or a further attempt after <task>, not enough because <a case was left, a plain bug, the rule was too loose, nothing enforced the rule, a question was missing, left by plan (a step of a job cut into steps) or other>: <what shows it>>. **The cause**: <what gives rise to it>.
- **Taken**: <the choice, and why>.
- **Rejected**: <another way>: <why not>.
- **Measurements**: `measurements/<YYYY-MM-DD>/<task>-<name>/results.md`.
- **Reopens**: <what would overturn the choice, if it were seen>.
";

// The first and the last line, from 1, of the rule `name` on the card whose text is `text`: its item and the lines that go on from it.
fn lines(text: &str, name: &str) -> Option<(usize, usize)> {
    let opens = format!("- `{name}`:");
    let at = text.lines().position(|l| l.starts_with(&opens))?;
    let more = text.lines().skip(at + 1);
    let more = more.take_while(|l| l.starts_with([' ', '\t'])).count();
    Some((at + 1, at + 1 + more))
}

// Where the entry, the trigger and a change of the rule's words go, for the rules `named`; a page that is not there, or whose list of
// triggers does not open on a line of its own, is left out. The form of an entry comes once, after them all, where any history is there.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
pub(in crate::plan) fn places(root: &Path, named: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut form = String::new();
    for (n, &(ident, rule)) in named.iter().enumerate() {
        let dir = format!("{HOME}/{ident}");
        let again = named.iter().take(n).any(|(i, _)| *i == ident);
        if !again && root.join(&dir).join("history.md").is_file() {
            out += &format!("- the entry, at the end, a blank line before it: `cat >> {dir}/history.md <<'E'`; the hand-in rolls a long history over\n");
            form = format!("THE FORM OF AN ENTRY, so that no other is read for it (these labels alone, each as often as needed, Measurements only where a record was saved; a bullet's further lines open with two spaces):\n{ENTRY_FORM}");
        }
        let triggers = std::fs::read_to_string(root.join(&dir).join("ident.json"));
        if n == 0 && triggers.is_ok_and(|t| t.contains("\"triggers\": [\n")) {
            out += &format!("- the trigger, one line with a comma after it, from a file of yours: `sed -i '/^ *\"triggers\": \\[$/r <the file>' {dir}/ident.json`\n");
        }
        let card = card_path(ident);
        let text = std::fs::read_to_string(root.join(&card)).unwrap_or_default();
        if let Some((from, to)) = lines(&text, rule) {
            out += &format!("- the words of `{rule}`, where they change: lines {from}-{to} of {card}, no others read\n");
        }
    }
    if out.is_empty() {
        return out;
    }
    format!("WHERE TO WRITE, with none of these pages opened to find it:\n{out}{form}")
}

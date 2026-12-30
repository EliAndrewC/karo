// THE EIGHTH QUESTION ON A PROCESS CHANGE: whether what the GM said, where the task quotes it, states a preference that would settle a case the
// task does not touch. If so it is a named rule of a decision; else it stays a detail of the task. Without it their aims were kept in tasks'
// notes alone, where the next task on another report never met them (S3120).
//
// Asked of a task whose rule is added or changed and whose file quotes them, and answered in one of two forms that a tool can count:
// `rule: <IDENT>.<rule>, <where it was placed>`, or `detail: "<their words>"`. `not settled: <what is missing>` passes, as everywhere.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.preference_becomes_rule

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::super::super::super::sections::re;
use super::super::super::super::{once, rule};
use super::{read, said_in, Block, ANSWER, CHANGE};

// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.preference_becomes_rule
pub const EIGHTH: usize = 8;
// How a rule was placed: the two questions of the placement checklist, and what is left where every decision answers no to both.
const PLACED: [&str; 3] = ["same rule", "weighed together", "own decision"];

// Their words in quotation marks after their name, or on the lines below it.
static QUOTES: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?i)\bthe gm\b[^"\n]{0,160}?(?::[ \t*]*\n|[\s(]["'\u{201c}]\w)"#));
static WORDS: LazyLock<Regex> = LazyLock::new(|| re(r#"["'\u{201c}]\w[\s\S]{4,}["'\u{201d}]"#));

// What an answer says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Rule,
    Detail,
}

// Does the file of `task`, whose feature stands at `dir`, or its `line` quote the GM?
#[must_use]
pub fn quotes_gm(dir: &Path, task: &str, line: &str) -> bool {
    let files = once::files(dir);
    let own = |id: &str| id.rsplit('.').next() == Some(task);
    let file = files.iter().find(|f| own(f.id()));
    let text = file.and_then(|f| f.task.as_ref().ok());
    is_quoted(line) || text.is_some_and(|t| is_quoted(&t.text))
}

// Does `text` quote the GM?
#[must_use]
pub fn is_quoted(text: &str) -> bool {
    QUOTES.is_match(text).unwrap_or(false)
}

// What `said`, the answer, says: `Ok(None)` for one not settled.
//
// # Errors
// Why it is no answer.
fn kept(said: Option<&str>) -> Result<Option<Kept>, String> {
    let told = |why: &str| {
        Err(format!("{EIGHTH} {why}: asked where the task quotes the GM (docs/process/tooling-checklist.md, {EIGHTH}), and answered `rule: <IDENT>.<rule>, <same rule, weighed together or own decision: why>`, or `detail: \"<their words>\", <why they settle no other case>`"))
    };
    let Some(said) = said else {
        return told("not in the list");
    };
    let open = said.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '<');
    let low = open.to_lowercase();
    if open.is_empty() || open.starts_with('<') {
        return told("not answered");
    }
    if low.starts_with("not settled: ") {
        return Ok(None);
    }
    if low.starts_with("rule: ") {
        let named = !rule::cited(open).is_empty();
        return match PLACED.iter().any(|p| low.contains(p)) {
            true if named => Ok(Some(Kept::Rule)),
            _ => told("names no rule, or not how it was placed"),
        };
    }
    if low.starts_with("detail: ") && WORDS.is_match(open).unwrap_or(false) {
        return Ok(Some(Kept::Detail));
    }
    told("has neither form")
}

// The answer that `block` of `section` holds.
fn answer<'t>(section: &'t str, block: &Block) -> Option<&'t str> {
    let q = block.asked.iter().find(|q| q.n == EIGHTH)?;
    Some(said_in(section, q, ANSWER))
}

// What is wrong with the answer in `block` of `section`; None where nothing is.
pub(super) fn wrong(section: &str, block: &Block) -> Option<String> {
    kept(answer(section, block)).err()
}

// What the answers that `section` holds say: the section's own task's, or with `whose` those written `, for <task>` of one built inside it.
// None where the questions are not there.
#[must_use]
pub fn said_of(section: &str, whose: Option<&str>) -> Option<Result<Option<Kept>, String>> {
    let blocks = read(section);
    let mut of = blocks.iter().filter(|b| b.of == CHANGE.of);
    of.find(|b| b.whose == whose)
        .map(|block| kept(answer(section, block)))
}

#[cfg(test)]
mod tests;

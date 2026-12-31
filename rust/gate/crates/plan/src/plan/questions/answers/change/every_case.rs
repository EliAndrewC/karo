// EVERY CASE OF THE TROUBLE, COUNTED BY A FURTHER ATTEMPT at it: the third question on a process change asks it beside the reason.
//
// WHY: of 435 retries of a finished change some two in three gave as the reason that the one before had mended a case and left others, and of
// the 220 that opened so 114 were tried again themselves (S2188, 2026-12-31): each mended the next case, and none was asked for the rest.
//
// The answer holds `every case: 12 found by <search>, 9 mended, 3 filed as S7`, a count that adds up, or `no case left: <why>`. `not settled:
// <what is missing>` passes, as it does everywhere.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::super::super::super::sections::re;
use super::{read, said_in, Block, ANSWER, CHANGE};

// The two questions read, by their numbers in the list.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.every_case_counted
const SECOND: usize = 2;
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.every_case_counted
const THIRD: usize = 3;

// How an answer to the second question opens that says it is a further attempt.
static FURTHER: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^\W*(?:yes\b|a further attempt\b)"));
// The feature stands apart from the forty characters of words before a task, so that `F498.T14` is read wherever `S7` is.
// PROCESS: FEATURE_NAMED_BY_NUMBER.whole_id_read
static COUNTED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\bevery case: (\d+) found by (.+?), (\d+) mended(?:, (\d+) filed as .{0,40}?\b(?:F?\d{3}(?:\s+|\.))?[ST]\d+)?",
    )
});
static NONE_LEFT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bno case left: \w"));

// The answer to question `n` that `block` of `section` holds, "" for none.
fn answer<'t>(section: &'t str, block: &Block, n: usize) -> &'t str {
    let q = block.asked.iter().find(|q| q.n == n);
    q.map_or("", |q| said_in(section, q, ANSWER).trim())
}

// Does `said` list every case, in the words asked for, with a search named and counts that add up?
fn counted(said: &str) -> bool {
    // an answer wraps where its line is full
    let flat = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(c) = COUNTED.captures(&flat).ok().flatten() else {
        return false;
    };
    let n = |at: usize| {
        c.get(at)
            .map_or(Some(0), |m| m.as_str().parse::<usize>().ok())
    };
    let sum = n(3).zip(n(4)).and_then(|(a, b)| a.checked_add(b));
    n(1).is_some_and(|all| all > 0) && sum == n(1) && c[2].contains('`')
}

// What is wrong with the third answer in `block` of `section`, for one whose second says it is a further attempt; None where nothing is.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.every_case_counted
pub(super) fn wrong(section: &str, block: &Block) -> Option<String> {
    let further = FURTHER.is_match(answer(section, block, SECOND));
    let said = answer(section, block, THIRD);
    // one still open is told as open
    if !further.unwrap_or(false) || said.is_empty() || said.starts_with('<') {
        return None;
    }
    let passes = counted(said)
        || NONE_LEFT.is_match(said).unwrap_or(false)
        || said.to_lowercase().starts_with("not settled: ");
    (!passes).then(|| format!("{THIRD} does not count every case of the trouble, which a further attempt does, since most that are tried again had mended one case and left the rest: search for them all and add ``every case: <n> found by `<the search>`, <n> mended, <n> filed as <task>``, the last two adding up to the first, or `no case left: <why there is no other>`"))
}

// Does the third answer of the task file `text` list every case? Read by `make process-changes`.
#[must_use]
pub fn is_counted(text: &str) -> bool {
    let blocks = read(text);
    let block = blocks.iter().find(|b| b.of == CHANGE.of);
    block.is_some_and(|b| counted(answer(text, b, THIRD)))
}

#[cfg(test)]
mod tests;

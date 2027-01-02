// The numbers of waiting tasks in the words of the status line, each to be covered by the tasks the count names (S3814).
//
// Every number of the line is looked at. One that counts no waiting task is told by its place in `.settings/status-line.jinja` ([`PLACES`]).
// Of the rest, one in a clause that says `queued` counts queued tasks, and all such are added up; any other is one that nobody can place,
// so that a count under a new word, or moved to another part of the line, is seen.
//
// ITS WEAKNESS: a number in the place of the hand-ins' own (`promotion: 3 queued`) is taken for that, whatever it counts.

use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_lane::pool_hold::category::{MAP, RESEARCH};

fn of(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The places of the numbers that count no waiting task, each with its first group, if any, left standing: the note that the line's own file
// does not read, names of tasks and times, the builders with the light ones and the repairs, the categories on hold, which the line tells
// apart from the queue in its own words, and the hand-ins of promotion and of validation.
static PLACES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    let hold = format!(r"\d+ (?:{RESEARCH}|{MAP})\b");
    [
        r"^\.settings/status-line\.jinja does not read .*$",
        r"\b\d+ T\d+\b|\b\d{1,2}:\d\d\b|#\d+",
        r"^\d+(?: \+ \d+(?:doc|rep|fix|lr|fu|cr))*(?: / \d+\b| (?=builders?\b))",
        &format!(r"\bon hold: {hold}(?:, {hold})*"),
        r"^(?:promotion|validation): \d+ queued\b",
        r"^(?:(?:\d+|filings) (?:promoting|validating)|validation off)\b(.*?)(?:, \d+ queued)?$",
    ]
    .map(of)
    .into()
});

// What stands in brackets: the trees and the states, in words that may say `waiting` of no task.
static BRACKETS: LazyLock<Regex> = LazyLock::new(|| of(r"\([^()]*\)"));

// What a line says of the waiting tasks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Said {
    // the queued tasks it shows, all its counts of them added up; none where it gives no such number
    pub shown: Option<usize>,
    // the clauses that nobody can place: a number that is no known count, or words of waiting tasks with no number
    pub unplaced: Vec<String>,
}

// The first digits of `word`, where it opens with one: `1more` is a number too.
fn digits(word: &str) -> Option<usize> {
    let end = word.find(|c: char| !c.is_ascii_digit());
    word[..end.unwrap_or(word.len())].parse().ok()
}

// What `line` says where `counted` tasks were. With no number called queued the one that is `counted` is taken for the count, whatever
// word is beside it, for the line's words are changed with no build (S3782).
pub fn read(line: &str, counted: usize) -> Said {
    let mut queued: Vec<usize> = Vec::new();
    let mut other: Vec<(Option<usize>, String)> = Vec::new();
    for part in line.split('·') {
        let mut left = part.trim().to_owned();
        for place in PLACES.iter() {
            left = place.replace_all(&left, "$1").into_owned();
        }
        for clause in left.split([',', ';', '(', ')']) {
            let words = clause.split(|c: char| !c.is_alphanumeric());
            let numbers = words.filter_map(digits);
            if clause.contains("queued") {
                queued.extend(numbers);
            } else {
                let numbers = numbers.filter(|n| *n > 0);
                other.extend(numbers.map(|n| (Some(n), clause.trim().to_owned())));
            }
        }
        // `one more queued for a date`
        if !part.trim().starts_with("main change waiting on") {
            let bare = BRACKETS.replace_all(&left, "");
            let bare = BRACKETS.replace_all(&bare, "");
            let waits = |c: &&str| c.contains("queued") || c.contains("wait");
            let none = |c: &&str| !c.contains(|c: char| c.is_ascii_digit());
            let clauses = bare.split([',', ';']).filter(waits).filter(none);
            other.extend(clauses.map(|c| (None, c.trim().to_owned())));
        }
    }
    let mut shown = (!queued.is_empty()).then(|| queued.iter().sum());
    if shown.is_none() && counted > 0 {
        if let Some(i) = other.iter().position(|(n, _)| *n == Some(counted)) {
            other.remove(i);
            shown = Some(counted);
        }
    }
    Said {
        shown,
        unplaced: other.into_iter().map(|(_, c)| c).collect(),
    }
}

#[cfg(test)]
mod tests;

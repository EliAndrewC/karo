// THE PRINT OF A TASK'S QUESTION LISTS IN PARTS (S3152): `make plan-section LISTS=1` prints the first part and names the next, `LISTS=2`. The
// harness saves a command's result past 30,000 characters to a file and shows only its start, so a builder read a long print a second time.

use fancy_regex::Regex;
use std::sync::LazyLock;

// The characters of one part, under the harness's 30,000 with room for the part's own line and a short command beside it.
// PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred
const PART: usize = 28_000;

// A question's title, where a part may open when no list opens late enough in the one before.
static QUESTION: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r"\n[0-9]+\. \*\*").unwrap());

// The byte at which the part that opens `text` ends: before the last list that opens in its second half, else before its last question, else
// after its last whole line, else where the room ends.
fn end(text: &str, room: usize) -> usize {
    let Some((full, _)) = text.char_indices().nth(room) else {
        return text.len();
    };
    let head = &text[..full];
    let list = head.rfind("\n### ").filter(|at| *at >= full / 2);
    let question = || {
        QUESTION
            .find_iter(head)
            .map_while(Result::ok)
            .last()
            .map(|m| m.start())
    };
    let line = || head.rfind('\n');
    list.or_else(question)
        .or_else(line)
        .map_or(full, |at| at + 1)
}

// `text` in parts of at most `room` characters, each with the heading of the list it opens inside of, "" for one that opens at a heading.
fn cut(text: &str, room: usize) -> Vec<(&str, &str)> {
    let mut parts = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let inside = text[..at].lines().rfind(|l| l.starts_with("### "));
        let inside = inside.filter(|_| !rest.starts_with("### "));
        let size = end(rest, room);
        parts.push((inside.unwrap_or(""), &rest[..size]));
        at += size;
    }
    parts
}

// Part `n`, from 1, of the print `text`, or what to say where it has no such part. A print that fits in one part is given as it is.
pub(super) fn part(text: &str, n: usize) -> Result<String, String> {
    let parts = cut(text, PART);
    let of = parts.len();
    if of <= 1 && n == 1 {
        return Ok(text.to_owned());
    }
    let Some((inside, body)) = n.checked_sub(1).and_then(|i| parts.get(i)) else {
        return Err(format!(
            "section: LISTS={n} is no part of this print, which has {of}: LISTS=1 is the first\n"
        ));
    };
    let mut told = format!("==> part {n} of {of}");
    if n < of {
        told += &format!(
            "; the next: the same command with LISTS={}, in a call of its own",
            n + 1
        );
    }
    if !inside.is_empty() {
        told += &format!("\n(goes on) {inside}");
    }
    Ok(format!("{told}\n{body}"))
}

#[cfg(test)]
mod tests;

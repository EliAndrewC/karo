// A question's words on its page: found, tried as a light edit, and put in. A light edit is a question said more clearly, or one added that
// only reminds. What runs a tool or takes a measurement is a step, and a step is a builder's task with its plan review, so a `make`
// command that the question did not name before is refused here.

use std::collections::BTreeSet;

use karo_lane::missed::is_new;

// The counts a page's opening may give of its questions, the first being one.
const WORDS: [&str; 16] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
];

pub(super) fn word(n: usize) -> &'static str {
    n.checked_sub(1)
        .and_then(|i| WORDS.get(i))
        .copied()
        .unwrap_or("many")
}

fn is_heading(line: &str) -> bool {
    line.starts_with("# ") || line.starts_with("## ")
}

// Question `q` of the page `text`, from its title to its last line; the marks above the next title are the next one's.
pub(super) fn section<'a>(text: &'a str, q: &str) -> Option<&'a str> {
    let head = format!("## {q}. ");
    let (mut start, mut end, mut at) = (None, 0, 0);
    for line in text.split_inclusive('\n') {
        let next = at + line.len();
        if start.is_none() {
            if line.starts_with(&head) {
                (start, end) = (Some(at), next);
            }
        } else if is_heading(line) {
            break;
        } else if !line.trim().is_empty() && !line.starts_with("<!--") {
            end = next;
        }
        at = next;
    }
    start.map(|from| text[from..end].trim_end())
}

fn cells(row: &str) -> Vec<&str> {
    row.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

// The commands `text` tells its reader to run, but for the record of the misses, which a question names as its source.
fn commands(text: &str) -> BTreeSet<&str> {
    let named = text.split("`make ").skip(1);
    let end = |c: char| !(c.is_ascii_alphanumeric() || c == '-');
    named
        .filter_map(|t| t.split(end).next())
        .filter(|t| *t != "question-misses")
        .collect()
}

// What is wrong with `new` beside `old`, for a question said again and for one added alike.
fn unfit(old: &str, new: &str) -> Option<String> {
    if let Some(line) = new.lines().skip(1).find(|l| is_heading(l)) {
        return Some(format!(
            "it holds a second title, `{line}`: one question a file"
        ));
    }
    if let Some(run) = commands(new).difference(&commands(old)).next() {
        return Some(format!("it has its reader run `make {run}`, a step and no reminder: file it as a task (make task-add) and answer the row with TASK="));
    }
    let dash = |l: &&str| l.contains(['\u{2013}', '\u{2014}']) && !old.contains(*l);
    let dashed = new.lines().find(dash)?;
    Some(format!(
        "write a hyphen in place of the long dash in: {dashed}"
    ))
}

// Why `new` is no rewording of the question `old`; none where it is one.
pub(super) fn faulty(old: &str, new: &str) -> Option<String> {
    if old == new {
        return Some("it is the question as it stands".to_owned());
    }
    let title = old.lines().next().unwrap_or_default();
    if new.lines().next() != Some(title) {
        return Some(format!("its first line must be the question's title, unchanged, since open tasks hold it: {title}"));
    }
    // a label opens its line, as `- **SETTLED BY**`
    let label = |l: &str| {
        let to = l.strip_prefix("- **").and_then(|r| r.find("**"));
        to.map(|to| l[..to + 6].to_owned())
    };
    let mark = |l: &str| {
        l.trim_start()
            .starts_with("<!--")
            .then(|| l.trim().to_owned())
    };
    let mut kept: Vec<String> = old
        .lines()
        .filter_map(|l| label(l).or_else(|| mark(l)))
        .collect();
    let answers = old
        .split("Answers RN-")
        .skip(1)
        .filter_map(|t| t.split('.').next());
    kept.extend(answers.map(|n| format!("Answers RN-{n}")));
    if let Some(lost) = kept.iter().find(|k| !new.contains(*k)) {
        return Some(format!("it lost `{lost}`, which a tool reads: put it back"));
    }
    unfit(old, new)
}

// The page `text` with the question `new` added after its last: its row in the table, its section, and the count its opening gives. `new`
// opens with its row, `| <title> | yes | no |`, one cell a column after the number, then its section, whose title has no number. The new
// page, the question's number, and its section as it stands there.
fn added(text: &str, new: &str) -> Result<(String, String, String), String> {
    let (row, body) = new.split_once('\n').unwrap_or_default();
    let body = body.trim();
    let title = body
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("## "))
        .unwrap_or_default();
    let table: Vec<&str> = text
        .lines()
        .skip_while(|l| !l.starts_with("| # |"))
        .take_while(|l| l.starts_with('|'))
        .collect();
    let [head, _, rows @ .., last_row] = &table[..] else {
        return Err("the page has no table of its questions".to_owned());
    };
    let rows: Vec<&str> = rows.iter().chain([last_row]).copied().collect();
    let given = cells(row);
    if title.is_empty() || given[0] != title || given.len() + 1 != cells(head).len() {
        return Err(format!("FILE= opens with the question's row, a cell for each column after the first of `{head}`, and then its section, `## <the same title>`, with no number"));
    }
    for (at, cell) in given.iter().enumerate().skip(1) {
        let mut known: BTreeSet<&str> = rows
            .iter()
            .filter_map(|r| cells(r).get(at + 1).copied())
            .collect();
        if known
            .iter()
            .all(|k| ["yes", "no", "if touched"].contains(k))
        {
            known.extend(["yes", "no"]);
        }
        if !known.contains(cell) {
            return Err(format!(
                "the cell `{cell}` of its row is none its column has: {known:?}"
            ));
        }
    }
    if let Some(label) = ["SETTLED BY", "DEEPER WHEN", "From"]
        .iter()
        .find(|l| !body.contains(&format!("\n- **{l}**: ")))
    {
        return Err(format!("its section lacks a line `- **{label}**: ...`"));
    }
    if let Some(why) = unfit("", body) {
        return Err(why);
    }
    let last: usize = cells(last_row)[0].parse().unwrap_or_default();
    let old = section(text, &last.to_string()).ok_or("the table's last question has no section")?;
    let n = last + 1;
    let laid = format!("## {n}. {}", &body[3..]);
    let mut out = text.replacen(last_row, &format!("{last_row}\n| {n} {}", row.trim()), 1);
    out = out.replacen(old, &format!("{old}\n\n{laid}"), 1);
    let (opening, _) = text.split_once(head).unwrap_or_default();
    let counts = |w: &&&str| opening.contains(&format!("{w} questions"));
    match WORDS.iter().find(counts) {
        Some(w) if *w == word(last) => {
            out = out.replacen(
                &format!("{w} questions"),
                &format!("{} questions", word(n)),
                1,
            );
        }
        Some(w) => {
            return Err(format!(
                "its page's opening counts {w} questions and its table {last}: a builder's task"
            ))
        }
        None => {}
    }
    Ok((out, n.to_string(), laid))
}

// The page `text` with question `q` made `new`, `was` its words before: the page, the question's number and its words as they stand there.
pub(super) fn laid(
    text: &str,
    q: &str,
    (was, new): (&str, &str),
) -> Result<(String, String, String), String> {
    if is_new(q) {
        return added(text, new);
    }
    if was.is_empty() || !text.contains(was) {
        return Err(
            "the question's words on its page are no longer those the draft was made from"
                .to_owned(),
        );
    }
    Ok((text.replacen(was, new, 1), q.to_owned(), new.to_owned()))
}

#[cfg(test)]
mod tests;

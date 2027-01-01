// WHAT LETS A SLOW TEST BY: a comment directly above it and its attributes, in one of two forms. The tag, `// SLOW: <why>`, passes one under
// the upper bar. The checklist, `// SLOW, SIGNED:` and then its six questions answered a line each, passes any. It stands by the test and in no list, so that whoever
// changes the test sees it.
//
// The questions stand in `checklist.txt` alone, and the refusal prints them. Each answer is read from its own numbered line: what a line after it says is not read, so that another
// comment under a blank answer does not fill it in. Whether an answer is true is for whoever writes or reviews the test.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten

use karo_base::escape::enough;

// The questions, a numbered line each.
pub(super) const QUESTIONS: &str = include_str!("checklist.txt");
// How many of them, the first ones, a yes to is a cause to mend.
// PROCESS: NONE - a place in the list above
const CAUSES: usize = 4;
// What opens the tag and the checklist.
const TAG: &str = "SLOW:";
const SIGNED: &str = "SLOW, SIGNED:";
// What the refusal prints where an answer goes: copied as it stands, it answers nothing.
const BLANK: &str = "<a few words>";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::rustc) enum Excuse {
    None,
    // a reason, which passes a test under the upper bar
    Tag,
    // the checklist answered, which passes any
    Signed,
    // a tag or a checklist that passes nothing, and why
    Bad(String),
}

// What is wrong with the checklist whose lines are `said`, none where every question is answered as it must be.
fn unanswered(said: &[&str]) -> Option<String> {
    let mut wrong = Vec::new();
    for n in 1..=QUESTIONS.lines().count() {
        let own = format!("{n}.");
        let answer = said.iter().find_map(|l| l.strip_prefix(&own));
        let answer = answer.filter(|a| !a.contains(BLANK));
        let answer = answer.unwrap_or_default().trim();
        let (first, rest) = answer.split_once(',').unwrap_or((answer, ""));
        let first = first.trim();
        if n > CAUSES {
            if !enough(answer) {
                wrong.push(format!("line {n} is not answered in a few words"));
            }
        } else if first.eq_ignore_ascii_case("yes") || answer.to_lowercase().starts_with("yes ") {
            wrong.push(format!("line {n} says yes, which is a cause to mend"));
        } else if !first.eq_ignore_ascii_case("no") || rest.trim().is_empty() {
            wrong.push(format!("line {n} is not answered `no, <a few words>`"));
        }
    }
    (!wrong.is_empty()).then(|| format!("its checklist passes nothing: {}", wrong.join("; ")))
}

// What the lines `above` a test, in the file's order, say for it. The checklist is read where both forms stand.
pub(in crate::rustc) fn read(above: &[String]) -> Excuse {
    let comments = above.iter().filter_map(|l| l.trim().strip_prefix("//"));
    let said: Vec<&str> = comments.map(str::trim).collect();
    if let Some(at) = said.iter().position(|l| l.starts_with(SIGNED)) {
        return unanswered(&said[at + 1..]).map_or(Excuse::Signed, Excuse::Bad);
    }
    match said.iter().find_map(|l| l.strip_prefix(TAG)) {
        None => Excuse::None,
        Some(why) if enough(why.trim()) => Excuse::Tag,
        Some(_) => Excuse::Bad("its tag gives no reason".to_owned()),
    }
}

// What would pass a test refused, `high` where one of them is past the upper bar or holds a checklist.
pub(super) fn forms(high: bool) -> String {
    let tag = "  under 100 ms, a reason directly above the test and its attributes passes it:\n    // SLOW: <why it is slow>\n";
    if !high {
        return tag.to_owned();
    }
    let lines = QUESTIONS.lines().enumerate().map(|(i, q)| {
        let answer = if i < CAUSES { "no, " } else { "" };
        let (n, asked) = q.split_once(". ").unwrap_or(("", q));
        format!("    // {n}. {answer}{BLANK}      <- {asked}\n")
    });
    let lines: String = lines.collect();
    format!("{tag}  at any time, the checklist signed there does, a yes to one of the first {CAUSES} being a cause to mend:\n    // SLOW, SIGNED:\n{lines}")
}

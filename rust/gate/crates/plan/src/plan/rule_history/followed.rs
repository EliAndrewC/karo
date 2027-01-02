// THE EARLIER ATTEMPTS THAT AN ENTRY SAYS IT FOLLOWS: the tasks of its words `a further attempt after S2462, not enough because ...`. WHY: an
// attempt at the same trouble often stands in another decision's history, where neither its text names the rule nor its heading a task of an
// entry that does; the later entry's words are then the one thing that leads to it, and S2462's was left out so (S3749).
//
// Only an entry whose HEADING names the rule is asked. One that names it in its text alone is for the most part about another rule, and so are
// the attempts it follows: asked too, such entries brought 1,840 in place of 387 to the 8,630 that all the rules had (2027-01-01).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed

use std::collections::BTreeSet;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{named_in, tasks, Entry};

// From `further attempt after`, or `at`, to `not enough`, the end of the sentence or clause, or the next bullet.
static FOLLOWS: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(
        r"(?is)\bfurther\s+attempt\s+(?:after|at)\s+(.*?)(?:not\s+enough|[.:;]\s|\n- |\z)",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// The tasks that `text` says it follows, its wrapped lines read as one.
fn told(text: &str) -> BTreeSet<String> {
    let found = FOLLOWS.captures_iter(text).map_while(Result::ok);
    let words = found.filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()));
    words
        .flat_map(|w| tasks(&w.split_whitespace().collect::<Vec<_>>().join(" ")))
        .collect()
}

// The tasks that the entries whose headings name `rule` say they follow.
pub(super) fn followed(naming: &[&Entry], (ident, rule): (&str, &str)) -> BTreeSet<String> {
    let of_it = naming
        .iter()
        .filter(|e| named_in(&e.heading, e.ident == ident, (ident, rule)));
    of_it.flat_map(|e| told(&e.text)).collect()
}

#[cfg(test)]
mod tests;

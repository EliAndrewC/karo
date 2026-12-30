// THE EARLIER ATTEMPTS AT A TASK'S RULE, shown by `make plan-section`, where its builder reads the task and has chosen nothing yet.
//
// WHY: question 2 sent each builder to run `make rule-history`, 273 calls and 40 minutes in most of a day (2026-12-28), and 24 of 50 ran it
// only after their first edit, so the history came too late to change the approach. Here it costs no call of its own.
//
// Shown while question 2 is open: once it is answered, `make decide` names what the answer leaves out. The decision's other entries are
// counted, since `make decide` shows them beside its dispatch.
//
// WHAT A CHANGE NEEDS OF ITS DECISION'S PAGES IS HERE WHOLE (S2550): the rule's own words, the entries that name it and the form of the trigger
// it owes. Told only where each stood, builders opened the card, the history and the `ident.json`, 7.2 M of price a day (2026-12-28).
// And WHERE each is written, as commands (`rule_history/places.rs`, S2955).

use std::fmt::Write as _;
use std::path::Path;

use super::super::super::super::rule::{split, Named, Said, Way, FIELD};
use super::super::super::super::rule_history;
use super::super::{read, said_in, ANSWER, CHANGE};
use super::left_out::as_written;

// The question that the earlier attempts answer.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
const ATTEMPT: usize = 2;

// The form of the trigger that the task `own` owes for the rule `named`.
fn form(own: &str, named: &Named) -> String {
    // a feature's task stands there as `F529.T05`
    let task = own
        .split_once(' ')
        .map_or_else(|| own.to_owned(), |(f, t)| format!("F{f}.{t}"));
    let past = named.way != Way::Serves;
    rule_history::trigger(&task, (&named.ident, &named.rule), past)
}

// Has `section` an answer to question 2?
fn answered(section: &str) -> bool {
    let blocks = read(section);
    let mut asked = blocks
        .iter()
        .filter(|b| b.of == CHANGE.of)
        .flat_map(|b| &b.asked);
    asked.find(|q| q.n == ATTEMPT).is_some_and(|q| {
        let said = said_in(section, q, ANSWER).trim();
        !said.is_empty() && !said.starts_with('<')
    })
}

// What is shown of the rules `said` by the field of `task`, whose section or stub is `section`; "" where nothing is owed.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
pub(super) fn shown(root: &Path, dir: &Path, (task, section): (&str, &str), said: &Said) -> String {
    let named: &[Named] = match said {
        _ if answered(section) => return String::new(),
        Said::None(_) => return String::new(),
        Said::Unsettled => return format!("==> {task}: its field `{FIELD}` names no rule yet; once it does, this command shows what was tried before at that rule and all that its hand-in asks. One that `adds` or `changes` a rule answers a seventh question under the six: `7. **How many past cases would it have caught?**`, its answer `caught <n> of <m>, stopped <n> of <m>` of the sound ones, with what lists them, or `none on record: <where you looked>`, and an eighth where it quotes the GM (docs/process/tooling-checklist.md, 8)\n"),
        Said::Rules(named) => named,
    };
    let own = as_written(dir, task);
    let mut out = format!("==> {task}: WHAT WAS TRIED BEFORE at its rule, for question 2 of a process change. Read it before you choose the approach. It is what the work needs of its decision's pages, and the entries are the form of the one you write last in history.md: open no card, history or ident.json whole; one shown by its heading alone, at its line, where it is of your trouble\n");
    let mut room = rule_history::ROOM;
    for rule in named {
        let cited = rule.cited();
        let found = split(&cited).and_then(|r| rule_history::first(root, r, &own, &mut room));
        let Some(shown) = found else {
            _ = writeln!(out, "{cited}: NOT READ, no history was found here");
            continue;
        };
        _ = write!(
            out,
            "{cited}: {} to read first; {} more in its decision, which `make decide` shows\n{}",
            shown.first.len(),
            shown.others,
            shown.first.concat()
        );
        if !shown.words.is_empty() {
            _ = writeln!(out, "Its card says: {}", shown.words);
        }
    }
    let rules: Vec<(&str, &str)> = named
        .iter()
        .map(|rule| (rule.ident.as_str(), rule.rule.as_str()))
        .collect();
    out += &rule_history::owes(&own, &rules);
    out += &named
        .first()
        .map_or_else(String::new, |rule| form(&own, rule));
    out += &rule_history::places(root, &rules);
    out
}

#[cfg(test)]
mod tests;

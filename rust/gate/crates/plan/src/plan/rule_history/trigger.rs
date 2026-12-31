// What the hand-in asks of a process change, and the form of its trigger, by which nobody opens an `ident.json` to find one. The hand-in's own
// refusal gives the same form (`process_idents/finished.rs`), so that a trigger written from either lacks nothing.

use super::super::rule::HOME;

// The trigger that `task` adds for `rule` of `ident`, after the page it goes in; `past` is the share of past cases, asked of a rule added or
// changed.
//
// WHY two of the three are commands: builders copy the form, and 713 of the 869 triggers that stood on 2026-12-30 had no command at all (S3199).
//
// WHY `clock` stands in it: 7 of the 13 builders told of a missing `clock` on 2026-12-29 had been given a form without it (S3012). It is a choice
// to fill in, since a `false` copied unread would pass a real time off as none.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded
#[must_use]
pub fn trigger_form(task: &str, (ident, rule): (&str, &str), past: Option<&str>) -> String {
    let past = past.map_or_else(String::new, |p| format!("\"past_cases\": \"{p}\", "));
    format!("{HOME}/{ident}/ident.json, a miss being a figure `above` or `below` its line: {{\"kind\": \"looks\", \"task\": \"{task}\", \"rule\": \"{rule}\", {past}\"figures\": {{\"works\": {{\"target\": \"<make target and its words>\", \"figure\": \"<words it prints> ([0-9.]+)\", \"above\": 5, \"before\": 9, \"clock\": <true for a time in seconds or minutes, else false>}}, \"unbroken\": {{\"target\": \"look-script SCRIPT=<a script saved in measurements/> ARGS={{start}}\", \"figure\": \"<words it prints> ([0-9.]+)\", \"above\": 0, \"clock\": <true for a time in seconds or minutes, else false>}}, \"used\": {{\"by_hand\": \"<only where no command or script can count it: what is counted, where, its line>\", \"no_command\": \"<why>\", \"clock\": <true for a time in seconds or minutes, else false>}}}}}}; a figure within its line by its command costs no agent, one `by_hand` is read by an agent once; a change of wording, a message or a document alone has, in place of `figures`, `\"minor\": \"<wording, message or document>: <why it needs no look>\"`; `\"ongoing\": true` on a figure whose miss is damage that goes on")
}

// [`trigger_form`] as it is shown before the work, the share of past cases still to be answered where `past`.
pub(in crate::plan) fn trigger(task: &str, rule: (&str, &str), past: bool) -> String {
    let past = past.then_some("<as question 7 answers>");
    let form = trigger_form(task, rule, past);
    format!("The trigger to add to `triggers` of {form}\n")
}

// All that the hand-in asks of `task`, a change of the rules `named`, so that no run of the checks is needed to learn it.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
pub(in crate::plan) fn owes(task: &str, named: &[(&str, &str)]) -> String {
    let cited: Vec<String> = named
        .iter()
        .map(|(ident, rule)| format!("`PROCESS: {ident}.{rule}`"))
        .collect();
    format!("ITS HAND-IN ASKS ALL OF THIS, a small change's too, so write it before the first `make builder-checks`: an entry naming {task} in each rule's history.md; the line {} above what carries the rule, in a file the work changes; and the trigger below, in the first rule's decision\n", cited.join(", "))
}

// The form of the trigger that the hand-in asks of a process change, by which nobody opens an `ident.json` to find one.

use super::super::rule::HOME;

// The trigger that `task` adds for `rule` of `ident`; the share of past cases is asked where `past`, of a rule added or changed.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded
pub(in crate::plan) fn trigger(task: &str, (ident, rule): (&str, &str), past: bool) -> String {
    let past = if past {
        "\"past_cases\": \"<as question 7 answers>\", "
    } else {
        ""
    };
    format!("The trigger to add to `triggers` of {HOME}/{ident}/ident.json, a miss being a figure `above` or `below` its line: {{\"kind\": \"looks\", \"task\": \"{task}\", \"rule\": \"{rule}\", {past}\"figures\": {{\"works\": {{\"target\": \"<make target and its words>\", \"figure\": \"<words it prints> ([0-9.]+)\", \"above\": 5, \"before\": 9}}, \"unbroken\": {{\"by_hand\": \"<what is counted, where, its line>\", \"no_command\": \"<why no command prints it>\"}}, \"used\": {{<either form>}}}}}}; `\"ongoing\": true` on a figure whose miss is damage that goes on\n")
}

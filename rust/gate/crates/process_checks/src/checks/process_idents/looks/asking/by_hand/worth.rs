// WHETHER A MISS IS WORTH A TASK. A miss that stands is asked four things more by the agent that checked it: whether it is of a kind that is
// always a task, whether it still happens, what it costs in a week, and whether its own line is too strict. One that is let go is `small`: it
// files nothing, its answers stay in the look's record, and its change's next look asks anew. Where the line was too strict, it is put right
// in the trigger. Of the 59 follow-ups that S3241 kept as true, 27 were later found not worth building (2026-12-31, S3341).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at

use serde_json::{json, Value};

use super::super::super::{edited, left_to_agent, words, FIGURES, SMALL};

// How often a miss is seen since the change, at the least, to be one that still happens.
// PROCESS: GUESS
const TIMES: u64 = 3;
// What a follow-up costs to build, in dollars and in a builder's minutes: the middle of 41 finished ones (S3241, 2026-12-31).
// PROCESS: GUESS
const MEND: (&str, u64) = ("2.20", 8);
// The four answers, by their names in the agent's reply.
const ASKED: [&str; 4] = ["always", "still", "cost", "line"];

// Whether the answer `a` gives its evidence for all four questions, without which nothing is let go.
pub fn answered(a: &Value) -> bool {
    ASKED.iter().all(|k| !words(&a["worth"], k).is_empty())
}

// `ident`, an `ident.json`, with each line that the agent found too strict in the look `r` put right in the trigger of `task` and `rule`.
pub fn lines_put_right(ident: String, r: &Value, (task, rule): (&str, &str)) -> String {
    let put = |t: &mut Value| {
        for name in FIGURES {
            let to = &r["figures"][name]["worth"]["line_to"];
            if r["figures"][name]["stands"] != SMALL {
                continue;
            }
            let f = &mut t["figures"][name];
            if left_to_agent(f) {
                let to = words(&r["figures"][name]["worth"], "line_to");
                let said = format!("; its line put right after look {}: {to}", r["look"]);
                let had = words(f, "by_hand").to_owned();
                if !to.is_empty() && !had.is_empty() && !had.contains(&said) {
                    f["by_hand"] = json!(format!("{had}{said}"));
                }
            } else if to.is_number() {
                let side = if f["above"].is_number() {
                    "above"
                } else {
                    "below"
                };
                f[side] = to.clone();
            }
        }
    };
    edited(&ident, task, rule, &put).unwrap_or(ident)
}

// The four questions, as the agent's page asks them.
pub fn questions() -> String {
    let (dollars, minutes) = MEND;
    format!("A miss that stands after those four is true. A task is filed only for one that is worth it too, so answer these four in `worth`, each with
its evidence: the cases and their times, the count, how the cost was reckoned.

1. `always`: is it work lost, a wrong result nobody saw, a guard that refuses what is right again and again, or a check that cannot run? Then
   it is always a task: answer `missed` or `far`, whatever the next three say.
2. `still`: does it still happen? It does where it was seen {TIMES} times or more since the change, and in the days last read. Seen once or twice, or
   not of late: answer `small`.
3. `cost`: what does it cost in a week, in builders' minutes, tokens, turns or wrong answers? Where that is less than its mend, some
   {dollars} dollars and {minutes} minutes of a builder: answer `small`.
4. `line`: is the line itself too strict, such as 0 allowed of many, or missed by a little? Then answer `small`, with the line it should have in
   `line_to`: a number where a command prints the figure, else words. A tool puts it into the trigger.
")
}

#[cfg(test)]
mod tests;

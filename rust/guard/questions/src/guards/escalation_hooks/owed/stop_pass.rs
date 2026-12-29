// A HOLD ANSWERED BY A COMMAND: `make stop-pass RULE=owed|unfiled|underway|pool-idle WHY="<reason>"` passes the hold standing now, and no other. The reason
// is the log's and the process reviewer's, never the GM's, so it stands in no message to them; and it is given to one hold, whose
// lines it is kept with, so it cannot be written ahead of every Stop as the lines `OWED_OK:` and `UNFILED_OK:` were.
//
// `karo-stop-passes.jsonl`, in the clone's common git directory, holds one row a pass: `utc`, `rule`, `why`, and `key`, the hash of the
// lines the rule last held over (the escalation state's `<rule>_seen`; of the lane rule, what `karo_lane::stop_pass` keeps). A Stop held over other lines asks again.

use std::path::Path;

use karo_base::escape::enough;
use karo_hooks::protocol::Reply;
use karo_lane::stop_pass;
use serde_json::json;

use super::{dir, no, now, ok, record, rows, stamp, write_rows};
use crate::guards::escalation_hooks::{get, read_state};

// A reason is under this many characters. The reasons given on the lines this command replaced were half of all the session wrote on
// 2026-12-24.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
const LONGEST: usize = 100;

// The rules a pass answers.
pub(crate) const RULES: [&str; 4] = ["owed", "unfiled", "underway", stop_pass::LANE];

// The reason the hold of `rule` over the lines hashed `key` was passed with, none where it was not.
pub(crate) fn given(clone: &Path, rule: &str, key: &str) -> Option<String> {
    stop_pass::given(&dir(clone), rule, key)
}

// `make stop-pass`.
pub(super) fn pass(clone: &Path, rule: &str, why: &str) -> Reply {
    if !RULES.contains(&rule) || !enough(why) {
        return no(&format!(
            "make stop-pass: RULE= is one of {} and WHY=\"<reason>\" is two words or more",
            RULES.join(", ")
        ));
    }
    let long = why.trim().chars().count();
    if long >= LONGEST {
        return no(&format!(
            "make stop-pass: WHY is {long} characters; say it in under {LONGEST}"
        ));
    }
    let key = if rule == stop_pass::LANE {
        stop_pass::held(&dir(clone))
    } else {
        get(&read_state(clone), &format!("{rule}_seen"))
    };
    if key.is_empty() {
        return no(&format!(
            "make stop-pass: no Stop has been held by the {rule} rule, so there is nothing to pass"
        ));
    }
    if !stop_pass::excuses(&key, why) {
        return no("make stop-pass: an owed dispatch or a stall passes only for a stop the GM asked for or the soft cap's set-down, which WHY= names");
    }
    let path = stop_pass::file(&dir(clone));
    let mut all = rows(&path);
    all.push(json!({"utc": stamp(now()), "rule": rule, "why": why, "key": key}));
    if !write_rows(&path, &all) {
        return no("make stop-pass: the pass could not be written");
    }
    record(rule, "escaped", why, "stop-pass");
    ok(format!(
        "the {rule} hold is passed for the lines it named: {why}"
    ))
}

#[cfg(test)]
mod tests;

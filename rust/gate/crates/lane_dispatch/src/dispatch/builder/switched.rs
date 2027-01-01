// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed`
// A batch's fix-up builder, or the correctness tier's repair builder, whose key ran out of credit, resumed on the next account
// (`crate::dispatch::account::refused`): its `owed` line and its `dispatch` move written again with the new process and output, so that
// every reader finds the one at work, no one woken.

use std::path::Path;

use karo_lane::lane_wake::agent::{LOG, PID};
use serde_json::{json, Value};

use crate::dispatch::account::refused;
use crate::dispatch::run::restart::At;
use crate::dispatch::DISPATCH;
use crate::{log, moves};

// Resumes each builder of the `stranded` lines whose key was refused, under its repair's turn; the lines written. One that cannot be
// started is left as any stranded one.
#[must_use]
pub fn resume(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    stranded: &dyn Fn() -> Vec<Value>,
) -> Vec<Value> {
    let at = At { common, env, now };
    let mut made = Vec::new();
    for l in stranded() {
        let out = l[LOG].as_str().unwrap_or_default();
        let Some(was) = refused::found(at, out) else {
            continue;
        };
        let Some(_turn) = super::claimed(common, &l, stranded) else {
            continue;
        };
        let Ok((sent, on)) = was.go(at, None) else {
            continue;
        };
        let again = |l: &Value| {
            let mut m = l.as_object().cloned().unwrap_or_default();
            m.remove("utc");
            m.remove("event");
            m.insert(PID.to_owned(), json!(sent.pid));
            m.insert(LOG.to_owned(), json!(sent.log.to_string_lossy()));
            Value::Object(m)
        };
        made.extend(log::written(common, now, "owed", &again(&l)));
        let lines = log::read(common);
        let first = lines
            .iter()
            .rfind(|d| d["move"] == DISPATCH && d[LOG] == out);
        if let Some(d) = first {
            let mut mv = again(d);
            on.note(&mut mv);
            made.extend(log::written(common, now, moves::MOVE, &mv));
        }
    }
    made
}

#[cfg(test)]
mod tests;

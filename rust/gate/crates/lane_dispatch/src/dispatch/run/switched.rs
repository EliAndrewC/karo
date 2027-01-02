// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed`
// A run-list builder whose key ran out of credit, resumed on the next account (`crate::dispatch::account::refused`). Its dispatch line is
// written again with the new process and output, [`BEGAN`] keeping when its work began, and the old one's [`ENDED`] move says
// [`SWITCHED`]: no try of its task ([`super::restart::attempts`]), no failure, and no one woken.

use std::path::Path;

use karo_gate_task_base::run_held;
use karo_lane::lane_wake::INFO;
use serde_json::{json, Value};

use super::{launch, one_path, repair_of, restart, resume, room, said, DISPATCHED, ENDED, WHY};
use crate::dispatch::account::{self, refused};
use crate::dispatch::{alone, stderr_of};
use crate::{log, moves};

// The field of a resumed builder's dispatch line: when the builder first started.
pub const BEGAN: &str = "began";
// The field of an [`ENDED`] move naming the account the builder went on upon.
pub const SWITCHED: &str = "switched";

// Whether the builder of dispatch `d` went on upon another account, by its end in `lines`.
pub(super) fn of(lines: &[Value], d: &Value) -> bool {
    lines.iter().any(|l| {
        restart::is(l, ENDED) && l["agent_log"] == d["agent_log"] && l[SWITCHED].is_string()
    })
}

// Whether the builder of dispatch `d` was resumed on another account and ended at once, its session not taken up: it did no work, so it
// counts as no try.
pub(super) fn never_began(d: &Value) -> bool {
    let out = d["agent_log"].as_str().filter(|_| d[BEGAN].is_string());
    let said = out.and_then(|o| std::fs::read_to_string(stderr_of(Path::new(o))).ok());
    said.is_some_and(|s| s.trim_start().starts_with(alone::NOT_RESUMED))
}

// The ended builder of dispatch `d` resumed on the next account: the lines written, none of them while it waits for memory or for its
// task's briefing lock. None where its end is any other's to read: its key was not refused, its tree is no longer its task's, or it
// could not be started.
pub(super) fn resumed(at: restart::At<'_>, d: &Value) -> Option<Vec<Value>> {
    let restart::At { common, env, now } = at;
    let was = refused::found(at, d["agent_log"].as_str()?)?;
    if !resume::holds(common, d) {
        return None;
    }
    if !room(common, env) {
        return Some(Vec::new());
    }
    let name = d["task"].as_str().unwrap_or_default();
    let _turn = repair_of(name).map(|r| one_path::turn(common, r, one_path::WAIT_S));
    let briefing = launch::briefing(common, env, name, run_held::BRIEFS);
    if briefing.missed() {
        return Some(Vec::new());
    }
    let (sent, on) = was.go(at, d[account::FIELD].as_str()).ok()?;
    let mut mv = d.clone();
    for k in ["utc", "event", account::ON, account::PASSED] {
        mv.as_object_mut()?.remove(k);
    }
    if mv[BEGAN].is_null() {
        mv[BEGAN] = d["utc"].clone();
    }
    mv["pid"] = json!(sent.pid);
    mv["agent_log"] = json!(sent.log.to_string_lossy());
    on.note(&mut mv);
    let made = log::written(common, now, moves::MOVE, &mv);
    debug_assert_eq!(mv["move"], DISPATCHED);
    let line = format!(
        "lane: {}'s API key has no credit left; the runner resumed its builder for {name} on {}, its tree and session kept",
        was.account,
        on.said()
    );
    let owed = json!({"why": WHY, "task": name, "line": line, INFO: true});
    let end = json!({"move": ENDED, "task": name, "agent_log": d["agent_log"], "owes": true, SWITCHED: on.name});
    Some(
        made.into_iter()
            .chain(said(common, now, &owed, &end))
            .collect(),
    )
}

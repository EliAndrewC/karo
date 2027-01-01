// A `check-wave` run's rows: the key each is known by, the pairing of an agent with its row, and a refused run's rows dropped.

use std::path::Path;

use serde_json::{json, Value};

use super::{
    apply_marks, collapsed, dispatches, map_mut, reply, subjects_of, t_of, text, wave_of,
    wave_waits,
};
use karo_base::sha256;
use karo_text::pyjson::falsy;

// A workflow dispatch's key: its collapsed prompt's sha256, 16 hex digits.
#[must_use]
pub fn wave_key(t: &str) -> String {
    sha256::hex(collapsed(t).as_bytes())
        .chars()
        .take(16)
        .collect()
}

// A workflow agent's task text, whitespace collapsed: its first three user messages, each with the harness's frame line taken off
// (`karo_base::harness`).
fn task_texts(transcript: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(lines) = reply::read_lossy(Path::new(transcript)) else {
        return out;
    };
    for raw in karo_text::py_text::py_lines(&lines) {
        let Ok(line) = serde_json::from_str::<Value>(raw) else {
            continue;
        };
        let msg = line.get("message").unwrap_or(&Value::Null);
        if text(msg, "role") != "user" {
            continue;
        }
        out.push(collapsed(&karo_base::harness::task_text(&message_text(
            msg.get("content"),
        ))));
        if out.len() >= 3 {
            break;
        }
    }
    out
}

fn message_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter(|p| p.is_object())
            .map(|p| p.get("text").and_then(Value::as_str).unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

fn prefix_hash(t: &str, n: usize) -> String {
    let prefix: String = t.chars().take(n).collect();
    sha256::hex(prefix.as_bytes()).chars().take(16).collect()
}

// Pairs a workflow agent that no `PostToolUse` gave an id to with the wave dispatch whose prompt opens its task text, and marks that
// dispatch running.
pub fn pair_wave(state: &mut Value, agent_id: &str, transcript: &str, now: f64) {
    if agent_id.is_empty() || dispatches(state).iter().any(|d| text(d, "aid") == agent_id) {
        return;
    }
    let texts = task_texts(transcript);
    let ds = map_mut(state, "dispatches");
    let mut hits: Vec<(String, u64, bool, f64)> = ds
        .iter()
        .filter(|(_, d)| {
            !falsy(d.get("wave"))
                && texts.iter().any(|t| {
                    prefix_hash(
                        t,
                        usize::try_from(d.get("wave_len").and_then(Value::as_u64).unwrap_or(0))
                            .unwrap_or(0),
                    ) == text(d, "wave")
                })
        })
        .map(|(id, d)| {
            (
                id.clone(),
                d.get("wave_len").and_then(Value::as_u64).unwrap_or(0),
                text(d, "state") != "pending",
                t_of(d),
            )
        })
        .collect();
    hits.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)).then(a.3.total_cmp(&b.3)));
    let Some(tid) = hits.into_iter().map(|h| h.0).find(|tid| {
        let d = &ds[tid];
        wave_waits(text(d, "state"), !falsy(d.get("reply")), t_of(d), now)
    }) else {
        return;
    };
    ds[&tid]["aid"] = json!(agent_id);
    ds[&tid]["state"] = json!("running");
    // No `PostToolUse` launches a wave's row, so its reading marks are applied here; without them the sentences and notes it read would
    // count as unread at the next round. The marks of every row of the run are applied at the run's first return: applied at each row's
    // own, a row's reset of its fresh round's edits would wipe the edits a sibling had recorded there, which the freeze reads.
    let run: Vec<String> = ds
        .iter()
        .filter(|(k, d)| same_run(k, &tid) && d.get("marks").is_some())
        .map(|(k, _)| k.clone())
        .collect();
    for k in run {
        let mut d = state["dispatches"][&k]
            .as_object()
            .cloned()
            .unwrap_or_default();
        apply_marks(state, &mut d);
        state["dispatches"][&k] = Value::Object(d);
    }
}

// The pages whose edits and flags a launch of call `tid` or a return of agent `aid` may change: its own rows', or, for an agent no row
// names yet, every wave row's that [`pair_wave`] could give it or whose marks it could apply.
pub(crate) fn touched(state: &Value, tid: &str, aid: &str) -> Vec<String> {
    let rows = state.get("dispatches").and_then(Value::as_object);
    let rows: Vec<(&String, &Value)> = rows.into_iter().flatten().collect();
    let own = |(k, d): &&(&String, &Value)| *k == tid || (!aid.is_empty() && text(d, "aid") == aid);
    let mut of: Vec<&Value> = rows.iter().filter(own).map(|(_, d)| *d).collect();
    if of.is_empty() {
        let waits = |d: &&Value| wave_of(d) && (falsy(d.get("reply")) || d.get("marks").is_some());
        of = rows.iter().map(|(_, d)| *d).filter(waits).collect();
    }
    of.into_iter().flat_map(subjects_of).collect()
}

// Whether two wave rows were dispatched by one `check-wave` run: a row is `wave:<run>:<tag>`, the run its Workflow call's id.
fn same_run(a: &str, b: &str) -> bool {
    let run = |t: &str| t.match_indices(':').nth(1).map(|(i, _)| t[..i].to_owned());
    a == b || run(a).is_some_and(|r| run(b) == Some(r))
}

// Drops the dispatches of a refused `check-wave` run: it launches nothing, so none of them may freeze a page.
// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.units_guarded
pub fn drop_run(cwd: &str, prefix: &str) {
    let Some(path) = super::super::state_path(cwd).filter(|p| p.is_file()) else {
        return;
    };
    let Some(held) = super::super::locked(&path) else {
        return;
    };
    let mut state = super::super::load(&path);
    if let Some(ds) = state.get_mut("dispatches").and_then(Value::as_object_mut) {
        ds.retain(|t, _| !t.starts_with(prefix));
    }
    let _ = super::super::store::save_state(&path, &mut state, karo_os::iso::now());
    drop(held);
}

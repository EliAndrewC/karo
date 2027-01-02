// A session's own agent that has gone silent. The harness tells a session when its agent ends and says nothing when one hangs. The
// prompt's guard (`agent_stall_hooks`) names an agent that the model never answered, but only once the GM writes, and never one
// hung inside a tool call, whose transcript ends as that of an agent at work in a long call does. The lane's runner watches the
// builders it started (`karo_lane::lane_wake::silent`), and those are no agents of the session's.
//
// So an agent under the session, launched by it, by another agent or by a workflow, is a finding where its transcript has not been
// written for [`SILENT_S`] and its last message shows that it is not done: a tool call with no result, or a record that waits for the
// model's reply. It is said once and then hourly, with its last tool and the minutes it has been silent. The watchdog stops no agent,
// because only its session can.
//
// - It must still run by its starter's transcript (`set_down_hooks::still_running`), as one killed with its process may end on a tool's
//   result. No transcript tells the end of a workflow's agent, so that one is judged by its own alone.
// - An agent that ended its turn on words of its own waits on its own background work or is done: the idle check names one of those
//   that stalled (`set_down_hooks/stalls.rs`).
// - One silent for more than [`RECENT_S`], or that the session has acknowledged (`agent-stall-hooks.sh ack`), is passed over.
// - One launched in the foreground is not seen: its starter waits in that call, and is named itself where it is an agent.
//
// PROCESS: AGENT_STALL_REPORTED.silent_agent_woken

use std::path::{Path, PathBuf};

use karo_event_log::agents::meta;
use karo_os::transcript::{kind_of, last_record, ENDED, WAITING};
use karo_set_down::guards::set_down_hooks::still_running;
use serde_json::{json, Value};

use super::find::last_write;
use super::stall::{period, said, AGAIN_S};
use super::Finding;

// CONVENTION, a knob (`LANE_WATCHDOG_SILENT_S`): how long an agent at work may write nothing. Of 105,473 silences of 1,500 agents at
// work (2027-01-02) the longest was 601 s, a command at the Bash tool's own limit, but for one pause that three agents shared.
// PROCESS: AGENT_STALL_REPORTED.silent_agent_woken
pub const SILENT_S: f64 = 900.0;
pub const SILENT_KNOB: &str = "LANE_WATCHDOG_SILENT_S";
// The two days past which the prompt's guard passes an agent over too (`AGENT_RECENT_S`).
// PROCESS: AGENT_STALL_REPORTED.silent_agent_woken
const RECENT_S: f64 = 172_800.0;
// The finding's kind in the watchdog's log.
pub const KIND: &str = "agent-silent";
// GUESS: the most characters of a tool's input that are said, one line of a terminal.
// PROCESS: GUESS
const SHOWN: usize = 100;

// The last tool call in a record's content: its name, and its command, path or description, cut to [`SHOWN`] characters.
fn tool(record: &Value) -> Option<String> {
    let call = record["message"]["content"]
        .as_array()?
        .iter()
        .rfind(|b| b["type"] == "tool_use")?;
    let name = call["name"].as_str()?;
    let input = ["command", "file_path", "description"]
        .iter()
        .find_map(|k| call["input"][k].as_str());
    let Some(input) = input else {
        return Some(name.to_owned());
    };
    let words = input.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = words.chars().take(SHOWN).collect();
    let more = if cut.len() < words.len() { "..." } else { "" };
    Some(format!("{name} (`{cut}{more}`)"))
}

// What the agent whose transcript holds `text` stands at, its last tool named; none where its last message ends its turn. A record
// that is no message, as what a hook attached, says nothing of it.
#[must_use]
pub fn stands_at(text: &str) -> Option<String> {
    let mut messages = text
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|r| matches!(kind_of(r), Some(WAITING | ENDED | "assistant")));
    let last = messages.next()?;
    let waits = kind_of(&last) == Some(WAITING);
    match tool(&last) {
        Some(t) => Some(format!("its last tool {t} has given no result")),
        None if waits => Some(messages.find_map(|r| tool(&r)).map_or_else(
            || "it called no tool and the model has not replied".to_owned(),
            |t| format!("its last tool {t} is done and the model has not replied since"),
        )),
        None => None,
    }
}

// The transcripts under the session's `subagents` directory `dir`, each with its agent's id and the workflow run that launched it.
pub(super) fn transcripts(dir: &Path) -> Vec<(String, Option<String>, PathBuf)> {
    let listed = |d: &Path| -> Vec<PathBuf> {
        let entries = std::fs::read_dir(d).into_iter().flatten().flatten();
        entries.map(|e| e.path()).collect()
    };
    let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned());
    let mut dirs = vec![(None, dir.to_path_buf())];
    dirs.extend(
        listed(&dir.join("workflows"))
            .into_iter()
            .map(|d| (name(&d), d)),
    );
    let mut out: Vec<_> = dirs
        .iter()
        .flat_map(|(run, d)| listed(d).into_iter().map(move |f| (run.clone(), f)))
        .filter_map(|(run, f)| {
            let id = name(&f)?
                .strip_prefix("agent-")?
                .strip_suffix(".jsonl")?
                .to_owned();
            Some((id, run, f))
        })
        .collect();
    out.sort();
    out
}

// Each agent under the session of `transcript` silent past `bound` at `now` that `log`, the watchdog's log, has not said this hour. None
// where the session is not known.
// PROCESS: AGENT_STALL_REPORTED.silent_agent_woken
#[must_use]
pub fn silent(transcript: Option<&Path>, (now, bound): (f64, f64), log: &[Value]) -> Vec<Finding> {
    let Some(transcript) = transcript else {
        return Vec::new();
    };
    let own = transcript.with_extension("");
    let dir = own.join("subagents");
    let judge = |(id, run, file): &(String, Option<String>, PathBuf)| {
        let since = last_write(Some(file))?;
        let n = period(since, now, bound, AGAIN_S)?;
        let key = format!("{id}@{}#{n}", super::stamp(since));
        if now - since > RECENT_S
            || said(log, KIND, &key)
            || own.join("stall-ack").join(id).exists()
        {
            return None;
        }
        // most are agents whose turn is over: their end alone is read, not their whole transcript at each check
        let end = last_record(file)?;
        if kind_of(&end) == Some("assistant") && tool(&end).is_none() {
            return None;
        }
        let at = stands_at(&std::fs::read_to_string(file).ok()?)?;
        if run.is_none() && !still_running(transcript, id).unwrap_or(false) {
            return None;
        }
        let meta = meta(file.parent()?, id).unwrap_or_default();
        let what = meta["description"].as_str().unwrap_or("no description");
        let (whose, act) = match (run, meta["parentAgentId"].as_str()) {
            (Some(run), _) => (
                format!(" of the workflow {run}"),
                format!(
                    "stop that workflow (TaskStop) and resume it (Workflow, resumeFromRunId {run})"
                ),
            ),
            (None, Some(starter)) => (
                format!(", started by your agent {starter},"),
                format!("tell its starter (SendMessage to {starter}), or stop it (TaskStop {id})"),
            ),
            (None, None) => (
                String::new(),
                format!("stop it (TaskStop {id}) and launch its work again"),
            ),
        };
        Some(Finding {
            kind: KIND,
            line: format!(
                "watchdog: your agent {id} (\"{what}\"){whose} has written nothing for {:.0} minutes - {at}. Where that is no long call at \
                 work, {act}; to hear no more of it: scripts/hooks/agent-stall-hooks.sh ack {} {id}",
                ((now - since) / 60.0).floor(),
                dir.display()
            ),
            evidence: json!({"key": key, "since": super::stamp(since), "agent": id}),
        })
    };
    transcripts(&dir).iter().filter_map(judge).collect()
}

#[cfg(test)]
mod tests;

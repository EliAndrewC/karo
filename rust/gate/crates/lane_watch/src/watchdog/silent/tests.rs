// A session's agent that has gone silent, over stand-in transcripts: named past the bound with its last tool, once an hour, and never
// one that ended, that waits on its own work, that was acknowledged or that is two days old.

use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{silent, stands_at, KIND, SILENT_S};

// When each agent here last wrote.
const WROTE: u32 = 1_800_000_000;

fn call(name: &str, input: &Value) -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": name, "input": input}]}})
}

fn result() -> Value {
    json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "ok"}]}})
}

fn says(text: &str) -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "text", "text": text}]}})
}

fn text(records: &[Value]) -> String {
    records.iter().map(|r| format!("{r}\n")).collect()
}

// The record of a background launch of agent `id`.
fn launched(id: &str) -> String {
    json!({"toolUseResult": {"status": "async_launched", "agentId": id}}).to_string()
}

struct World {
    t: TempDir,
    session: PathBuf,
}

impl World {
    fn new(tag: &str) -> Self {
        let t = TempDir::new(tag);
        std::fs::create_dir_all(t.path().join("s/subagents")).unwrap();
        let session = t.path().join("s.jsonl");
        std::fs::write(&session, "").unwrap();
        Self { t, session }
    }

    fn tell(&self, line: &str) {
        let was = std::fs::read_to_string(&self.session).unwrap();
        std::fs::write(&self.session, format!("{was}{line}\n")).unwrap();
    }

    // An agent the session launched, its transcript `records` last written at [`WROTE`].
    fn agent(&self, id: &str, records: &[Value]) {
        self.tell(&launched(id));
        Self::wrote(&self.dir(), id, records);
    }

    // The transcript of agent `id` in `dir`, last written at [`WROTE`].
    fn wrote(dir: &Path, id: &str, records: &[Value]) {
        std::fs::create_dir_all(dir).unwrap();
        let file = dir.join(format!("agent-{id}.jsonl"));
        std::fs::write(&file, text(records)).unwrap();
        let f = std::fs::File::options().write(true).open(&file).unwrap();
        f.set_modified(UNIX_EPOCH + Duration::from_secs(WROTE.into()))
            .unwrap();
    }

    fn dir(&self) -> PathBuf {
        self.t.path().join("s/subagents")
    }

    fn after(&self, secs: f64, log: &[Value]) -> Vec<super::Finding> {
        let at = (f64::from(WROTE) + secs, SILENT_S);
        silent(Some(&self.session), at, log)
    }
}

// An agent hung inside a command is named once past the bound, with its description, its last tool and the minutes, and again an
// hour later. It would catch the hung agent that the prompt's guard takes for one at work.
// Asserts AGENT_STALL_REPORTED.silent_agent_woken.
#[test]
fn an_agent_hung_in_a_tool_call_is_said_once_an_hour_with_its_last_tool() {
    let w = World::new("lane-watchdog-silent");
    w.agent("a1", &[call("Bash", &json!({"command": "make\n  x"}))]);
    std::fs::write(
        w.dir().join("agent-a1.meta.json"),
        r#"{"description": "spec amend"}"#,
    )
    .unwrap();
    assert!(w.after(SILENT_S - 1.0, &[]).is_empty());
    let found = w.after(SILENT_S + 130.0, &[]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].line,
        format!(
            "watchdog: your agent a1 (\"spec amend\") has written nothing for 17 minutes - its last tool Bash (`make x`) has given no \
             result. Where that is no long call at work, stop it (TaskStop a1) and launch its work again; to hear no more of it: \
             scripts/hooks/agent-stall-hooks.sh ack {} a1",
            w.dir().display()
        )
    );
    let log = [json!({"event": "wake", "found": [{"kind": KIND, "evidence": found[0].evidence}]})];
    assert!(w.after(SILENT_S + 190.0, &log).is_empty());
    assert_eq!(w.after(SILENT_S + 3_600.0, &log).len(), 1);
}

// An agent that its session was told the end of is never named, whatever its transcript ends on; nor is one that ended its turn to
// wait on its own run, a shell, which has no transcript, an acknowledged agent or one silent for over two days.
// Asserts AGENT_STALL_REPORTED.silent_agent_woken.
#[test]
fn an_ended_an_acknowledged_and_an_old_agent_are_passed_over() {
    let w = World::new("lane-watchdog-silent-over");
    w.agent("a1", &[result()]);
    w.agent("a2", &[result(), says("my run goes on")]);
    w.tell(r#"{"toolUseResult": {"backgroundTaskId": "b1"}}"#);
    let late = SILENT_S + 1.0;
    let found = w.after(late, &[]);
    assert!(found.len() == 1 && found[0].line.contains("(\"no description\")"));
    assert!(w.after(172_801.0, &[]).is_empty());
    let acks = w.t.path().join("s/stall-ack");
    std::fs::create_dir_all(&acks).unwrap();
    std::fs::write(acks.join("a1"), "").unwrap();
    assert!(w.after(late, &[]).is_empty());
    std::fs::remove_file(acks.join("a1")).unwrap();
    w.tell(
        "<task-notification><task-id>a1</task-id><status>completed</status></task-notification>",
    );
    assert!(w.after(late, &[]).is_empty());
    let at = (f64::from(WROTE) + late, SILENT_S);
    assert!(silent(None, at, &[]).is_empty());
    assert!(silent(Some(Path::new("/no/such.jsonl")), at, &[]).is_empty());
    // with no transcript of the session to tell what runs, none is named
    std::fs::remove_file(&w.session).unwrap();
    assert!(w.after(late, &[]).is_empty());
}

// An agent that another agent launched and one that a workflow launched are named too, each with who can act on it; the nested one only
// while its starter's transcript tells no end of it. The starter itself ended its turn to wait, and is not named.
// Asserts AGENT_STALL_REPORTED.silent_agent_woken.
#[test]
fn an_agent_of_an_agent_and_one_of_a_workflow_are_said() {
    let w = World::new("lane-watchdog-silent-nested");
    let starter = serde_json::from_str::<Value>(&launched("c1")).unwrap();
    w.agent("a1", &[starter.clone(), says("waiting on c1")]);
    World::wrote(&w.dir(), "c1", &[result()]);
    let meta = r#"{"description": "a check", "parentAgentId": "a1"}"#;
    std::fs::write(w.dir().join("agent-c1.meta.json"), meta).unwrap();
    World::wrote(&w.dir().join("workflows/wf_9"), "d1", &[result()]);
    let late = SILENT_S + 1.0;
    let lines: Vec<String> = w.after(late, &[]).into_iter().map(|f| f.line).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("agent c1 (\"a check\"), started by your agent a1, has written"));
    assert!(lines[0].contains("tell its starter (SendMessage to a1)"));
    assert!(lines[1].contains("agent d1 (\"no description\") of the workflow wf_9 has written"));
    assert!(lines[1].contains("resumeFromRunId wf_9"));
    let told = json!({"type": "user", "message": {"content": "<task-notification><task-id>c1</task-id></task-notification>"}});
    World::wrote(&w.dir(), "a1", &[starter, told, says("done")]);
    assert_eq!(w.after(late, &[]).len(), 1);
}

// What the last message says: a call with no result, a reply the model owes, or a turn that is over. What a hook attached after it
// does not hide it, as it follows many a tool's result.
// Asserts AGENT_STALL_REPORTED.silent_agent_woken.
#[test]
fn the_last_message_says_what_an_agent_stands_at() {
    let hook = json!({"type": "attachment", "attachment": {"type": "hook_success"}});
    let read = call("Read", &json!({"file_path": "/a"}));
    let waits = "its last tool Read (`/a`) is done and the model has not replied since";
    let ask = json!({"type": "api-request"});
    for end in [
        vec![read.clone(), result()],
        vec![read.clone(), result(), hook.clone(), ask],
    ] {
        assert_eq!(stands_at(&text(&end)).as_deref(), Some(waits));
    }
    let first = json!({"type": "user", "message": {"content": "do it"}});
    assert_eq!(
        stands_at(&text(&[first])).as_deref(),
        Some("it called no tool and the model has not replied")
    );
    let list = call("ListAgents", &json!({}));
    assert_eq!(
        stands_at(&text(&[list])).as_deref(),
        Some("its last tool ListAgents has given no result")
    );
    let long = call("Bash", &json!({"command": "x".repeat(101)}));
    let cut = format!("Bash (`{}...`)", "x".repeat(100));
    assert!(stands_at(&text(&[long])).unwrap().contains(&cut));
    let stopped = json!({"type": "user", "message": {"content": [{"type": "text", "text": "[Request interrupted by user]"}]}});
    for over in [vec![says("done"), hook], vec![read, stopped], vec![]] {
        assert_eq!(stands_at(&text(&over)), None);
    }
}

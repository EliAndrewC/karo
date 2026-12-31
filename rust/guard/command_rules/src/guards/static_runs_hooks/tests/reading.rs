// How little of the logs a count reads and holds.

use super::closing::reached;
use super::*;

// The places in `lines` of the rows the reader `rows` holds of a log of them.
fn held(tag: &str, lines: &[Value], rows: &dyn Fn(&Path) -> Vec<Value>) -> Vec<usize> {
    let d = clone(tag, &[], lines);
    let kept = rows(&d.join(".git/karo-events").join(format!("{F}.jsonl")));
    let at = |row: &Value| lines.iter().position(|l| l == row).unwrap();
    kept.iter().map(at).collect()
}

// Catches a reading that holds rows no answer asks: every row of a 62 MB log was held in 560 MB, past the guard's bound (S1870).
// Asserts STATIC_RUNS_PER_TASK.count_from_landing.
#[test]
fn a_run_count_holds_only_the_tasks_runs_and_landings() {
    let t = "2026-11-20T10:01:00.000Z";
    let mut lines = ran("a", t, "T06").to_vec();
    // a run's end line is found by its call's id, whatever task it is filed under
    lines[1]["task"] = json!("T09");
    lines.extend(ran("b", t, "T07"));
    lines.push(end(t, &["T06"], true, 0));
    lines.push(reached(t, "T06"));
    lines.push(json!({"ev": "Phase", "step": "build", "task": "T06"}));
    lines.push(json!({"ev": "PreToolUse", "id": "c", "makes": ["fmt", "static"], "task": "T06"}));
    lines.push(json!({"ev": "PostToolUseFailure", "id": "c"}));
    lines.push(json!({"ev": "PreToolUse", "id": "d", "make": "fmt", "task": "T06"}));
    lines.push(json!({"ev": "Stop", "task": "T06"}));
    let kept = held("held-runs", &lines, &|log| rows(log, "T06"));
    assert_eq!(kept, [0, 1, 4, 5, 7, 8]);
    assert!(rows(Path::new("/nowhere/x.jsonl"), "T06").is_empty());
}

// Catches the same at a `make decide`, the call S1870 saw pass its bound, for a builder by its `agent_id` and a session by its own.
// Asserts STATIC_RUNS_PER_TASK.closing_order_told.
#[test]
fn a_decide_holds_only_its_callers_edits_and_runs_and_the_landings() {
    let row = |ev: &str, tool: &str, id: &str, make: &str| json!({"ev": ev, "tool": tool, "id": id, "make": make, "sid": "s1", "by": "b1"});
    let mut lines = vec![
        row("PostToolUse", "Edit", "e", ""),
        row("PreToolUse", "Bash", "a", "builder-checks"),
        row("PostToolUse", "Bash", "a", "builder-checks"),
        row("PreToolUse", "Bash", "b", "fmt"),
        row("PostToolUse", "Bash", "b", "fmt"),
        row("Stop", "", "", ""),
        end("2026-11-20T10:01:00.000Z", &["T06"], true, 0),
        json!({"ev": "Phase", "step": "build", "sid": "s1", "by": "b1"}),
    ];
    let mut other = row("PostToolUse", "Edit", "o", "");
    (other["sid"], other["by"]) = (json!("s2"), json!("b2"));
    lines.push(other);
    for caller in [
        json!({"session_id": "s1"}),
        json!({"session_id": "s9", "agent_id": "b1"}),
    ] {
        let kept = held("held-decide", &lines, &|log| order::rows(&caller, log));
        assert_eq!(kept, [0, 1, 2, 6], "{caller}");
    }
}

// Catches a `make decide` that reads a feature's whole log, 181 MB of it (S3051), where its caller began near the end; and one that reads
// too little: the caller's own lines lost, or the log not read whole where the transcript tells no start.
// Asserts STATIC_RUNS_PER_TASK.closing_order_told, STOP_HOOKS_TIME_BUDGET.other_hook_asked_why.
#[test]
fn a_decide_reads_the_log_back_to_its_callers_start_alone() {
    // each line as long as a step of the reading, which is 1 MB where a hook asks
    const STEP: usize = 1 << 10;
    let edit = |t: &str| json!({"t": t, "ev": "PostToolUse", "tool": "Edit", "id": "e", "sid": "s1", "pad": "x".repeat(STEP)});
    let lines = [
        edit("2026-11-20T10:00:00.000Z"),
        edit("2026-11-20T10:01:00.000Z"),
        edit("2026-11-20T12:00:00.000Z"),
        edit("2026-11-20T12:30:00.000Z"),
    ];
    let d = clone("decide-from", &[], &[]);
    let log = d.join("log.jsonl");
    // a hook's line opens with its time, as the event log writes it
    let text: String = lines
        .iter()
        .map(|l| {
            let t = l["t"].as_str().unwrap();
            let mut rest = l.clone();
            rest.as_object_mut().unwrap().remove("t");
            format!("{{\"t\":\"{t}\",{}\n", &rest.to_string()[1..])
        })
        .collect();
    std::fs::write(&log, text).unwrap();
    let transcript = d.join("t.jsonl");
    let caller = json!({"session_id": "s1", "transcript_path": transcript});
    let read = |first: &str| {
        std::fs::write(&transcript, format!("{{\"type\":\"mode\"}}\n{first}\n")).unwrap();
        let rows = order::rows_by(&caller, &log, STEP as u64);
        rows.iter()
            .map(|r| r["t"].as_str().unwrap()[11..16].to_owned())
            .collect::<Vec<_>>()
    };
    let got = read("{\"timestamp\":\"2026-11-20T12:00:30.000Z\"}");
    // the reading goes back by whole steps, so it holds the line that told it to stop, and none before that
    assert_eq!(got, ["10:01", "12:00", "12:30"]);
    let whole = ["10:00", "10:01", "12:00", "12:30"];
    assert_eq!(read("{\"timestamp\":\"2026-11-20T09:00:00.000Z\"}"), whole);
    assert_eq!(read("no record"), whole);
    std::fs::remove_file(&transcript).unwrap();
    assert_eq!(order::rows_by(&caller, &log, STEP as u64).len(), 4);
}

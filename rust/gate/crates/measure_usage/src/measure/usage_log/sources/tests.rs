// An hour's tokens by source, on fixture transcripts.

use std::path::Path;

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::tests::{brief_at, every, put, row, said, NOW};
use super::super::{after, Homes};
use super::*;

// A model's message `id` at `t`, its output `out`, in a session `entrypoint` started.
fn message(t: u64, id: &str, out: u64, entrypoint: &str) -> String {
    let usage = json!({"input_tokens": 1, "cache_creation_input_tokens": 30, "cache_read_input_tokens": 100, "output_tokens": out,
        "cache_creation": {"ephemeral_1h_input_tokens": 20, "ephemeral_5m_input_tokens": 10}});
    let message = json!({"id": id, "model": "claude-opus-5-5", "usage": usage});
    row(
        t,
        json!({"type": "assistant", "entrypoint": entrypoint, "message": message}),
    )
}

fn homes(dir: &Path) -> Homes {
    Homes {
        projects: Some(dir.join("projects")),
        ..Homes::default()
    }
}

// NOW is 14:00:00Z on the hour.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn each_finished_hour_has_one_line_of_its_tokens_by_source_and_model() {
    let dir = TempDir::new("usage-sources");
    let common = dir.join("git");
    let at = |p: &str| dir.join("projects").join(p);
    let t = NOW + 60;
    let co = [
        // streamed as two rows, the second past the hour: the first row's hour, the larger figure
        message(NOW + 3599, "c1", 2, "cli"),
        message(NOW + 3601, "c1", 7, "cli"),
        message(NOW + 3602, "c2", 5, "cli"),
        row(
            t,
            json!({"type": "assistant", "message": {"id": "s", "model": "<synthetic>", "usage": {}}}),
        ),
        row(
            t,
            json!({"type": "user", "usage": "named", "message": {"id": "u"}}),
        ),
        json!({"type": "assistant", "message": {"id": "no time", "usage": {}}}).to_string(),
        "{\"usage\"".to_owned(),
    ];
    put(&at("-karo/co.jsonl"), &co.join("\n"));
    // the session resumed into a new transcript, which opens with the rows of the one before
    put(&at("-karo/co2.jsonl"), &co[..2].join("\n"));
    let one = |path: &str, head: Option<String>, id: &str, entry: &str| {
        let rows: Vec<String> = head.into_iter().chain([message(t, id, 1, entry)]).collect();
        put(&at(path), &rows.join("\n"));
    };
    let close = || Some(said(t, "CLOSE-OUT 494 T86 IDENT checks"));
    one(
        "-karo--worktrees-b2/b.jsonl",
        Some(brief_at(t, "494", "T1")),
        "b",
        "sdk-cli",
    );
    one(
        "-karo--worktrees-b2/b/subagents/agent-r.jsonl",
        None,
        "r",
        "sdk-cli",
    );
    one("-karo--worktrees-coordinator/w.jsonl", None, "w", "sdk-cli");
    one("-karo--worktrees-b2-x/t.jsonl", None, "t", "cli");
    one("-karo/co/subagents/agent-k.jsonl", close(), "k", "cli");
    one("-karo/co/subagents/agent-k2.jsonl", None, "k2", "cli");
    let parent = |p: &str, of: &str| put(&at(p), &json!({"parentAgentId": of}).to_string());
    parent("-karo/co/subagents/agent-k2.meta.json", "k");
    one(
        "-karo/co/subagents/agent-d.jsonl",
        Some(brief_at(t, "494", "T2")),
        "d",
        "cli",
    );
    one("-karo/co/subagents/agent-d2.jsonl", None, "d2", "cli");
    parent("-karo/co/subagents/agent-d2.meta.json", "d");
    one(
        "-karo/co/subagents/workflows/w1/agent-k3.jsonl",
        close(),
        "k3",
        "cli",
    );
    one(
        "-karo/co/subagents/workflows/w1/agent-k4.jsonl",
        None,
        "k4",
        "cli",
    );

    // unfinished: ten minutes past its end it is whole
    after::sweep(&common, &homes(&dir), NOW + 3600);
    let hours = |rows: &[Value]| -> Vec<Value> { rows.iter().map(|r| r["hour"].clone()).collect() };
    assert!(!hours(&every(&common)).contains(&json!(utc(NOW))));
    after::sweep(&common, &homes(&dir), NOW + 4200);
    let rows = every(&common);
    let last = rows.last().unwrap();
    assert_eq!(
        (&last["hour"], &last["utc"]),
        (&json!(utc(NOW)), &json!(utc(NOW + 3600)))
    );
    assert!(last.get("filled").is_none() && last.get("account").is_none());
    let turns = |r: &Value, s: &str| r["sources"][s]["claude-opus-5-5"]["turns"].clone();
    let by = [COORDINATOR, BUILDERS, SUBAGENTS, CLOSE_OUTS, OTHER].map(|s| turns(last, s));
    assert_eq!(by, [1, 2, 3, 4, 1].map(|n| json!(n)));
    assert_eq!(
        last["sources"][COORDINATOR]["claude-opus-5-5"],
        json!({"turns": 1, "fresh": 1, "write_5m": 10, "write_1h": 20, "cache_read": 100, "output": 7})
    );
    // an hour nobody worked has its line, and no hour has two
    assert_eq!(rows[0]["sources"], json!({}));
    let n = rows.len();
    after::sweep(&common, &homes(&dir), NOW + 4500);
    assert_eq!(every(&common).len(), n);
    after::sweep(&common, &homes(&dir), NOW + 7800);
    let rows = every(&common);
    assert_eq!(
        (rows.len(), turns(&rows[n], COORDINATOR)),
        (n + 1, json!(1))
    );
}

// Asserts TASK_USAGE_LOGGED.filled_and_marked.
#[test]
fn the_hours_before_the_first_sweep_are_filled_in_from_the_oldest_transcript_on() {
    let dir = TempDir::new("usage-sources-fill");
    let common = dir.join("git");
    // `text` as the transcript `name`, last written `at`
    let wrote = |name: &str, text: &str, at: u64| {
        let path = dir.join("projects/-karo").join(name);
        put(&path, text);
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(at);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(at).unwrap();
    };
    let fill = || after::fill(&common, &homes(&dir), NOW + 4200).unwrap().0;
    let afresh = || {
        put(&common.join(FILE), "");
        fill()
    };
    // a message at 13:10 and one at 14:01; 13:00, in which the oldest was last written, may lack one since deleted
    let live = [
        message(NOW - 3000, "c0", 2, "cli"),
        message(NOW + 60, "c1", 2, "cli"),
    ];
    wrote("co.jsonl", &live.join("\n"), NOW + 60);
    wrote("old.jsonl", "", NOW - 1800);
    assert_eq!(afresh(), 1);
    let rows = every(&common);
    assert_eq!(
        (&rows[0]["hour"], &rows[0]["filled"]),
        (&json!(utc(NOW)), &json!(true))
    );
    assert_eq!(
        rows[0]["sources"][COORDINATOR]["claude-opus-5-5"]["turns"],
        1
    );
    assert_eq!(fill(), 0);
    // a file far older opens no hour before the first message
    wrote("old.jsonl", "", NOW - 100 * 86_400);
    assert_eq!(afresh(), 2);
    // one whose time cannot be read (deleted as it was listed) is not the oldest: the other is, last written in the last hour
    wrote("old.jsonl", "", 0);
    assert_eq!(afresh(), 0);
    // no message at all: no hour is known
    wrote("co.jsonl", "", NOW - 9000);
    assert_eq!(afresh(), 0);
}

// Catches an advisor's call, whose tokens a message's own figures leave out, and a trial's session run in a scratch directory, either of
// which would take work out of the hour's tokens.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn an_advisors_call_and_a_scratch_directorys_session_are_in_the_hour() {
    let dir = TempDir::new("usage-advisor");
    let common = dir.join("git");
    let usage = json!({"input_tokens": 4, "output_tokens": 6, "iterations": [
        {"type": "message", "input_tokens": 4, "output_tokens": 6},
        {"type": "advisor_message", "model": "claude-fable-5-2", "input_tokens": 100, "output_tokens": 70},
        {"type": "advisor_message", "input_tokens": 9}]});
    let said = |id: &str| {
        let message = json!({"id": id, "model": "claude-opus-5-5", "usage": usage});
        row(
            NOW + 60,
            json!({"type": "assistant", "entrypoint": "cli", "message": message}),
        )
    };
    let at = |p: &str| dir.join("projects").join(p);
    // streamed as two rows
    put(&at("-karo/co.jsonl"), &[said("a"), said("a")].join("\n"));
    put(
        &at("-tmp-standalone-trial/t.jsonl"),
        &message(NOW + 60, "t", 5, "cli"),
    );
    put(
        &at("-julie-medical/m.jsonl"),
        &message(NOW + 60, "m", 5, "cli"),
    );
    after::sweep(&common, &homes(&dir), NOW + 4200);
    let rows = every(&common);
    let sources = &rows.last().unwrap()["sources"];
    let of = |model: &str, key: &str| sources[COORDINATOR][model][key].clone();
    assert_eq!(of("claude-opus-5-5", "output"), json!(6));
    assert_eq!(of("claude-fable-5-2", "fresh"), json!(100));
    assert_eq!(of("claude-fable-5-2", "turns"), json!(1));
    assert_eq!(of("unknown", "fresh"), json!(9));
    assert_eq!(sources[OTHER]["claude-opus-5-5"]["turns"], json!(1));
    // the medical notes' session is another project's, apart and not dropped
    assert_eq!(
        sources[OTHER_PROJECTS]["claude-opus-5-5"]["turns"],
        json!(1)
    );
}

// Catches a folder that no rule names left out of the hour, as sessions under `/ext/builds/scratch` were, and one of ours by its old name.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn every_folders_session_is_in_the_hour_and_another_projects_is_told_apart() {
    let dir = TempDir::new("usage-folders");
    let common = dir.join("git");
    let put_in = |folder: &str, id: &str, head: Option<String>| {
        let rows = head
            .into_iter()
            .chain([message(NOW + 60, id, 5, "cli")])
            .collect::<Vec<_>>();
        let path = dir
            .join("projects")
            .join(folder)
            .join(format!("{id}.jsonl"));
        put(&path, &rows.join("\n"));
    };
    let brief = || Some(brief_at(NOW + 30, "494", "T1"));
    put_in("-ext-builds-scratch-x", "a", None);
    put_in("-ext-builds-scratch-y", "b", brief());
    put_in("-a-folder-never-seen", "c", None);
    put_in("-diagram", "d", None);
    put_in("-diagram--worktrees-coordinator", "e", None);
    // the transcript copied to the new name, counted once
    put_in("-karo", "d", None);
    put_in("-home-eli-whoadude", "f", brief());
    put_in("-gm-assistant", "g", None);
    after::sweep(&common, &homes(&dir), NOW + 4200);
    let rows = every(&common);
    let sources = &rows.last().unwrap()["sources"];
    let turns = |s: &str| sources[s]["claude-opus-5-5"]["turns"].clone();
    let by = [COORDINATOR, BUILDERS, OTHER, OTHER_PROJECTS].map(turns);
    assert_eq!(by, [2, 1, 2, 2].map(|n| json!(n)));
    assert!(rows.last().unwrap().get(HOUR_UNKNOWN).is_none());
}

// Catches an hour of work whose transcripts were not where they were looked for, logged as one that spent nothing, as 18:00Z of
// 2026-12-29 was, and one written so that is never mended.
// Asserts TASK_USAGE_LOGGED.unread_is_unknown.
#[test]
fn an_hour_with_a_task_and_no_sessions_answers_is_unknown_until_they_are_found() {
    let dir = TempDir::new("usage-unknown-hour");
    let common = dir.join("git");
    let task =
        json!({"utc": utc(NOW + 1800), "feature": "standalone", "tasks": ["S1"], "parts": []});
    put(&common.join(FILE), &format!("{task}\n"));
    let at = |p: &str| dir.join("projects/-karo").join(p);
    // an agent's answers alone, the session's not found
    put(
        &at("co/subagents/agent-r.jsonl"),
        &message(NOW + 60, "r", 5, "cli"),
    );
    let sweep = |t: u64| {
        after::sweep(&common, &homes(&dir), t);
        let rows = every(&common);
        let of = |r: &&Value| r["hour"] == json!(utc(NOW));
        let mine: Vec<Value> = rows.iter().filter(of).cloned().collect();
        mine
    };
    let first = sweep(NOW + 4200);
    assert_eq!((first.len(), &first[0][HOUR_UNKNOWN]), (1, &json!(true)));
    assert_eq!(
        first[0]["sources"][SUBAGENTS]["claude-opus-5-5"]["turns"],
        1
    );
    // still not found, with the next hour's line written: no second line
    assert_eq!(sweep(NOW + 7800).len(), 1);
    put(&at("co.jsonl"), &message(NOW + 90, "c", 5, "cli"));
    // found, and no other hour owed: left to the next
    assert_eq!(sweep(NOW + 8000).len(), 1);
    let mended = sweep(NOW + 11_400);
    assert_eq!(mended.len(), 2);
    assert!(mended[1].get(HOUR_UNKNOWN).is_none());
    assert_eq!(
        mended[1]["sources"][COORDINATOR]["claude-opus-5-5"]["turns"],
        1
    );
    assert_eq!(sweep(NOW + 15_000).len(), 2);
    // `make usage-fill` reads an unknown hour again with none lacking
    let all: Vec<Value> = every(&common);
    let kept = all.iter().filter(|r| **r != mended[1]);
    let kept: Vec<String> = kept.map(Value::to_string).collect();
    put(&common.join(FILE), &format!("{}\n", kept.join("\n")));
    // last written as the hour began, so that it is one the transcripts tell of
    let began = std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOW);
    let file = std::fs::File::options().write(true).open(at("co.jsonl"));
    file.unwrap().set_modified(began).unwrap();
    assert!(after::fill(&common, &homes(&dir), NOW + 15_000).unwrap().0 >= 1);
    let last = every(&common);
    let last = last.iter().rfind(|r| r["hour"] == json!(utc(NOW))).unwrap();
    assert!(last.get(HOUR_UNKNOWN).is_none() && last["filled"] == json!(true));
}

// Catches an hour's line written again with less than it held, and one written for an hour not over.
// Asserts TASK_USAGE_LOGGED.filled_and_marked.
#[test]
fn given_hours_are_written_again_unless_transcripts_of_them_are_gone() {
    let dir = TempDir::new("usage-again");
    let common = dir.join("git");
    let one = |p: &str, id: &str| {
        let path = dir.join("projects").join(p);
        put(&path, &message(NOW + 60, id, 5, "cli"));
        path
    };
    one("-karo/co.jsonl", "a");
    after::sweep(&common, &homes(&dir), NOW + 4200);
    let again = |hours: &[f64]| {
        let rows = super::super::log(&common);
        let projects = dir.join("projects");
        super::again(
            (&common, std::slice::from_ref(&projects)),
            &rows,
            hours,
            NOW + 4200,
        )
    };
    let hour = secs(NOW);
    let at = utc(NOW);
    let second = one("-ext-builds-scratch-x/s.jsonl", "b");
    assert_eq!(
        again(&[hour]).unwrap(),
        [format!("{at}: 1 turns before, 2 now")]
    );
    let last = |rows: Vec<Value>| rows.last().unwrap().clone();
    let written = last(every(&common));
    assert_eq!(
        (&written["hour"], &written["filled"]),
        (&json!(at), &json!(true))
    );
    std::fs::remove_file(second).unwrap();
    let kept = [format!("{at}: 2 turns kept, since 1 are found now")];
    assert_eq!(again(&[hour]).unwrap(), kept);
    assert_eq!(last(every(&common)), written);
    for bad in [hour + 60.0, hour + HOUR] {
        assert!(again(&[bad]).unwrap_err().contains("is not the start of"));
    }
}

// Catches a hook's short read, which leaves no transcript, left out of its hour, put in another, or opening an hour of a filled log.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn a_short_read_with_no_transcript_is_in_its_hour() {
    let dir = TempDir::new("usage-short-reads");
    let common = dir.join("git");
    let read = |at: u64, model: &str| {
        let counts = json!({"turns": 1, "fresh": 2, "write_5m": 600, "write_1h": 12, "cache_read": 7, "output": 4});
        json!({"utc": utc(at), "reader": "r", "models": {model: counts}}).to_string()
    };
    let reads = [
        read(NOW - 60, "claude-haiku-5-5"),
        read(NOW + 60, "claude-haiku-5-5"),
        read(NOW + 90, "claude-haiku-5-5"),
        read(NOW + 90, "claude-opus-5-5"),
    ];
    put(&common.join(short_reads::FILE), &reads.join("\n"));
    after::sweep(&common, &homes(&dir), NOW + 4200);
    let rows = every(&common);
    let sources = &rows.last().unwrap()["sources"];
    assert_eq!(
        sources[SHORT_READS]["claude-haiku-5-5"],
        json!({"turns": 2, "fresh": 4, "write_5m": 1200, "write_1h": 24, "cache_read": 14, "output": 8})
    );
    assert_eq!(sources[SHORT_READS]["claude-opus-5-5"]["turns"], json!(1));
    // the log filled in again: the transcripts alone say from when an hour is whole
    put(&common.join(FILE), "");
    let last_written = |name: &str, text: &str, at: u64| {
        let path = dir.join("projects/-karo").join(name);
        put(&path, text);
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(at);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(at).unwrap();
    };
    last_written("co.jsonl", &message(NOW + 60, "c", 2, "cli"), NOW + 60);
    last_written("old.jsonl", "", NOW - 9000);
    after::fill(&common, &homes(&dir), NOW + 4200).unwrap();
    let hours: Vec<Value> = every(&common).iter().map(|r| r["hour"].clone()).collect();
    assert_eq!(hours, [json!(utc(NOW))]);
}

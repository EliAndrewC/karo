use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{cli, cut, Reply};

// 2026-12-28T12:00:00Z
const NOW: f64 = 1_798_459_200.0;

fn call(id: &str, t: &str, cmd: &str) -> String {
    let block = json!({"type": "tool_use", "id": id, "name": "Bash", "input": {"command": cmd}});
    json!({"timestamp": t, "message": {"content": [block]}}).to_string() + "\n"
}

fn result(id: &str, t: &str, said: &Value, failed: bool) -> String {
    let block =
        json!({"type": "tool_result", "tool_use_id": id, "content": said, "is_error": failed});
    json!({"timestamp": t, "message": {"content": [block]}}).to_string() + "\n"
}

fn put(d: &Path, name: &str, said: &str) {
    let at = d.join("projects/-karo-b1").join(name);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, said).unwrap();
}

fn ask(d: &Path, more: &[&str]) -> Reply {
    let index = d.join("index").to_string_lossy().into_owned();
    let mut args = vec!["--index", &index];
    args.extend(more);
    let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
    cli(&args, &d.join("projects"), NOW)
}

const DAY: [&str; 4] = ["--pattern", "cargo", "--since", "2026-12-27T12:00:00Z"];

// Catches a command listed once a call, another tool's or an unmatched command listed, a call outside the span counted, and the result
// of a call that ended on the next day lost.
#[test]
fn the_distinct_commands_of_the_span_come_newest_first_with_their_results() {
    let d = TempDir::new("bash-calls");
    let read = json!({"timestamp": "2026-12-27T13:00:00Z", "message": {"content":
        [{"type": "tool_use", "id": "r", "name": "Read", "input": {"command": "cargo read"}}]}});
    let said = [
        call("a", "2026-12-27T11:00:00Z", "cargo early"),
        call("b", "2026-12-27T13:00:00Z", "cargo test"),
        result("b", "2026-12-27T13:00:02Z", &json!("ok"), false),
        format!("{read}\n"),
        call("c", "2026-12-27T14:00:00Z", "ls"),
        call("d", "2026-12-27T23:59:59Z", "cargo test"),
        result(
            "d",
            "2026-12-28T00:00:01.500Z",
            &json!([{"type": "text", "text": "x\nred\n"}]),
            true,
        ),
    ];
    put(&d, "s.jsonl", &said.concat());
    put(
        &d,
        "s/subagents/agent-1.jsonl",
        &call("e", "2026-12-28T01:00:00Z", "cargo fmt"),
    );
    let got = ask(&d, &DAY);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert_eq!(
        got.stdout,
        "2 distinct commands in 3 calls, the newest first\n\
         \n2026-12-28T01:00:00Z x1 no result -karo-b1/s/subagents/agent-1.jsonl\n  $ cargo fmt\n  > \n\
         \n2026-12-27T23:59:59Z x2 2.5 s, failed -karo-b1/s.jsonl\n  $ cargo test\n  > red\n"
    );
    let until = ask(
        &d,
        &[&DAY[..], &["--until", "2026-12-27T23:00:00Z"]].concat(),
    );
    assert!(
        until.stdout.contains("x1 2.0 s -karo-b1/s.jsonl"),
        "{}",
        until.stdout
    );
    let out = d.join("out").to_string_lossy().into_owned();
    let one = ask(&d, &[&DAY[..], &["--top", "1", "--out", &out]].concat());
    assert!(one
        .stdout
        .ends_with("\n1 more: TOP=<n>, or OUT=<file> for every one whole\n"));
    let rows = std::fs::read_to_string(out).unwrap();
    assert_eq!(rows.lines().count(), 2);
    assert!(rows.contains(r#""result":"x\nred\n""#), "{rows}");
}

// Catches a transcript read anew at each run, a line still being written lost or read by halves, the result of a call read by an earlier
// run lost or used up by an undated copy of it, and a call that stands in two transcripts counted twice.
#[test]
fn a_second_run_reads_only_what_was_added() {
    let d = TempDir::new("bash-calls-grown");
    let undated = |said: &str| {
        let mut record: Value = serde_json::from_str(said).unwrap();
        record.as_object_mut().unwrap().remove("timestamp");
        format!("{record}\n")
    };
    let first = call("a", "2026-12-28T01:00:00Z", "cargo a");
    let end = result("a", "2026-12-28T01:00:01Z", &json!("done"), false);
    put(&d, "s.jsonl", &format!("{first}{}", &undated(&first)[..20]));
    let got = ask(&d, &DAY);
    assert_eq!(got.stderr, "1 transcripts read on\n");
    assert!(got.stdout.contains("no result"), "{}", got.stdout);
    let day = d.join("index/2026-12-28.jsonl");
    assert_eq!(std::fs::read_to_string(&day).unwrap().lines().count(), 1);
    let copies = undated(&first) + &undated(&end);
    put(&d, "s.jsonl", &format!("{first}{copies}{end}"));
    let got = ask(&d, &DAY);
    assert!(got.stdout.contains("1.0 s"), "{}", got.stdout);
    assert_eq!(std::fs::read_to_string(&day).unwrap().lines().count(), 2);
    // the copy that the project's old folder name keeps is not read in its place
    std::fs::create_dir_all(d.join("projects/-diagram-b1")).unwrap();
    std::fs::write(d.join("projects/-diagram-b1/s.jsonl"), &first).unwrap();
    assert_eq!(ask(&d, &DAY).stderr, "0 transcripts read on\n");
    put(&d, "resumed.jsonl", &first);
    let got = ask(&d, &DAY);
    assert_eq!(got.stderr, "1 transcripts read on\n");
    assert!(
        got.stdout.starts_with("1 distinct commands in 1 calls"),
        "{}",
        got.stdout
    );
}

// Catches a day past the 14 kept for good.
#[test]
fn a_day_past_the_kept_ones_is_removed() {
    let d = TempDir::new("bash-calls-old");
    std::fs::create_dir_all(d.join("index")).unwrap();
    for day in ["2026-12-13", "2026-12-15"] {
        std::fs::write(d.join(format!("index/{day}.jsonl")), "{}\n").unwrap();
    }
    assert_eq!(ask(&d, &DAY).code, 0);
    assert!(!d.join("index/2026-12-13.jsonl").exists());
    assert!(d.join("index/2026-12-15.jsonl").exists());
}

// Catches a long result kept whole, or without its last words.
#[test]
fn a_long_result_keeps_its_two_ends() {
    let said = format!("first{}last", "\u{e9}".repeat(3000));
    let got = cut(&said);
    assert!(got.starts_with("first") && got.ends_with("last"));
    assert!(got.contains("[... 1009 characters ...]"), "{got}");
}

// Catches a command longer than its line printed whole.
#[test]
fn a_long_command_is_cut_on_the_screen() {
    assert_eq!(super::short("a  b\nc", 3), "a b...");
}

// Catches a span read as empty, or an index that cannot be written, told as no command found.
#[test]
fn a_question_that_cannot_be_answered_is_refused() {
    let d = TempDir::new("bash-calls-refused");
    let since = "2026-12-27T12:00:00Z";
    for (args, why) in [
        (vec!["--since", since], "are needed"),
        (vec!["--pattern", "x", "--since", "yesterday"], "are needed"),
        (
            vec!["--pattern", "x", "--since", since, "--until", since],
            "are needed",
        ),
        (vec!["--pattern", "(", "--since", since], "not a pattern"),
        (
            vec!["--pattern", "x", "--since", since, "--top", "x"],
            "TOP takes a number",
        ),
        (
            vec!["--pattern", "x", "--since", since, "--out", "/"],
            "OUT: ",
        ),
        (vec!["--nope"], "--nope"),
    ] {
        let got = ask(&d, &args);
        assert_eq!(got.code, 2, "{args:?}");
        assert!(got.stderr.contains(why), "{args:?}: {}", got.stderr);
    }
    std::fs::remove_dir_all(d.join("index")).unwrap();
    std::fs::write(d.join("index"), "").unwrap();
    assert!(ask(&d, &DAY).stderr.contains("the index at "));
}

// Catches a second run that writes the index while the first still holds it.
#[test]
fn an_index_another_run_holds_is_not_written() {
    let d = TempDir::new("bash-calls-held");
    let _held = karo_os::tool::flock_within(&d.join("lock"), 0.0).unwrap();
    let said = super::refresh(&d.join("projects"), &d, 0.0, NOW, 0.0).unwrap_err();
    assert_eq!(said.to_string(), "another run holds it");
}

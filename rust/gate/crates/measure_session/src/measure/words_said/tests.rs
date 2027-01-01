use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{cli, Reply, AROUND};

// 2026-12-28T12:00:00Z
const NOW: f64 = 1_798_459_200.0;

fn ask(d: &Path, more: &[&str]) -> Reply {
    let args: Vec<String> = more.iter().map(|&a| a.to_owned()).collect();
    cli(&args, d, NOW)
}

fn put(d: &Path, records: &[Value]) {
    let at = d.join("-karo-b1/s.jsonl");
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    let lines: Vec<String> = records.iter().map(Value::to_string).collect();
    std::fs::write(at, format!("{}\nno json\n", lines.join("\n"))).unwrap();
}

const DAY: [&str; 4] = ["--pattern", "(?i)report", "--since", "2026-12-27T12:00:00Z"];

// Catches the GM's words missed or told as another's, a tool's result or a text outside the span listed, and a message told twice.
// Asserts MEMORY_BOUGHT_WITH_TIME.own_script_bounded.
#[test]
fn what_was_said_of_a_pattern_is_found_with_who_said_it_and_where() {
    let d = TempDir::new("words-said");
    let gm = json!({"kind": "human"});
    let text = |said: &str| json!([{"type": "text", "text": said}]);
    put(
        &d,
        &[
            json!({"type": "user", "timestamp": "2026-12-27T11:00:00Z", "message": {"content": "early report"}}),
            json!({"type": "user", "timestamp": "2026-12-27T13:00:00Z", "message": {"content": "write a report"}}),
            json!({"type": "user", "timestamp": "2026-12-27T13:01:00Z", "message": {"content":
                [{"type": "tool_result", "content": "report in a result"}]}}),
            json!({"type": "assistant", "timestamp": "2026-12-27T13:02:00Z", "message": {"content": text("The Report\nis done")}}),
            json!({"type": "assistant", "timestamp": "2026-12-27T13:02:30Z", "message": {"content": text("nothing of it")}}),
            json!({"type": "attachment", "timestamp": "2026-12-27T13:03:00Z",
                "attachment": {"origin": gm, "prompt": "that report is long"}}),
            json!({"type": "user", "timestamp": "2026-12-27T13:03:05Z", "origin": gm, "message": {"content": "that report is long"}}),
            json!({"type": "system", "timestamp": "2026-12-27T13:04:00Z", "content": "report"}),
            json!({"timestamp": "2026-12-27T13:04:00Z"}),
        ],
    );
    let got = ask(&d, &DAY);
    assert_eq!(
        got.stdout,
        "3 texts hold it, the newest first\n\
         \n2026-12-27T13:03:00Z the GM -karo-b1/s.jsonl:6\n  that report is long\n\
         \n2026-12-27T13:02:00Z the session -karo-b1/s.jsonl:4\n  The Report is done\n\
         \n2026-12-27T13:00:00Z given to it -karo-b1/s.jsonl:2\n  write a report\n"
    );
    let gm = ask(&d, &[&DAY[..], &["--gm"]].concat()).stdout;
    assert!(gm.starts_with("1 texts") && gm.contains("the GM"), "{gm}");
    let one = ask(&d, &[&DAY[..], &["--top", "1"]].concat()).stdout;
    assert!(one.ends_with("\n2 more: TOP=<n>\n"), "{one}");
    let until = ["--until", "2026-12-27T13:01:00Z"];
    let first = ask(&d, &[&DAY[..], &until].concat()).stdout;
    assert!(first.starts_with("1 texts"), "{first}");
}

// Catches a long text printed whole, and one cut inside a letter of more than a byte.
#[test]
fn a_long_text_is_cut_to_the_words_about_the_match() {
    let d = TempDir::new("words-said-long");
    let side = "\u{fc}".repeat(AROUND * 2);
    let said = format!("{side}report{side}");
    put(
        &d,
        &[
            json!({"type": "assistant", "timestamp": "2026-12-27T13:00:00Z", "message": {"content": said}}),
        ],
    );
    let side = "\u{fc}".repeat(AROUND);
    let got = ask(&d, &DAY).stdout;
    assert!(got.ends_with(&format!("\n  {side}report{side}\n")), "{got}");
}

// Catches a span read as empty told as nothing said, and a transcript that cannot be read ending the search.
#[test]
fn a_question_that_cannot_be_answered_is_refused_and_an_unreadable_transcript_passed_over() {
    let d = TempDir::new("words-said-refused");
    let since = DAY[3];
    for (args, why) in [
        (vec!["--since", since], "are needed"),
        (vec!["--pattern", "x", "--since", "yesterday"], "are needed"),
        (vec!["--pattern", "(", "--since", since], "not a pattern"),
        (
            vec!["--pattern", "x", "--since", since, "--top", "x"],
            "TOP takes a number",
        ),
        (vec!["--nope"], "--nope"),
    ] {
        let got = ask(&d, &args);
        assert_eq!(got.code, 2, "{args:?}");
        assert!(got.stderr.contains(why), "{args:?}: {}", got.stderr);
    }
    put(&d, &[]);
    let at = d.join("-karo-b1/s.jsonl");
    std::fs::set_permissions(&at, std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    assert!(ask(&d, &DAY).stdout.starts_with("0 texts"));
}

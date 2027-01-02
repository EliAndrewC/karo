// The rows each thing takes: a text wrapped, a run of calls, a call's own block, a hook's words, a turn's close.

use serde_json::{json, Value};

use super::cli;
use crate::turns::screen::tests::{at, from, quiet, sent, world, wrote, NOON};

const ENDED: &str =
    "<task-notification>\n<task-id>bab12</task-id>\n<summary>Background command \"Build it\" completed (exit code 0)</summary>\n</task-notification>";

const COMMAND: &str = "notices of a command's end";

// The kinds that `records` drew rows of, as `<all> <within the GM's turns> <name>`, and the last line.
fn drew(tag: &str, records: &[Value]) -> (Vec<String>, String) {
    let said = cli(&world(tag, records), (NOON, "2026-12-25T13:00:00Z"), "");
    let last = said.stdout.lines().last().unwrap().to_owned();
    let kinds = said.stdout.lines().filter_map(|l| {
        let (name, n) = l.strip_suffix(" in the GM's own turns")?.split_once(": ")?;
        let (all, within) = n.split_once(", ")?;
        (all != "0").then(|| format!("{all} {within} {name}"))
    });
    (kinds.collect(), last)
}

// The records of a call of `tool` and of its result, a minute after noon.
fn done(id: &str, tool: &str, input: &Value, result: &Value) -> [Value; 2] {
    let used = json!([{"type": "tool_use", "id": id, "name": tool, "input": input}]);
    let refused = result["refused"].as_str();
    let came = json!([{"type": "tool_result", "tool_use_id": id, "is_error": refused.is_some(), "content": refused.unwrap_or("done")}]);
    [
        at(
            1,
            json!({"type": "assistant", "message": {"content": used}}),
        ),
        at(
            1,
            json!({"type": "user", "message": {"content": came}, "toolUseResult": result}),
        ),
    ]
}

fn ran(id: &str, tool: &str) -> [Value; 2] {
    done(id, tool, &json!({"command": "ls"}), &Value::Null)
}

fn system(subtype: &str, more: Value) -> Value {
    let mut r = more;
    (r["type"], r["subtype"]) = (json!("system"), json!(subtype));
    r
}

// What a turn that a job's end opened drew, beside that notice's one row.
fn after_notice(tag: &str, records: &[Value]) -> Vec<String> {
    let mut all = vec![at(1, sent(ENDED))];
    all.extend_from_slice(records);
    let (mut kinds, _) = drew(tag, &all);
    assert_eq!(kinds.remove(0), format!("1 0 {COMMAND}"));
    kinds
}

// Would catch the figure brought down by one long paragraph a message in place of short lines, which took the sixth of its rows from
// `make screen-drawn`; and a row counted for a blank line, a table's rule or a fence.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_text_counts_the_rows_its_words_need() {
    let sentence = "The batch has passed and the next of them is now being tested.";
    let joined = [sentence; 8].join(" ");
    // 503 letters, 98 to a row
    assert_eq!(
        after_notice("rows-joined", &[at(1, wrote(&joined))]),
        ["6 0 lines of text"]
    );
    let apart = [sentence; 8].join("\n\n");
    assert_eq!(
        after_notice("rows-apart", &[at(1, wrote(&apart))]),
        ["8 0 lines of text"]
    );
    let table = "| a | b |\n|---|---|\n| 1 | 2 |\n```sh\nls\n```";
    assert_eq!(
        after_notice("rows-table", &[at(1, wrote(table))]),
        ["3 0 lines of text"]
    );
    // one word, longer than a row
    let long = "x".repeat(200);
    assert_eq!(
        after_notice("rows-long", &[at(1, wrote(&format!("**see** {long}")))]),
        ["4 0 lines of text"]
    );
    assert_eq!(super::wrapped(&"x".repeat(98), 98), 1);
}

// Would catch a held text counted, and the verdict that is shown of one missed.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_held_text_takes_no_row() {
    let held = [at(1, quiet()), at(1, wrote("Nothing to do."))];
    assert!(after_notice("rows-held", &held).is_empty());
}

// Would catch a figure brought down by chaining calls into one, or counting each call of a run that the screen draws as one row.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_run_of_calls_is_a_row_however_many() {
    let run = [
        ran("a", "Bash"),
        ran("b", "Read"),
        ran("c", "ToolSearch"),
        ran("d", "Bash"),
    ];
    let one = ["1 0 tool calls"];
    assert_eq!(after_notice("rows-run", &run.concat()), one);
    assert_eq!(after_notice("rows-chained", &ran("a", "Bash")), one);
    // a text, a notice and another tool's block each end a run
    let mut parted = ran("a", "Bash").to_vec();
    parted.push(at(1, wrote("Yes.")));
    parted.extend(ran("b", "Bash"));
    parted.push(at(1, sent(ENDED)));
    parted.extend(ran("c", "Bash"));
    parted.extend(ran("d", "Agent"));
    parted.extend(ran("e", "Bash"));
    let (kinds, _) = drew("rows-parted", &parted);
    assert_eq!(
        kinds,
        [format!("1 0 {COMMAND}"), "4 0 tool calls".to_owned()]
    );
    let opened = [vec![at(1, sent(ENDED))], parted].concat();
    let (kinds, _) = drew("rows-parted-opened", &opened);
    assert_eq!(
        kinds,
        [
            format!("2 0 {COMMAND}"),
            "1 0 lines of text".to_owned(),
            "6 0 tool calls".to_owned()
        ]
    );
}

// Would catch a tool's own block counted as a row of a run: words moved into a file or a message would be drawn and not counted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_tool_s_own_block_counts_its_rows() {
    let lines = |n: usize| vec!["+a word"; n];
    let call = |tag: &str, tool: &str, input: &Value, result: &Value| {
        after_notice(tag, &done("a", tool, input, result))
    };
    let none = Value::Null;
    let written = json!({"content": "a\nb\n\nc"});
    assert_eq!(
        call("rows-write", "Write", &written, &none),
        ["5 0 tool calls"]
    );
    let words = ["a"; 30].join("\n");
    let long = json!({"content": words});
    assert_eq!(
        call("rows-write-long", "Write", &long, &none),
        ["13 0 tool calls"]
    );
    let patch = json!({"structuredPatch": [{"lines": ["+a", "+", "-b"]}]});
    assert_eq!(call("rows-edit", "Edit", &none, &patch), ["4 0 tool calls"]);
    assert_eq!(
        call("rows-send", "SendMessage", &none, &none),
        ["1 0 tool calls"]
    );
    assert!(call("rows-list", "ListAgents", &none, &none).is_empty());
    // a command's row, its output cut at three, the file's and its lines cut at forty
    let changed = json!({"stdout": "1\n2\n3\n4\n5", "bashEditDiff": {"files": [{"hunks": [{"lines": lines(50)}]}]}});
    let asked = json!({"command": "make it"});
    assert_eq!(
        call("rows-changed", "Bash", &asked, &changed),
        ["47 0 calls that show the files they changed"]
    );
    let refused = json!({"refused": "PreToolUse:Bash hook error: BLOCKED: no"});
    assert_eq!(
        call("rows-refused", "Bash", &asked, &refused),
        ["1 0 tool calls", "3 0 calls that a hook refused"]
    );
}

// Would catch a turn's closing line missed, or the GM's own turn counted before anything they did not ask for came into it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_turn_s_close_counts_and_the_gm_s_own_turn_does_not() {
    let close = at(1, system("turn_duration", json!({"durationMs": 9000})));
    let (kinds, last) = drew("rows-close", &[at(1, sent(ENDED)), close.clone()]);
    assert_eq!(
        kinds,
        [
            format!("1 0 {COMMAND}"),
            "1 0 closing lines of turns".to_owned()
        ]
    );
    assert_eq!(last, "NUMBER 2.0 WORK 1");
    let mut own = vec![at(1, from("human"))];
    own.extend(ran("a", "Bash"));
    own.extend([at(1, wrote("Yes.")), close]);
    let (kinds, last) = drew("rows-own", &own);
    assert!(kinds.is_empty(), "{kinds:?}");
    assert_eq!(last, "NUMBER 0.0 WORK 0");
}

// Would catch a hook's words counted as the one label over them, another session's message counted past where the screen cuts it, a summary
// of the thinking missed, and Claude Code's own recap in the number.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_a_hook_says_counts_and_a_recap_stands_apart() {
    let held = json!({"type": "user", "isMeta": true, "message": {"content": "Stop hook feedback:\n[karo-hook Stop]: a task is named\n  make it so"}});
    let woken = json!({"type": "attachment", "attachment": {"type": "hook_system_message", "hookEvent": "UserPromptSubmit", "content": "Woken: a red"}});
    let said = system(
        "stop_hook_summary",
        json!({"hookAdditionalContext": ["it ended"]}),
    );
    let silent = system("stop_hook_summary", json!({"hookAdditionalContext": []}));
    let peer =
        json!({"type": "user", "origin": {"kind": "peer"}, "message": {"content": "a\nb\nc\nd"}});
    let queued = json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "peer"}, "prompt": "a word"}});
    let thought = json!({"type": "assistant", "message": {"content": [{"type": "thinking", "thinking": "It is done.\n"}, {"type": "thinking", "thinking": ""}]}});
    let recap = system("away_summary", json!({"content": "We make it faster."}));
    let records = [peer, queued, thought, held, woken, said, silent, recap].map(|r| at(1, r));
    let (kinds, last) = drew("rows-hooks", &records);
    assert_eq!(
        kinds,
        [
            "3 0 messages of other sessions and agents",
            "4 0 Stop hook labels, a Stop held",
            "3 0 lines of a hook's own",
            "1 0 summaries of its thinking"
        ]
    );
    assert_eq!(last, "NUMBER 11.0 WORK 0");
    let whole = cli(
        &world("rows-recap", &records),
        (NOON, "2026-12-25T13:00:00Z"),
        "",
    );
    assert!(whole.stdout.contains("recaps: 1\n"), "{}", whole.stdout);
}

// Would catch a figure given for no stretch of time, or a refusal under the other target's name.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn no_stretch_of_time_is_refused() {
    let said = cli(&world("rows-refused-time", &[]), ("", ""), NOON);
    assert_eq!(said.code, 2);
    assert!(said.stderr.starts_with("screen-rows: SINCE="));
}

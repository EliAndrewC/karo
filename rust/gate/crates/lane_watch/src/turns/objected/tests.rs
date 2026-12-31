// The hooks that fired at a message: what counts, what is told apart, and what tells a silent check from a mended habit.

use serde_json::{json, Value};

use super::{check, cli, hook};
use crate::turns::screen::tests::{at, copied, from, sent, world, wrote, JOB, NOON};

const ONE: &str = "2026-12-25T13:00:00Z";

fn held(said: &str) -> Value {
    let said = format!("Stop hook feedback:\n[\"$DIR\"/scripts/hooks/karo-hook Stop]: {said}");
    json!({"type": "user", "isMeta": true, "message": {"content": said}})
}

fn wake(said: &str) -> String {
    format!("<task-notification>\n<summary>Stop hook feedback</summary>\n</task-notification>\n<system-reminder>\nStop hook blocking error from command \"Stop\": {said}")
}

fn woke(said: &str) -> Value {
    json!({"type": "user", "origin": {"kind": "task-notification"}, "message": {"content": wake(said)}})
}

fn quiet(said: &str) -> Value {
    json!({"type": "attachment", "attachment": {"type": "hook_additional_context", "hookEvent": "Stop", "content": [said]}})
}

// A message that ends its turn.
fn ended(said: &str) -> Value {
    let mut r = wrote(said);
    r["message"]["stop_reason"] = json!("end_turn");
    r
}

fn said(tag: &str, records: &[Value]) -> String {
    cli(&world(tag, records), (NOON, ONE), "").stdout
}

fn last(said: &str) -> &str {
    said.lines().last().unwrap()
}

const NO_FIX: &str =
    "NO FIX NAMED: your last message to the GM states this:\n  It is slow.\nTell him now";

// Would catch a hold or a late wake left out, two hooks at one message counted as one, one in the GM's own turn left out, the watchdog's wake
// counted, or a wake laid to the last message where it quotes an earlier one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_hook_that_fires_at_a_message_counts() {
    let queued = json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "task-notification"}, "prompt": wake(NO_FIX)}});
    let told = said(
        "objected-kinds",
        &[
            at(1, from("human")),
            at(1, ended("Sorry.\nIt is slow.")),
            at(2, held("QUESTION UNFILTERED: no check has read it")),
            at(2, wrote("No answer is owed.")),
            at(3, woke(NO_FIX)),
            at(3, wrote("S1 mends it.")),
            at(4, queued),
            at(5, from("human")),
            at(6, wrote("Yes.")),
            at(7, woke("watchdog: a tree is free, says your last message")),
            at(8, woke("Memory watch (automatic): all is well")),
            at(9, sent(JOB)),
        ],
    );
    let lines: Vec<&str> = told.lines().collect();
    assert_eq!(
        lines,
        [
            "2026-12-25T12:02:00 held QUESTION UNFILTERED: at \"Sorry. It is slow.\"; then \"No answer is owed.\"",
            "2026-12-25T12:03:00 woken NO FIX NAMED: at \"Sorry. It is slow.\"; then \"S1 mends it.\"",
            "2026-12-25T12:04:00 woken NO FIX NAMED: at \"Sorry. It is slow.\"; then nothing before the GM's next word",
            "HELD 1 OF_GM 2",
            "RULE 2 DID 0: NO FIX NAMED",
            "RULE 1 DID 0: QUESTION UNFILTERED",
            "BY CHECK: NO FIX NAMED 2; QUESTION UNFILTERED 1",
            "SILENT, fired in the 7 days before and not in these hours: none",
            "READ, of 0 turns' ends: none; by the model that reads messages, 0 reads",
            "OTHER WAKES, about no message by their words, not counted: Memory watch 1; watchdog 1",
            "WRITTEN AGAIN with nothing come between, not counted: 0",
            "3 firings at 1 of 4 messages, 25.0% of them, in 1.0 hours",
            "NUMBER 3.00 WORK 4",
        ]
    );
}

// Would catch a check that hides its label making the figure good: its words to the session alone count once it writes again, and a message
// written again for no cause on record is printed whole; one that a notice brought is not.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_message_written_again_is_seen_with_no_label() {
    let told = said(
        "objected-quiet",
        &[
            at(1, ended("One.")),
            at(1, quiet(&format!("finished-run: it ended\n{NO_FIX}"))),
            at(1, ended("Two.")),
            at(2, quiet("finished-run: it ended")),
            at(2, ended("Three,\nin full.")),
            at(3, sent(JOB)),
            at(3, ended("Four.")),
            // answered by nothing, so nobody saw it
            at(4, quiet(NO_FIX)),
        ],
    );
    let fired = "2026-12-25T12:01:00 quiet NO FIX NAMED: at \"One.\"; then \"Two.\"\n";
    let again = "AGAIN 2026-12-25T12:02:00: Two.\n  then: Three, / in full.\n";
    let held = told.starts_with(&format!("{fired}{again}HELD 0 OF_GM 0\nBY CHECK: "));
    assert!(held, "{told}");
    let held_2 = told.contains("not counted: 1\n1 firings at 1 of 4");
    assert!(held_2, "{told}");
    assert_eq!(last(&told), "NUMBER 1.00 WORK 4");
}

// Would catch a check taken out or loosened that lowers the figure with nothing said of it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_check_that_fell_silent_and_what_each_read_are_named() {
    let day_before = |mut r: Value| {
        r["timestamp"] = json!("2026-12-24T12:00:00.000Z");
        r
    };
    let ends = json!({"type": "system", "subtype": "stop_hook_summary", "hookInfos": [
        {"command": "probe x; python3 \"$HOME/.claude/hooks/issue_watch.py\" hook stop  # why"},
        {"command": "\"$DIR\"/scripts/hooks/karo-hook Stop"}]});
    let d = world(
        "objected-silent",
        &[
            day_before(held("OFFER UNFILTERED: it offers")),
            day_before(held("A KNOWN DEFECT, DEFERRED: it is put off")),
            day_before(woke(NO_FIX)),
            day_before(woke("watchdog: a tree is free")),
            day_before(json!({"type": "assistant", "said": "Stop hook feedback"})),
            at(1, held("A KNOWN DEFECT, DEFERRED: it is put off")),
            at(1, ends.clone()),
            at(2, ends),
        ],
    );
    let reads = d.join(karo_lane_facts::short_reads::FILE);
    std::fs::create_dir_all(reads.parent().unwrap()).unwrap();
    let read = |utc: &str| format!("{{\"utc\": \"{utc}\", \"reader\": \"message-read\"}}\n");
    std::fs::write(reads, read("2026-12-25T12:30:00Z") + &read(ONE)).unwrap();
    let told = cli(&d, (NOON, ""), ONE).stdout;
    for line in [
        "\nSILENT, fired in the 7 days before and not in these hours: NO FIX NAMED; OFFER UNFILTERED\n",
        "\nREAD, of 2 turns' ends: issue_watch.py hook stop 2; karo-hook Stop 2; by the model that reads messages, 1 reads\n",
        "held A KNOWN DEFECT, DEFERRED: at a message before these hours; then nothing before",
    ] {
        assert!(told.contains(line), "{line}: {told}");
    }
}

// Would catch a firing counted twice where the session's transcript has a copy, a silent session read as good, and a stretch of no time answered.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_copy_counts_once_and_no_message_is_no_work() {
    let id = |n: u32, mut r: Value| {
        r["uuid"] = json!(format!("u{n}"));
        at(n, r)
    };
    let old = [id(1, wrote("One.")), id(2, held("QUESTION UNFILTERED: x"))];
    let d = copied("objected-copied", &old, &old);
    assert_eq!(last(&cli(&d, (NOON, ONE), "").stdout), "NUMBER 1.00 WORK 1");
    assert_eq!(last(&said("objected-none", &[])), "NUMBER 0.00 WORK 0");
    let torn = world("objected-torn", &[json!("\"timestamp\":\"")]);
    let path = torn.join("s.jsonl");
    std::fs::write(path, "{\"timestamp\":\"2026-12-25T12:01:00\" torn\n").unwrap();
    assert_eq!(
        last(&cli(&torn, (NOON, ONE), "").stdout),
        "NUMBER 0.00 WORK 0"
    );
    assert_eq!(cli(&torn, (ONE, NOON), "").code, 2);
}

// Would catch one check's firings told under several names, or a hook's by the whole of its command.
#[test]
fn a_check_and_a_hook_have_short_names() {
    for (said, name) in [
        (
            "QUESTIONS WAIT ON THE GM and your final message",
            "QUESTIONS WAIT ON THE GM",
        ),
        (
            "A MAKE RUN IS STILL RUNNING; nothing",
            "A MAKE RUN IS STILL RUNNING",
        ),
        ("pool-idle: hand-in S1 (04)", "pool-idle"),
        ("Issue watch - new activity: x", "Issue watch"),
        ("A tree is free", "A tree is free"),
    ] {
        assert_eq!(check(said), name);
    }
    assert_eq!(hook("true"), "true");
}

// Would catch a refusal answered by a few words, or by words on why it was not needed, taken for one that changed something, the work done after a later refusal laid to an earlier one, and a
// wake of another matter or another turn's work counted, and a rule lost in a text that holds two.
// Asserts TARGET_TIME_RATCHETED.past_figure_worked.
#[test]
fn a_rule_s_refusals_are_told_with_those_that_changed_something() {
    let two = || held("FILINGS NOT FILED: x");
    let calls = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Bash"}]}});
    let told = said(
        "objected-rules",
        &[
            at(1, from("human")),
            at(1, two()),
            at(2, wrote("Waiting on the cap.")),
            at(3, two()),
            at(4, calls),
            at(5, held("OWED, DUE: y")),
            at(
                5,
                wrote("NOT NEEDED: that line only says when I will be in touch, and asks nothing."),
            ),
            at(5, held("NO FIX NAMED: z")),
            at(
                5,
                wrote("One correction: of our 50 checking agents, 17 are on Sonnet already."),
            ),
            at(6, from("human")),
            at(6, held("OFFER UNFILTERED: w\n\nOWED, DUE: v\n\nOWED_OK: how it is passed\n\nA model read it")),
            at(6, from("human")),
            at(
                7,
                wrote("Of something else, and in quite as many words as it takes to say so."),
            ),
            at(8, woke("watchdog: a tree is free")),
        ],
    );
    let rules = "\nHELD 5 OF_GM 3\nRULE 2 DID 1: FILINGS NOT FILED\nRULE 1 DID 1: NO FIX NAMED\nRULE 1 DID 0: OFFER UNFILTERED\nRULE 2 DID 0: OWED, DUE\nBY CHECK: ";
    assert!(told.contains(rules), "{told}");
}

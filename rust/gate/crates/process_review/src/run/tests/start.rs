// What loads into a main session, on a made-up project and transcript; when a reading of it is due; and what becomes of its findings.

use serde_json::{json, Value};

use super::{World, NOW};
use crate::run::{cli, start};

const AT: &str = "2026-12-31T10:00:0";

fn attached(second: u32, a: &Value) -> String {
    format!(
        "{}\n",
        json!({"type": "attachment", "timestamp": format!("{AT}{second}Z"), "attachment": a})
    )
}

fn turn(id: &str) -> String {
    format!(
        "{}\n",
        json!({"type": "assistant", "timestamp": "2026-12-31T11:00:00Z", "message": {"id": id}})
    )
}

fn world(tag: &str) -> World {
    let w = World::new(tag);
    let theirs = w.dir.path().join("own.md").display().to_string();
    w.set(&json!({
        "reports": [{"name": "start-load", "holds": "start-load:", "lines": true, "checklist": "lists/start.md", "commands": ["start-load DUE=1"], "nothing": "not due"}],
        "start-load": {"days": 30, "grown": 10, "tail-mb": 1, "files": [["ROOT.md", "ours"], [theirs, "theirs"], ["~/no-such-file-s3442.md", "theirs"]]}}));
    w.write("lists/start.md", "- **N1. What can go?** Ask.\n");
    w.write(
        "ROOT.md",
        "# The root\n@pages/any.md\n<!-- PROCESS: A.b -->\n## Words\nten\n",
    );
    w.write("pages/any.md", "## Git\nnever\n");
    w.write("own.md", "be short\n");
    transcript(&w, "- one: does one\n- two: does two");
    w
}

// The session's transcript: an older start, then the last with `skills`, a list that came long after it, and two requests, one of them in two lines.
fn transcript(w: &World, skills: &str) {
    let old = json!({"type": "attachment", "timestamp": "2026-12-31T01:00:00Z", "attachment": {"type": "skill_listing", "isInitial": true, "content": "- gone: an old one"}});
    let late = json!({"type": "attachment", "timestamp": "2026-12-31T12:00:00Z", "attachment": {"type": "agent_listing_delta", "addedLines": ["- late: came later"]}});
    let hook = |kind: &str, event: &str, said: Value| {
        attached(
            4,
            &json!({"type": kind, "hookEvent": event, "content": said}),
        )
    };
    let text = [
        format!("{old}\n"),
        "{\"attachment\" cut\n{\"attachment\": 1}\n{\"type\": \"user\"}\n".to_owned(),
        attached(
            1,
            &json!({"type": "deferred_tools_delta", "addedLines": ["Cron", "Push"]}),
        ),
        attached(
            2,
            &json!({"type": "agent_listing_delta", "addedLines": ["- reader: reads"]}),
        ),
        attached(
            3,
            &json!({"type": "skill_listing", "isInitial": true, "content": skills}),
        ),
        attached(
            3,
            &json!({"type": "mcp_instructions_delta", "addedBlocks": ["## mail\nsends"]}),
        ),
        hook(
            "hook_success",
            "SessionStart",
            json!("How to write:\nplainly"),
        ),
        hook("hook_additional_context", "SessionStart", json!(["a note"])),
        hook("hook_success", "SessionStart", json!("")),
        hook("hook_success", "PreToolUse", json!("not the start's")),
        turn("m1"),
        turn("m1"),
        turn("m2"),
        format!("{late}\n"),
    ];
    w.write("main.jsonl", &text.concat());
    let at = w.dir.path().join("main.jsonl").display().to_string();
    w.write(
        "git/karo-lane/turns.json",
        &json!({"files": {at: 1, "/gone.jsonl": 1}}).to_string(),
    );
}

fn asked(w: &World, now: &str, due: bool) -> Result<String, String> {
    let now = karo_os::iso::parse(now).unwrap();
    w.with(|p| start::report(p, now, due))
}

// Catches a part that loads and is not listed (an imported page, a section, a list's entry, a hook's text), one of an older start or of a later
// moment counted, a comment counted, and a wrong share.
// Asserts PROCESS_REVIEWED_DAILY.start_load_read_monthly.
#[test]
fn every_part_of_the_last_start_is_listed_with_its_bytes_and_whose_it_is() {
    let w = world("start-parts");
    let usage = json!({"utc": "2026-12-31T11:00:00Z", "feature": "standalone", "tasks": ["S1"], "tokens": {"total": 1000}});
    w.write("git/karo-events/usage/usage.jsonl", &format!("{usage}\n"));
    let text = asked(&w, NOW, true).unwrap();
    let parts: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("- **"))
        .filter_map(|l| l.split(';').next())
        .collect();
    let own = w.dir.path().join("own.md").display().to_string();
    assert_eq!(
        parts,
        [
            "M1. ROOT.md, its opening** 25 bytes, ours",
            "M2. ROOT.md, \"Words\"** 13 bytes, ours",
            "M3. pages/any.md, \"Git\"** 13 bytes, ours",
            &format!("M4. {own}, its opening** 9 bytes, the GM's own file"),
            "M5. the tools named alone, from `Cron`** 9 bytes, of a list",
            "M6. the agent `reader`** 15 bytes, of a list",
            "M7. the skill `one`** 13 bytes, of a list",
            "M8. the skill `two`** 13 bytes, of a list",
            "M9. the connector `mail`** 13 bytes, of a list",
            "M10. a hook's text at the start, `How to write`** 21 bytes, of a list",
            "M11. a hook's text at the start, `a note`** 6 bytes, of a list",
        ]
    );
    assert!(text.ends_with("\nNUMBER 150\n"));
    // 25 bytes at 0.3 tokens, read by two requests: 15 of 1000
    assert!(text.contains(
        "ours; its turns read it 2 times, 1.500 in 100 of these days' tokens\n> # The root\n"
    ));
}

// Catches a reading that failed taken for one made, one that comes each day, one that never comes again, one that waits out the month though the whole grew, and a start that cannot be
// seen taken for a small one.
// Asserts PROCESS_REVIEWED_DAILY.start_load_read_monthly.
#[test]
fn it_is_due_once_a_month_or_when_it_has_grown_by_a_tenth() {
    let w = world("start-due");
    let read = |answers: Value, causes: Value| {
        w.write("git/karo-lane/process-review.jsonl", &format!(
            "{}\n{}\n{}\n",
            json!({"run": NOW, "n": 0, "items": [{"id": "M1"}], "reports": [{"name": "tasks", "ids": ["T1"]}, {"name": "start-load", "ids": ["M1", "N1"], "number": 150.0}]}),
            json!({"run": NOW, "n": 1, "took": "process-review", "of": ["M1", "N1"], "answers": answers}),
            json!({"run": NOW, "n": 2, "closed": true, "causes": causes})
        ));
    };
    let day = "2027-01-01T12:00:00Z";
    let due = || asked(&w, day, true).unwrap().starts_with("# What loads");
    // the reader died, with its row written all the same; then the one that looks for the causes did
    read(json!({}), json!([]));
    assert!(due());
    read(json!({"N1": "WRONG M1 can go"}), json!([]));
    assert!(due());
    // the reader of causes took others, so nobody looked into it
    read(json!({"N1": "WRONG M1 can go"}), json!([]));
    let rows = w.read("git/karo-lane/process-review.jsonl");
    let others = r#""n":2,"of":["1"],"took":"process-review-cause""#;
    w.write(
        "git/karo-lane/process-review.jsonl",
        &rows.replace(r#""n":2"#, others),
    );
    assert!(w
        .read("git/karo-lane/process-review.jsonl")
        .contains(others));
    assert!(due());
    // its run is still open
    read(json!({"N1": "WRONG M1 can go"}), json!([]));
    let rows = w.read("git/karo-lane/process-review.jsonl");
    w.write(
        "git/karo-lane/process-review.jsonl",
        &rows.replace("\"closed\":true", "\"closed\":false"),
    );
    assert!(due());
    // a line alone left out is no reason to read it all again
    read(json!({"N1": "WRONG M1 can go"}), json!([{"of": ["N1"]}]));
    assert_eq!(
        asked(&w, day, true).unwrap(),
        "not due: read 2026-12-31T12:00:00Z at 150 bytes\nNUMBER 150\n"
    );
    assert!(asked(&w, day, false).unwrap().starts_with("# What loads"));
    let month = asked(&w, "2027-01-30T12:00:00Z", true).unwrap();
    assert!(month.starts_with("# What loads"));
    transcript(&w, "- one: does one\n- two: does two, and it has more");
    assert!(asked(&w, day, true)
        .unwrap()
        .contains(" 167 bytes in 11 parts"));
    w.write("git/karo-lane/turns.json", "{}");
    let none = "no start of the main session stands in the end of its transcript";
    assert_eq!(asked(&w, day, true).unwrap_err(), none);
    let said = w.with(|p| cli(&["start-load".to_owned(), String::new()], p));
    assert_eq!(
        (said.code, said.stderr),
        (1, format!("process-review: {none}\n"))
    );
}

// Catches a cause that names a line its finding is about and is not read, a task filed to change the GM's own file, a proposal for it that they never hear of, and a run that does not keep what it read.
// Asserts PROCESS_REVIEWED_DAILY.start_load_read_monthly.
#[test]
fn a_cut_of_our_files_is_filed_and_one_of_the_gms_own_is_told_to_them() {
    let w = world("start-findings");
    w.prints("steps", "TOTAL 1000\n");
    w.prints("start-load DUE=1", "# What loads\n- **M1. ROOT.md** 9 bytes, ours; 2.00 in 100 of these days' tokens\n- **M2. own.md** 9 bytes, the GM's own file; 1.00 in 100 of these days' tokens\n\nNUMBER 18\n");
    w.begin(NOW);
    assert_eq!(w.last()["reports"][0]["number"], 18.0);
    w.answer(
        "M1, M2: FINE CUT said elsewhere\nN1: WRONG M1 and M2 can go",
        1,
        false,
    );
    // past the week's cap nothing is filed, and the GM is told all the same
    w.answer("M1: TASK ours is cut | NOW 9 | SHOULD 0 | BY make start-load | WHY a guard says it\nM2: TASK yours could be cut | NOW 9 bytes | SHOULD 0 | BY make start-load | WHY the skill says it\nN1: TASK the two disagree | NOW 18 | SHOULD 9 | BY make start-load | WHY one forbids it", 1, true);
    assert!(w.filed().is_empty());
    // the one on both is ours to mend in our page, and theirs to hear of
    let left = w.last()["left"].clone();
    assert_eq!(
        (&left[0]["title"], &left[1]["title"], &left[2]),
        (
            &json!("the two disagree"),
            &json!("ours is cut"),
            &Value::Null
        )
    );
    assert!(left[0]["why"].as_str().unwrap().ends_with(
        "Only our pages are to change: the GM's own file is theirs, and they have been told"
    ));
    assert!(w.read("git/karo-lane/gm-next.txt").contains("- a proposal for your own file, which nobody else changes: yours could be cut. Now 9 bytes, it could be 0. the skill says it ("));
    assert!(w
        .read("git/karo-lane/gm-next.txt")
        .contains("the two disagree. Now 18, it could be 9. one forbids it ("));
    assert_eq!(w.read("git/karo-lane/gm-next.txt").lines().count(), 2);
    assert!(w.page().contains(
        "## Told to the GM, whose file it is\n\n- the two disagree: now 18, should be 9"
    ));
    // the next run files what was left, and tells nothing twice
    w.prints("start-load DUE=1", "not due: read");
    w.begin("2027-01-01T12:00:00Z");
    assert_eq!(w.filed().len(), 2);
    assert_eq!(w.read("git/karo-lane/gm-next.txt").lines().count(), 2);
}

// Catches a finding of the monthly reading that the day's costlier ones push past the number a run looks into or files, so that it is read again
// each day, or is let go while the week's cap holds.
// Asserts PROCESS_REVIEWED_DAILY.start_load_read_monthly.
#[test]
fn what_the_monthly_reading_finds_goes_before_costlier_findings_and_is_kept_till_it_is_filed() {
    let w = world("start-first");
    let own = json!({"name": "start-load", "holds": "start-load:", "lines": true, "first": true, "checklist": "lists/start.md", "commands": ["start-load DUE=1"], "nothing": "not due"});
    let tasks = json!({"name": "tasks", "holds": "", "checklist": "lists/tasks.md", "commands": ["tasks"], "nothing": ""});
    w.set(&json!({"reports": [tasks, own], "findings": 2, "tasks": 1, "start-load": {}}));
    let flags: String = ["a", "b", "c"]
        .iter()
        .map(|s| super::flag(s, "above", 100))
        .collect();
    w.prints("steps", &(flags + "TOTAL 1000\n"));
    w.prints("tasks", "the report");
    w.prints("start-load DUE=1", "# What loads\n- **M1. ROOT.md** 9 bytes, ours; 0.01 in 100 of these days' tokens\n\nNUMBER 9\n");
    w.begin(NOW);
    w.answer("1, 2, 3: WRONG slow\nT1, T2: FINE no", 1, false);
    w.answer("M1: FINE CUT said elsewhere\nN1: WRONG M1 can go", 1, false);
    assert_eq!(w.last()["ask"]["of"], json!(["N1", "1"]));
    let causes = "1: TASK A | NOW 5 s | SHOULD 1 s | BY make a | WHY a.rs\nN1, M1: TASK ours is cut | NOW 9 | SHOULD 0 | BY make start-load | WHY a guard says it";
    w.answer(causes, 1, true);
    assert_eq!(w.last()["left"][0]["title"], "ours is cut");
    // two days more at the cap, then one under it
    w.prints("steps", "TOTAL 1000\n");
    w.prints("start-load DUE=1", "not due: read");
    for (day, capped) in [(1, true), (2, true), (3, false)] {
        w.begin(&format!("2027-01-0{day}T12:00:00Z"));
        w.answer("T1: WRONG slow\nT2: FINE no", 1, false);
        w.answer("T1: NOTHING it waits", 1, capped);
    }
    assert_eq!(w.filed(), ["ours is cut"]);
}

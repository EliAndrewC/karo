// The fourth report on a made-up project whose changes, and what became of each, are known.

use serde_json::{json, Value};

use super::{World, NOW};
use crate::run::{begin, changes, cli};

const LOOKS: &str = "grep -F \"look\" staging -- looks/*";
const HEADS: &str = "grep -E ^(title|watch|withdrawn):  staging -- specs";
const LANDED: &str = "grep -E ^(watch|title):  develop -- specs";
const CARDS: &str = "grep -E ^- `[a-z0-9_]+` develop -- cards/*";
const TRIALS: &str = "show staging:trials.jsonl";

fn figure(stands: &str) -> Value {
    json!({"target": "count", "above": 5, "value": 9, "stands": stands, "how": "read twice"})
}

// A look at `task`'s change to `rule` of the decision A, read on `day` of December.
fn look(task: &str, day: u32, figures: &Value) -> String {
    let row = json!({"utc": format!("2026-12-{day}T00:00:00Z"), "task": task, "rule": "r", "look": 1, "start": "2026-12-20T00:00:00Z", "figures": figures});
    format!("staging:d/A/measurements/looks.jsonl:{row}\n")
}

fn trial(setting: &str, (from, to): (&str, &str), day: u32, word: &str) -> String {
    let at = |h: u32| format!("2026-12-{day}T0{h}:00:00Z");
    format!(
        "{}\n",
        json!({"trial": format!("{setting}@{day}"), "setting": setting, "from": from, "to": to, "set": at(1), "looked": at(5), "word": word})
    )
}

fn world(tag: &str) -> World {
    let w = World::new(tag);
    w.set(&json!({"changes": {"looks": "looks/*", "trials": "trials.jsonl", "cards": "cards/*", "specs": "specs", "ends": [["joined to {task}", "its own"], ["{task} holds", "its own"], ["rule is gone", "taken out"], ["mended", "mended"]], "days": 3, "days-before": 7}}));
    w
}

fn report(w: &World, since: &str) -> Result<String, String> {
    let now = karo_os::iso::parse(NOW).unwrap();
    w.with(|p| changes::report(p, now, since))
}

// The line on the change `task`.
fn line<'a>(text: &'a str, task: &str) -> &'a str {
    let named = format!(". {task}** ");
    text.lines()
        .find(|l| l.contains(&named))
        .unwrap_or_else(|| panic!("{task} in {text}"))
}

// Ten changes judged in the last three days: eight short, three of them let go or left alone, two good; and four of the days before, one short.
fn known(w: &World) {
    let miss = || json!({"works": figure("missed")});
    let mut mended = figure("good");
    mended["mended"] = json!({"by": "S50", "value": 12});
    let mut unchecked = figure("missed");
    unchecked["checked"] = json!(false);
    let mut by_hand = figure("damage");
    (by_hand["above"], by_hand["target"]) = (Value::Null, Value::Null);
    by_hand["by_hand"] = json!("x".repeat(300));
    let read = json!({"value": 1, "stands": "missed", "below": 3, "target": "count", "read": "2026-12-31T01:00:00Z"});
    let looks = [
        look("S1", 31, &miss()),
        look(
            "503 T2",
            30,
            &json!({"works": figure("small"), "used": figure("good")}),
        ),
        look("S3", 30, &miss()),
        look("S4", 30, &miss()),
        look("S5", 30, &json!({"works": mended})),
        look("S6", 30, &json!({"works": by_hand, "used": read})),
        look(
            "S7",
            30,
            &json!({"works": figure("good"), "used": figure("chance"), "unbroken": unchecked}),
        ),
        look("S8", 30, &miss()),
        look("S11", 30, &miss()),
        // only apart: judged in no share
        look(
            "S9",
            30,
            &json!({"works": figure("other"), "used": figure("cannottell"), "unbroken": figure("early")}),
        ),
        look("S20", 25, &miss()),
        look("S21", 25, &json!({"works": figure("good")})),
        look("S22", 25, &json!({"works": figure("good")})),
        look("S23", 25, &json!({"works": figure("good")})),
        "staging:d/A/measurements/looks.jsonl:no json \"look\"\n".to_owned(),
    ];
    w.prints(LOOKS, &looks.concat());
    let heads = [
        ("closed/S1.md", "title: the first"),
        ("closed/S31.md", "watch: look S1 A.r works"),
        ("open/S33.md", "watch: look S3 A.r works"),
        ("closed/S34.md", "watch: look S4 A.r works"),
        ("closed/S34.md", "withdrawn: the count is wrong"),
        ("closed/S38.md", "watch: the daily review, S8 taken out"),
        ("closed/S41.md", "watch: look S11 A.r works"),
        ("closed/S7.md", "watch: 'the daily review, a step'"),
    ];
    let heads: String = heads
        .iter()
        .map(|(f, l)| format!("staging:specs/{f}:{l}\n"))
        .collect();
    w.prints(HEADS, &heads);
    w.prints(LANDED, "develop:specs/closed/S31.md:watch: look S1 A.r works\ndevelop:specs/closed/S38.md:watch: x\ndevelop:specs/open/S33.md:watch: x\n");
    w.prints(CARDS, "develop:d/A/CLAUDE.md:- `r`: a rule\n");
    w.prints(
        TRIALS,
        &(trial("places", ("7", "9"), 30, "WORSE")
            + &trial("places", ("9", "7"), 31, "CANNOT TELL, a squeeze")
            + &trial("effort", ("low", "high"), 30, "BETTER")
            + &trial("other", ("a", "b"), 30, "NOT JUDGED")),
    );
    w.write("git/karo-events/usage/usage.jsonl", "no json\n{\"utc\":\"2026-12-31T00:00:00Z\",\"tasks\":[\"S1\"]}\n{\"utc\":\"2026-12-31T00:00:00Z\",\"feature\":\"standalone\",\"tasks\":[\"S1\"],\"tokens\":{\"total\":3000000},\"minutes\":{\"wall\":10}}\n{\"utc\":\"2026-12-20T00:00:00Z\",\"feature\":\"standalone\",\"tasks\":[\"S31\"],\"tokens\":{\"total\":1000000},\"minutes\":{\"wall\":5}}\n{\"utc\":\"2026-12-31T00:00:00Z\",\"feature\":\"503\",\"tasks\":[\"T2\"],\"tokens\":{\"total\":1000000}}\n");
}

// Catches a change counted twice or in the wrong span, a small miss called good, one told apart put in the share, and a wrong word on what became of it.
// Asserts PROCESS_REVIEWED_DAILY.short_changes_asked.
#[test]
fn each_change_is_counted_once_and_what_became_of_it_is_said() {
    let w = world("changes-known");
    known(&w);
    let text = report(&w, "").unwrap();
    assert!(text.starts_with("# The changes to our process that fell short: 9 of 11 judged, 81.8 in 100, the last 3 days\n"), "{text}");
    // S1 on the 31st, S6 by when its figure was read
    assert!(
        text.contains("the last day | 2 | 2 | 100.0 | 0 | 0 | 0 | 0.0\n"),
        "{text}"
    );
    assert!(
        text.contains("the last 3 days | 11 | 9 | 81.8 | 1 | 1 | 0 | 0.0\n"),
        "{text}"
    );
    assert!(
        text.contains(
            "the 7 days before, 3.5 of them on record | 4 | 1 | 25.0 | 0 | 0 | 0 | 0.0\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("moved by +56.8 in 100; twice the standard error of that is 55.0: HIGHER"),
        "{text}"
    );
    assert!(
        text.contains("Fell short at: 8 look 1, 1 a setting's trial"),
        "{text}"
    );
    assert!(
        text.contains(
            "What became of them: 2 let go, 2 mended, 2 open, 2 taken out, 1 open with no task.\n"
        ),
        "{text}"
    );
    assert!(text.contains("2 nobody could tell, 1 a miss no agent has checked yet, 1 past its line by chance, 1 past its line, not by the change's doing"), "{text}");
    let ends = [
        ("S1", "; MENDED (S31); it and its mends took 4.0 million tokens and 15 min, 100.00 in 100 of these days' tokens"),
        ("F503.T2", "; LET GO (too small for a task); it and its mends took 1.0 million tokens and 0 min, 25.00 in 100 of these days' tokens"),
        ("S3", "; OPEN (S33);"),
        ("S4", "; LET GO (S34: the count is wrong);"),
        ("S5", "; MENDED (S50);"),
        ("S6", "; OPEN WITH NO TASK;"),
        ("S8", "; TAKEN OUT (S38);"),
        ("S11", "; OPEN (S41, handed in);"),
        ("places@30", "; TAKEN OUT (it is 7 again);"),
    ];
    for (task, end) in ends {
        assert!(
            line(&text, task).contains(end),
            "{task}: {}",
            line(&text, task)
        );
    }
    assert!(line(&text, "S1").contains("S1** the first; A.r; look 1, missed: figure `works` was 9 (`make count`, above 5 is a miss) - its reader: read twice;"));
    assert!(line(&text, "S5").contains("figure `works` was 12 "));
    let long = line(&text, "S6");
    assert!(long.contains("`make count`, below 3 is a miss"));
    assert!(long.contains(&format!("({}...)", "x".repeat(120))));
    assert!(text.ends_with("\nNUMBER 81.8\n"));
}

// Catches a task that removed a rule told as one that mended it, a miss on its way to a task told as open with none, and a setting set on that reads as standing.
// Asserts PROCESS_REVIEWED_DAILY.short_changes_asked.
#[test]
fn a_rule_that_is_gone_was_taken_out_and_a_filing_on_its_way_is_a_task() {
    let w = world("changes-gone");
    known(&w);
    w.prints(CARDS, "");
    w.prints(
        TRIALS,
        &(trial("places", ("7", "9"), 30, "THE SAME")
            + &trial("places", ("9", "12"), 31, "BETTER")),
    );
    let filing = karo_lane_facts::watch_filing::Filing {
        key: "k".to_owned(),
        mark: "look S6 A.r works".to_owned(),
        ..Default::default()
    };
    filing.keep(&w.dir.path().join("git")).unwrap();
    let text = report(&w, "").unwrap();
    assert!(line(&text, "S1").contains("; TAKEN OUT (S31);"));
    assert!(line(&text, "places@30").contains("; MENDED (it was set to 12);"));
    // its other figure has none yet, and is the one told
    assert!(line(&text, "S6").contains("; OPEN WITH NO TASK;"));
    let looks = look("S6", 30, &json!({"works": figure("missed")}));
    w.prints(LOOKS, &looks);
    assert!(line(&report(&w, "").unwrap(), "S6").contains("; OPEN (its task is being filed);"));
}

// Catches a change that landed earlier in the share of those landed since, a time that is none taken for the beginning, and a span of nothing divided by.
// Asserts PROCESS_REVIEWED_DAILY.short_changes_asked.
#[test]
fn since_counts_the_changes_landed_after_it_alone() {
    let w = world("changes-since");
    known(&w);
    let text = report(&w, "2026-12-25T00:00:00Z").unwrap();
    assert!(
        text.contains("2 judged, 50.0 in 100, landed since 2026-12-25T00:00:00Z\n"),
        "{text}"
    );
    assert!(!text.contains("the days before"));
    assert!(text.ends_with("NUMBER 50.0\n"));
    assert_eq!(report(&w, "soon").unwrap_err(), "SINCE=soon is no time");
    w.prints(TRIALS, "");
    assert_eq!(
        report(&w, "2026-12-25T00:00:00Z").unwrap(),
        "no change was judged, landed since 2026-12-25T00:00:00Z\nNUMBER 0.0\n"
    );
    // none judged in the days before, and none short
    w.prints(LOOKS, &look("S7", 30, &json!({"works": figure("good")})));
    let text = report(&w, "").unwrap();
    assert!(
        text.contains("One of the two spans has nothing judged"),
        "{text}"
    );
    assert!(text.contains("What became of them: none."));
    w.prints(
        LOOKS,
        &(look("S7", 30, &json!({"works": figure("good")}))
            + &look("S8", 25, &json!({"works": figure("good")}))),
    );
    assert!(report(&w, "")
        .unwrap()
        .contains("moved by +0.0 in 100; twice the standard error of that is 0.0: not higher"));
    let words = ["changes".to_owned(), "soon".to_owned()];
    assert_eq!(w.with(|p| cli(&words, p)).code, 1);
}

// Catches a report's own lines that nobody is asked of, and a finding on what several changes share filed after a step that loses less.
// Asserts PROCESS_REVIEWED_DAILY.short_changes_asked.
#[test]
fn a_finding_on_the_changes_is_ranked_by_the_tokens_of_those_it_names() {
    let w = World::new("changes-run");
    w.write("lists/changes.md", "- **C2. What do they share?** Ask.\n");
    w.set(&json!({"reports": [
        {"name": "tasks", "holds": "", "checklist": "lists/tasks.md", "commands": ["tasks"], "nothing": ""},
        {"name": "changes", "holds": "change:", "lines": true, "checklist": "lists/changes.md", "commands": ["changes-short"], "nothing": "no change"}]}));
    w.prints("steps", &(super::flag("a", "above", 10) + "TOTAL 1000\n"));
    w.prints("tasks", "the report");
    w.prints("changes-short", "# short\n- **L1. S1** x; OPEN; took 2.00 in 100 of these days' tokens\n- **L2. S2** y; 1.50 in 100 of these days' tokens\n- **L3. S3** no share\n");
    w.with(|p| begin(p, NOW)).unwrap();
    assert!(w
        .page()
        .contains("Its 3 numbered lines stand in its text.\n"));
    w.answer("1: WRONG slow\nT1: FINE no\nT2: FINE no", 1, false);
    assert_eq!(w.last()["ask"]["of"], json!(["L1", "L2", "L3", "C2"]));
    w.answer("L1: WRONG no task\nL2: FINE S9 holds it\nL3: FINE let go\nC2: WRONG L1 and L2 changed one rule", 1, false);
    // 2 in 100 of the tokens for each, the question by the larger of its two lines and not their sum, then 1 in 100 of the time
    assert_eq!(w.last()["ask"]["of"], json!(["L1", "C2", "1"]));
    w.answer("1: TASK A | NOW 5 s | SHOULD 1 s | BY make a | WHY a.rs\nC2, L1: TASK two changes of one rule | NOW 16.4 | SHOULD 10 | BY make changes-short | WHY both guessed", 1, false);
    let filed = w.last()["filed"].clone();
    assert_eq!(filed[0]["title"], "two changes of one rule");
    assert_eq!(
        filed[0]["mark"],
        "the daily review, two changes of one rule"
    );
    assert!((filed[0]["share"].as_f64().unwrap() - 0.035).abs() < 1e-9);
    assert_eq!(filed[1]["step"], "a");
}

// Catches a case joined to another task told as let go while that one is open, one mended by other work told so, a name that is no task followed, and two tasks joined
// to each other followed without end.
// Asserts PROCESS_REVIEWED_DAILY.short_changes_asked.
#[test]
fn a_withdrawn_task_is_told_by_its_reason_and_by_the_task_that_carries_its_case() {
    let w = world("changes-withdrawn");
    known(&w);
    let reasons = [
        ("joined to S70, which carries its case", "; OPEN (S70);"),
        ("joined to S71, which carries its case", "; MENDED (S71);"),
        (
            "joined to S72, which carries its case",
            "; MENDED (S72: mended by S9);",
        ),
        (
            "the log holds none, and S70 holds the case",
            "; OPEN (S70);",
        ),
        (
            "joined to S99, and mended",
            "; MENDED (S34: joined to S99, and mended);",
        ),
        ("its rule is gone", "; TAKEN OUT (S34: its rule is gone);"),
        (
            "joined to S34.",
            "; LET GO (S34, which no file holds or which names itself);",
        ),
    ];
    for (why, end) in reasons {
        let heads = format!("staging:specs/closed/S34.md:watch: look S4 A.r works\nstaging:specs/closed/S34.md:withdrawn: {why}\nstaging:specs/open/S70.md:title: a\nstaging:specs/closed/S71.md:title: b\nstaging:specs/closed/S72.md:withdrawn: mended by S9\n");
        w.prints(HEADS, &heads);
        w.prints(
            LANDED,
            "develop:specs/closed/S71.md:title: b\ndevelop:specs/closed/S34.md:title: c\n",
        );
        let text = report(&w, "").unwrap();
        assert!(
            line(&text, "S4").contains(end),
            "{why}: {}",
            line(&text, "S4")
        );
    }
}

// Catches a removal that was withdrawn told as a change taken out, and one that landed hidden by a mend still open.
// Asserts PROCESS_REVIEWED_DAILY.short_changes_asked.
#[test]
fn only_a_removal_that_landed_took_the_change_out() {
    let w = world("changes-removal");
    known(&w);
    let landed = "develop:specs/closed/S38.md:title: c\ndevelop:specs/closed/S71.md:title: b\n";
    w.prints(LANDED, landed);
    let removal = "staging:specs/closed/S38.md:watch: the daily review, S8 taken out\nstaging:specs/closed/S71.md:title: b\n";
    for (why, end) in [
        ("it helps", "; LET GO (S38: it helps);"),
        ("mended by S9", "; MENDED (S38: mended by S9);"),
        ("joined to S71, which holds it", "; MENDED (S71);"),
        ("its rule is gone", "; TAKEN OUT (S38: its rule is gone);"),
    ] {
        let heads = format!("{removal}staging:specs/closed/S38.md:withdrawn: {why}\n");
        w.prints(HEADS, &heads);
        let text = report(&w, "").unwrap();
        assert!(line(&text, "S8").contains(end), "{}", line(&text, "S8"));
    }
    // one that landed took it out, whether or not the rule went with it and a mend is open
    let heads = format!("{removal}staging:specs/open/S70.md:watch: look S8 A.r works\n");
    w.prints(HEADS, &heads);
    for cards in ["develop:d/A/CLAUDE.md:- `r`: a rule\n", ""] {
        w.prints(CARDS, cards);
        let text = report(&w, "").unwrap();
        assert!(line(&text, "S8").contains("; TAKEN OUT (S38);"));
    }
}

// Catches a later word of a withdrawal taken over the first that fits, a rule named with its decision named twice, and a setting judged by an
// earlier of the sets that followed it.
// Asserts PROCESS_REVIEWED_DAILY.short_changes_asked.
#[test]
fn the_first_word_that_fits_and_the_latest_set_decide() {
    let w = world("changes-first");
    w.set(&json!({"changes": {"looks": "looks/*", "trials": "trials.jsonl", "cards": "cards/*", "specs": "specs", "ends": [["by ruling", "let go"], ["mended", "mended"]], "days": 3, "days-before": 7}}));
    w.prints(HEADS, "staging:specs/closed/S34.md:watch: look S4 B.x works\nstaging:specs/closed/S34.md:withdrawn: by ruling, not mended\n");
    let dotted = look("S4", 30, &json!({"works": figure("missed")}))
        .replace("\"rule\":\"r\"", "\"rule\":\"B.x\"");
    let other = look("S5", 30, &json!({"works": figure("missed")}))
        .replace("\"rule\":\"r\"", "\"rule\":\"B.x\"");
    w.prints(LOOKS, &(dotted + &other));
    w.prints(
        TRIALS,
        &(trial("places", ("12", "7"), 31, "BETTER")
            + &trial("places", ("9", "12"), 30, "BETTER")
            + &trial("places", ("7", "9"), 29, "WORSE")),
    );
    let text = report(&w, "").unwrap();
    assert!(line(&text, "S4").contains("; B.x; "), "{text}");
    assert!(
        line(&text, "S4").contains("; LET GO (S34: by ruling, not mended)"),
        "{text}"
    );
    assert!(
        line(&text, "places@29").contains("; TAKEN OUT (it is 7 again)"),
        "{text}"
    );
}

// The lapse reader over a transcript in small, the model's answers given by the test: which messages are read, what is held, once.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use serde_json::{json, Value};

use super::{
    asked_by_gm, judge, marker, model_of, object, shown, told, unanswered, unmended, Flag, Reader,
    CONFIRM, KINDS, LAPSE, LARGE, QUESTION, READ, REPEAT, SMALL,
};
use karo_os::tempdir::TempDir;
use karo_os::testkit;

const SLOW: &str = "That was too slow on my part.";

fn typed(words: &str) -> Value {
    json!({"type": "user", "origin": {"kind": "human"}, "message": {"content": words}})
}

fn ended(words: &str) -> Value {
    json!({"type": "assistant", "message": {"stop_reason": "end_turn", "content": [{"type": "text", "text": words}]}})
}

fn notice() -> Value {
    json!({"type": "user", "origin": {"kind": "task-notification"}, "message": {"content": "<task-notification>"}})
}

// A clone holding the transcript `records`.
fn world(records: &[Value]) -> TempDir {
    karo_os::log::quiet();
    let d = TempDir::new("guard-lapse");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let lines: Vec<String> = records.iter().map(Value::to_string).collect();
    std::fs::write(d.join("tr.jsonl"), lines.join("\n") + "\n").unwrap();
    d
}

fn stop(d: &Path, said: &str) -> Value {
    json!({"session_id": "s1", "cwd": d, "transcript_path": d.join("tr.jsonl"), "last_assistant_message": said})
}

// A first read that lists `sentence` as a problem with `answer`, below one that is answered.
fn first(sentence: &str, answer: &str) -> String {
    json!({"problems": [{"sentence": "a", "mended_by": "a fix"}, {"sentence": sentence, "mended_by": answer}]}).to_string()
}

fn second(verdict: &str) -> String {
    json!({"says": "slow", "passes": "none", "verdict": verdict}).to_string()
}

// A first read with one unanswered sentence of each of the first three kinds.
fn all_three() -> String {
    json!({
        "questions": [{"sentence": "Shall I?", "why": "none"}],
        "promises": [{"sentence": "From now on I look first.", "held_by": "none"}],
        "problems": [{"sentence": SLOW, "mended_by": "none"}],
    })
    .to_string()
}

// Has the `claude` this thread stands in for give `answers` in turn; the arguments of each call.
fn model(answers: Vec<String>) -> Rc<RefCell<Vec<Vec<String>>>> {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let (seen, left) = (calls.clone(), RefCell::new(answers.into_iter()));
    testkit::program("claude", move |_, args| {
        seen.borrow_mut()
            .push(args.iter().map(|a| (*a).to_owned()).collect());
        left.borrow_mut().next().map_or_else(
            || testkit::says(1, ""),
            |a| {
                testkit::says(
                    0,
                    &json!({"result": a, "modelUsage": {"m": {}}}).to_string(),
                )
            },
        )
    });
    calls
}

// What `judge` rules of the message "m", or why a read failed.
fn judged(read: Reader, settled: bool) -> Result<Vec<Flag>, &'static str> {
    let mut flags = Vec::new();
    judge("m", read, &|_| settled, &mut flags).map(|()| flags)
}

fn ruled(flags: &[Flag]) -> Vec<(&str, &str, bool)> {
    let of = |f: &'_ Flag| (f.kind.rule, f.held);
    flags
        .iter()
        .map(|f| (of(f).0, f.sentence.as_str(), of(f).1))
        .collect()
}

// Whether the tests' guard log names `words`.
fn logged(words: &str) -> bool {
    let files = std::fs::read_dir(karo_os::log::dir()).unwrap();
    files
        .filter_map(|f| std::fs::read_to_string(f.unwrap().path()).ok())
        .any(|t| t.contains(words))
}

// Catches a hold that does not name the sentence, one said twice for a message, a read given more than the message, and one asked of another
// model or effort than the measured.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn an_admitted_lapse_with_no_fix_is_held_once() {
    let words = format!("It waited. {SLOW}");
    let d = world(&[typed("why was it empty?"), ended(&words)]);
    let calls = model(vec![first(SLOW, "None."), second("HOLD")]);
    let input = stop(&d, &format!("{words}\n\nOWED_OK: a rerun runs"));
    let said = unmended(&input).unwrap();
    assert!(said.starts_with("NO FIX NAMED"), "{said}");
    assert!(said.contains(&format!(":\n  {SLOW}\nTell him")), "{said}");
    assert_eq!(unmended(&input), None);
    let calls = calls.borrow();
    // and two of the GM's own words
    assert_eq!(calls.len(), 4);
    assert!(calls[2][1].ends_with("\n\nTHE GM WROTE:\nwhy was it empty?"));
    assert!(calls[3][1].starts_with("THE COMPLAINTS ON RECORD:\nnone\n"));
    let given = format!("THE MESSAGE:\n{words}");
    assert_eq!(calls[0][1], given);
    assert_eq!(
        calls[1][1],
        format!("{given}\n\nTHE FLAG: a problem\nTHE SENTENCE:\n{SLOW}")
    );
    assert_eq!(calls[0].last().unwrap(), READ);
    assert_eq!(calls[1].last().unwrap(), CONFIRM);
    let by = |n: usize| (calls[n][3].as_str(), calls[n][5].as_str());
    assert_eq!([by(0), by(1)], [("sonnet", "low"); 2]);
    assert_eq!(by(2), ("opus", "medium"));
    assert!(logged(LAPSE));
    // the tokens of each read that was answered are kept, since it leaves no transcript to count them from
    let kept = karo_lane_facts::short_reads::kept(&d.join(".git"));
    assert_eq!(kept.len(), 2);
}

// Catches one of the three kinds never told, told out of its own words, or a session not told how to write it next time.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn one_read_asks_all_three_and_each_is_told_in_its_own_words() {
    let d = world(&[typed("how is it?"), ended("m")]);
    let _calls = model(vec![all_three(), second("HOLD"), second("HOLD")]);
    let said = unmended(&stop(&d, "m")).unwrap();
    for words in [
        "QUESTION WITHOUT ITS REASON",
        "\n  Shall I?\nDecide it if you can",
        "PROMISE WITH NOTHING TO HOLD IT",
        "\n  From now on I look first.\nTell him",
        "NO FIX NAMED",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert_eq!(said.matches(super::how::HOW).count(), 1);
    assert!(said.ends_with(super::how::HOW), "{said}");
}

// Catches the first read's prompt losing what is the GM's own to say, wrong 6 times in 11 wakes, or a decision that waits on him let by with it.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn what_the_gm_kept_for_himself_is_no_question() {
    for words in [
        "which tasks go on their own list of work",
        "a pause of theirs told as standing until they lift it",
        "a decision listed as waiting on them, or an offer to do or add something: list those.",
    ] {
        assert!(READ.contains(words), "{words}");
    }
}

// Catches a lapse let by because the one case it speaks of was mended, one the second read is not told the kind of, and a wake that says not what
// is owed.
// Asserts GM_ESCALATIONS_FILTERED.lapse_not_repeated.
#[test]
fn a_lapse_mended_this_once_is_held_for_the_next_time() {
    let never = "The filing was refused and I never checked.";
    let words = format!("{never} It is being worked now.");
    let d = world(&[typed("is it fixed?"), ended(&words)]);
    let read = |next: &str| {
        json!({
            "problems": [{"sentence": never, "mended_by": "It is being worked now."}],
            "repeats": [{"sentence": never, "next_time": next}],
        })
        .to_string()
    };
    let calls = model(vec![read("none"), second("HOLD")]);
    let said = unmended(&stop(&d, &words)).unwrap();
    assert!(said.starts_with("IT CAN HAPPEN AGAIN: "), "{said}");
    let held = said.contains(&format!(":\n  {never}\nThis one case"));
    assert!(held, "{said}");
    assert!(calls.borrow()[1][1].contains("\n\nTHE FLAG: a repeat\nTHE SENTENCE:\n"));
    assert!(logged(REPEAT));
    let twin = format!("{words} S9 tells me of the next refusal.");
    let _calls = model(vec![read("S9 tells me of the next refusal")]);
    assert_eq!(unmended(&stop(&d, &twin)), None);
}

// Catches one sentence told twice, as a fault with no fix and as a lapse that can happen again, and one the second read passed as a fault lost.
// Asserts GM_ESCALATIONS_FILTERED.lapse_not_repeated.
#[test]
fn a_sentence_held_as_a_fault_is_not_held_again_as_a_lapse() {
    let both = json!({
        "problems": [{"sentence": SLOW, "mended_by": "none"}],
        "repeats": [{"sentence": SLOW, "next_time": "none"}],
    });
    let ask = |fault: &str| {
        let read = |_: &str, system: &str, prompt: &str| {
            let verdict = if prompt.contains("a problem\n") {
                fault
            } else {
                "HOLD"
            };
            Some(if system == READ {
                both.clone()
            } else {
                json!({ "verdict": verdict })
            })
        };
        let flags = judged(&read, false).unwrap();
        let held = flags.iter().filter(|f| f.held);
        held.map(|f| f.kind.rule).collect::<Vec<_>>()
    };
    assert_eq!(ask("HOLD"), [LAPSE]);
    assert_eq!(ask("PASS"), [REPEAT]);
}

// Catches a false alarm that wakes the session, or one that leaves no line in the log.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
#[test]
fn a_flag_the_second_read_passes_wakes_nobody_and_is_logged() {
    let d = world(&[typed("how is it?"), ended("m")]);
    let says = "Next time I'll look, a line of S2916's own.";
    let read = json!({"promises": [{"sentence": says, "held_by": "none"}]}).to_string();
    let _calls = model(vec![read, second("PASS")]);
    assert_eq!(unmended(&stop(&d, "m")), None);
    assert!(logged(says) && logged("promise-unheld"));
}

// Catches a question put to the second read, which passes the fainter ones, and one held that names its reason.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn a_question_is_held_on_the_first_read_alone() {
    let d = world(&[typed("how is it?"), ended("m")]);
    let ask = |s: &str, why: &str| json!({"sentence": s, "why": why});
    let read =
        json!({"questions": [ask("Shall I?", "none"), ask("Which one?", "no rule covers it")]});
    let calls = model(vec![read.to_string()]);
    let said = unmended(&stop(&d, "m")).unwrap();
    let held = said.contains("\n  Shall I?\n") && !said.contains("Which one?");
    assert!(held, "{said}");
    assert!(calls.borrow().iter().all(|c| c.last().unwrap() != CONFIRM));
    assert!(logged(QUESTION));
}

// Catches an answered sentence asked about, one listed twice asked about twice, and a reply with no such list or no JSON taken for a flag.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn only_an_unanswered_sentence_is_put_to_the_second_read() {
    let bare = |s: &str| json!({"sentence": s, "mended_by": ""});
    let read = json!({"problems": [bare("a"), bare("a"), bare(" "), {"sentence": "c", "mended_by": "T9"}, bare("b")]});
    assert_eq!(unanswered(&read, &KINDS[2]), ["a", "b"]);
    assert!(unanswered(&read, &KINDS[0]).is_empty());
    let flags = judged(
        &|_, system, prompt| {
            let verdict = if prompt.ends_with("\nb") {
                "HOLD"
            } else {
                "PASS"
            };
            Some(if system == READ {
                read.clone()
            } else {
                json!({ "verdict": verdict })
            })
        },
        false,
    )
    .unwrap();
    assert_eq!(ruled(&flags), [(LAPSE, "a", false), (LAPSE, "b", true)]);
    let said = told(&flags, &[]).unwrap();
    let held = said.contains("\n  b\n") && !said.contains("\n  a\n");
    assert!(held, "{said}");
}

// Catches a question that `escalation-check` has read held for its reason, and a fault let by because a question was.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn a_settled_question_is_passed_and_nothing_else_is() {
    let ask = |settled| {
        let read = |_: &str, system: &str, _: &str| {
            object(&if system == READ {
                all_three()
            } else {
                second("HOLD")
            })
        };
        ruled(&judged(&read, settled).unwrap()).len()
    };
    assert_eq!((ask(false), ask(true)), (3, 2));
    // the filter dispatched in the turn is what settles one
    let call = json!({"type": "assistant", "message": {"stop_reason": "tool_use", "content": [{"type": "tool_use", "name": "Agent",
        "input": {"subagent_type": "escalation-check"}}]}});
    let d = world(&[typed("how is it?"), call, ended("m")]);
    let _calls = model(vec![all_three(), second("HOLD"), second("HOLD")]);
    let said = unmended(&stop(&d, "m")).unwrap();
    assert!(said.starts_with("PROMISE WITH"), "{said}");
}

// Catches a message of a turn the GM did not start let by unread where its words ask, offer or promise something.
// Asserts GM_ESCALATIONS_FILTERED.offer_significant.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
#[test]
fn a_turn_the_gm_did_not_start_is_read_where_its_words_ask_or_promise() {
    for words in [
        "It is in. I can revert it if you want.",
        "From now on I'll look first.",
    ] {
        let d = world(&[typed("q"), ended("an answer"), notice(), ended(words)]);
        let calls = model(vec![all_three(), second("PASS"), second("PASS")]);
        let said = unmended(&stop(&d, words)).unwrap();
        assert!(said.starts_with("QUESTION WITHOUT"), "{said}");
        // no word of the GM's to read
        assert_eq!(calls.borrow().len(), 3);
    }
}

// Catches a fault already held being lost to a read that fails after it.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_late_failure_keeps_what_was_held() {
    let d = world(&[typed("how is it?"), ended("m")]);
    let bare = |s: &str| json!({"sentence": s, "mended_by": "none"});
    let read = json!({"problems": [bare(SLOW), bare("The line jammed.")]}).to_string();
    let _calls = model(vec![read, second("HOLD")]);
    let said = unmended(&stop(&d, "m")).unwrap();
    assert!(said.contains(&format!("\n  {SLOW}\nTell him")), "{said}");
    assert!(logged("a read failed or gave no JSON"));
}

// Catches the message of 2026-12-31 the GM asked about let by unread, since a job's end had started its turn, and a prompt that no longer asks
// of a thing told as done that was not.
// Asserts GM_ESCALATIONS_FILTERED.lapse_not_repeated.
#[test]
fn a_slip_owned_in_a_turn_the_gm_did_not_start_is_held() {
    let nothing = "The command I used only works while the queue is paused, so it did nothing.";
    let words = format!("One correction to what I said: S3400 has not started. {nothing} I'm now moving it to the front of the queue instead.");
    let d = world(&[typed("q"), ended("an answer"), notice(), ended(&words)]);
    let read = json!({"repeats": [{"sentence": nothing, "next_time": "none"}]}).to_string();
    let calls = model(vec![read, second("HOLD")]);
    let said = unmended(&stop(&d, &words)).unwrap();
    let held = said.starts_with("IT CAN HAPPEN AGAIN: ") && said.contains(nothing);
    assert!(held, "{said}");
    // no word of the GM's to read
    assert_eq!(calls.borrow().len(), 2);
    assert!(READ.contains("List too each thing the session had told the GM, or taken, as done"));
    assert!(CONFIRM.contains("was done, started, moved or stopped was not"));
}

// Catches a turn no message of the GM stands in being read, a notice's among them, where its words ask and promise nothing.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn no_other_message_of_such_a_turn_is_read() {
    let calls = model(Vec::new());
    let notices = world(&[typed("q"), ended("an answer"), notice(), ended("It is in.")]);
    assert_eq!(unmended(&stop(&notices, "It is in.")), None);
    let d = world(&[typed("q")]);
    assert_eq!(unmended(&stop(&d, "OWED_OK: it runs")), None);
    let mut nameless = stop(&d, SLOW);
    nameless["session_id"] = json!("");
    assert_eq!(unmended(&nameless), None);
    let mut nowhere = stop(&d, SLOW);
    nowhere["cwd"] = json!("/");
    assert_eq!(unmended(&nowhere), None);
    assert!(calls.borrow().is_empty());
}

// Catches a correction of the GM's that wakes the session, alone or beside a lapse of its own, or that leaves no row.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_correction_of_the_gm_s_is_kept_and_wakes_nobody() {
    let wrong = "Why was it filed as docs?";
    let read =
        json!({"work": "the filing", "wrong": "its kind", "words": wrong, "verdict": "HOLD"})
            .to_string();
    let none = || json!({"problems": []}).to_string();
    let kept = |d: &TempDir| {
        std::fs::read_to_string(d.join(".git/karo-question-misses.jsonl"))
            .unwrap()
            .contains(wrong)
    };
    let d = world(&[ended("Filed it."), typed(wrong), ended("Refiled.")]);
    let _calls = model(vec![none(), read.clone(), read.clone()]);
    assert_eq!(unmended(&stop(&d, "Refiled.")), None);
    assert!(kept(&d));
    let d = world(&[typed(wrong), ended(SLOW)]);
    let _calls = model(vec![
        first(SLOW, "none"),
        second("HOLD"),
        read.clone(),
        read,
    ]);
    let said = unmended(&stop(&d, SLOW)).unwrap();
    assert!(said.starts_with("NO FIX NAMED"), "{said}");
    assert!(!said.contains(wrong), "{said}");
    assert!(kept(&d));
}

// Catches a failed read taken for a hold, or one that leaves no trace.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_failed_read_holds_nothing_and_is_logged() {
    let d = world(&[typed("q")]);
    let _calls = model(Vec::new());
    assert_eq!(unmended(&stop(&d, SLOW)), None);
    assert!(logged("a read failed or gave no JSON"));
}

// A message queued while the session worked is the GM's too, and one written again after a refused Stop is not read again.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn the_turn_is_read_back_to_the_message_before() {
    let blocks = json!([{"type": "text", "text": "and b9?"}, {"type": "image"}]);
    let queued = |kind: &str, prompt: &Value| json!({"type": "attachment", "attachment": {"type": "queued_command", "prompt": prompt, "origin": {"kind": kind}}});
    let d = world(&[
        typed("old"),
        ended("an answer"),
        notice(),
        typed("how is it?"),
        queued("human", &blocks),
        queued("task-notification", &json!("done")),
        ended("fine"),
    ]);
    let tr = d.join("tr.jsonl").to_string_lossy().into_owned();
    let words = asked_by_gm(&tr, "fine");
    let gm = |at: &str, said: &str| (at.to_owned(), said.to_owned());
    let first = asked_by_gm(&tr, "fine").unwrap().0[0].0.clone();
    let own = vec![gm(&first, "how is it?"), gm("Z", "and b9?")];
    let want = (own, "an answer".to_owned());
    assert_eq!(words, Some(want));
    assert_eq!(asked_by_gm(&tr, "written again"), None);
}

// Catches a line written for another check being judged as words to the GM.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_marker_line_is_left_out() {
    assert!(marker("OWED_OK: why") && marker("- `UNFILED_OK`: why"));
    assert!(!marker("The OWED_OK line") && !marker("") && !marker("OK, done"));
    assert_eq!(shown("Done.\n\nOWED_OK: why\n"), "Done.");
}

// Catches a reader's model that does not follow its setting, and one size given the other's.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn each_size_of_reader_is_the_model_its_setting_names() {
    let tree = karo_os::tempdir::TempDir::new("s2655-lapse");
    let root = tree.path();
    let models = || (model_of(root, SMALL), model_of(root, LARGE));
    let measured = ("sonnet".to_owned(), "opus".to_owned());
    // no git tree, then a record that lists neither
    assert_eq!(models(), measured);
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    assert_eq!(models(), measured);
    let row = |model: &str| json!({"takes": [model], "default": model, "sets": "x"});
    let rows = json!({"lapse-small-model": row("haiku"), "lapse-large-model": row("fable")});
    std::fs::write(root.join(".settings/knobs.json"), rows.to_string()).unwrap();
    assert_eq!(models(), ("haiku".to_owned(), "fable".to_owned()));
}

// It would catch a rewrite of the first read's prompt that drops, for one of the four things, what fails or what passes, or the word on doubt; or
// that asks for a list or a field the code does not read.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
// Asserts GM_ESCALATIONS_FILTERED.lapse_not_repeated.
#[test]
fn the_first_prompt_shows_what_fails_and_what_passes_for_each_kind() {
    assert!(READ.contains("IN DOUBT, IT PASSES"));
    for kind in &KINDS {
        // `make messages-held` tells its wake by these words
        assert!(kind.told[0].contains(karo_lane_facts::shown::OF_A_MESSAGE[0]));
        assert!(karo_lane_facts::shown::WAKE_RULES
            .iter()
            .any(|n| kind.told[0].starts_with(n)));
        let opens = format!("\n{}. The rule: ", kind.list.to_uppercase());
        let part = READ.split(&opens).nth(1).unwrap();
        let part = part.split("\n\n").next().unwrap();
        let (_, shown) = part.split_once("\nFAILS:\n").unwrap();
        let (fails, passes) = shown.split_once("\nPASSES:\n").unwrap();
        for examples in [fails, passes] {
            assert!(examples.lines().count() >= 3);
            assert!(examples.lines().all(|l| l.starts_with("- \"")));
        }
        let asked = format!("\"{}\":[{{\"sentence\":", kind.list);
        assert!(READ.contains(&asked));
        assert!(part.contains(&format!("\n\"{}\": ", kind.answer)));
        // the second read has a test for each kind it is asked of
        if let Some(name) = kind.name {
            assert!(CONFIRM.contains(&format!("\nA {}. The rule: ", name.to_uppercase())));
        }
    }
}

// Would catch the view on a setting left out of what the idle check says, not logged, or its failure not said.
// Asserts SETTING_CHANGED_WITHOUT_TASK.view_from_the_page.
#[test]
fn a_view_on_a_setting_is_told_beside_the_rest_and_logged() {
    let said = "More `compiler-places` would not help.";
    let d = world(&[typed("q")]);
    std::fs::create_dir_all(d.join(".settings")).unwrap();
    let row = json!({"compiler-places": {"takes": "count", "default": "8", "sets": "compilers", "place": "sheet"}});
    std::fs::write(d.join(".settings/knobs.json"), row.to_string()).unwrap();
    let views = json!({"views": [{"sentence": said, "setting": "compiler-places"}]}).to_string();
    let _calls = model(vec!["{}".to_owned(), views, second("HOLD")]);
    let words = unmended(&stop(&d, said)).unwrap();
    assert!(words.starts_with("SETTING'S PAGE UNREAD"), "{words}");
    assert!(words.ends_with(super::how::HOW), "{words}");
    assert!(logged("compiler-places: More"));
    let again = format!("{said} Not now.");
    let _calls = model(vec!["{}".to_owned()]);
    assert_eq!(unmended(&stop(&d, &again)), None);
    assert!(logged("setting-page-unread"));
}

// Would catch the views looked for only in a turn the GM started: the message this was built for ended a turn that a notice opened.
// Asserts SETTING_CHANGED_WITHOUT_TASK.view_from_the_page.
#[test]
fn a_view_in_a_turn_the_gm_did_not_start_is_held_and_nothing_else_is_read_there() {
    let said = "We tried 12 slots, and more would not help.";
    let d = world(&[typed("q"), ended("Well."), notice()]);
    std::fs::create_dir_all(d.join(".settings")).unwrap();
    let row = json!({"compiler-places": {"takes": "count", "default": "8", "sets": "compilers", "place": "sheet"}});
    std::fs::write(d.join(".settings/knobs.json"), row.to_string()).unwrap();
    let views = json!({"views": [{"sentence": said, "setting": "compiler-places"}]}).to_string();
    let calls = model(vec![views, second("HOLD")]);
    let words = unmended(&stop(&d, said)).unwrap();
    assert!(words.starts_with("SETTING'S PAGE UNREAD"), "{words}");
    assert_eq!(calls.borrow().len(), 2);
}

// Catches a question held for want of a reason that the session's message before it gave, as on 2026-12-31T23:17Z; one let by that the earlier
// messages do not answer, or whose read failed; and a read spent on a sentence that points back to nothing.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_sentence_that_points_back_is_ruled_on_with_the_earlier_messages() {
    let ask = "Still open from my last message: at promotion or before?";
    let listed = |s: &str| json!({"questions": [{"sentence": s, "why": "none"}]}).to_string();
    let went = |sentence: &str, before: &[Value], third: String| {
        let mut all = before.to_vec();
        all.extend([typed("and?"), ended(sentence)]);
        let d = world(&all);
        let calls = model(vec![listed(sentence), third]);
        let said = unmended(&stop(&d, sentence));
        let asked = calls.borrow();
        let back = asked
            .iter()
            .filter(|c| c[1].starts_with("THE EARLIER MESSAGES:"));
        (
            said.is_some(),
            back.map(|c| c[1].clone()).collect::<Vec<_>>(),
        )
    };
    let before = [
        ended("first"),
        typed("why?"),
        ended("Rule R keeps it for you."),
    ];
    let (held, back) = went(ask, &before, second("PASS"));
    assert!(!held);
    let given = format!("THE EARLIER MESSAGES:\nfirst\n\n-----\n\nRule R keeps it for you.\n\nTHE MESSAGE:\n{ask}\n\nTHE FLAG: questions\nTHE SENTENCE:\n{ask}");
    assert_eq!(back, [given]);
    assert!(went(ask, &before, second("HOLD")).0);
    assert!(went(ask, &before, "no JSON".to_owned()).0);
    // nothing was said before it, or what was is longer than a read is given
    assert_eq!(went(ask, &[], second("PASS")), (true, Vec::new()));
    let long = [ended(&"a ".repeat(20_001)), ended(&"b ".repeat(20_001))];
    assert_eq!(went(ask, &long, second("PASS")).1.len(), 1);
    assert_eq!(
        went("Shall I?", &before, second("PASS")),
        (true, Vec::new())
    );
}

// Catches words that point back unread as such, and an ordinary sentence taken for one.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn the_words_that_point_back() {
    for s in [
        "**S3462 overloaded the machine,** as we discussed.",
        "the two small records I said were on their way in are stuck",
        "My earlier question stands.",
        "Still waiting on you: the cache",
    ] {
        assert!(super::earlier::points_back(s), "{s}");
    }
    for s in [
        "Shall I?",
        "The first review started late, and I should have told you then.",
    ] {
        assert!(!super::earlier::points_back(s), "{s}");
    }
}

// Would catch a message read at a Stop where the read cannot be recorded, which would hold every Stop after it.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question
#[test]
fn a_message_is_not_taken_where_its_reading_cannot_be_kept() {
    let bare = karo_os::tempdir::TempDir::new("lapse-no-repository");
    assert!(!super::taken(bare.path(), "s", "key"));
}

// Catches a sentence that names a question the filter kept asked about again, and every sentence passed where it kept none.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn a_kept_question_or_a_read_turn_settles_a_sentence() {
    let kept = ["Q12".to_owned()];
    assert!(super::settling(false, &kept)("Q12: which color?"));
    assert!(!super::settling(false, &kept)("Which color?"));
    assert!(super::settling(true, &[])("Which color?"));
}

use karo_lane::pool_hold::Held;
use karo_os::iso::epoch;

use super::{best, days, heard, Asked};
use crate::turns::said::Theirs;

const AT: &str = "2026-12-28T05:00:00Z";

fn hold(reason: &str) -> Held {
    Held {
        reason: reason.to_owned(),
        ..Held::default()
    }
}

fn asked(hold: &Held, name: &str, messages: &[Theirs], by: f64) -> Asked {
    best(heard(hold, name, messages).as_ref(), by)
}

// What the GM's message `said`, in answer to `answers`, makes of a hold on `name` for `reason`.
fn judged(name: &str, reason: &str, said: &str, answers: &str) -> Asked {
    let sent = Theirs {
        at: epoch(AT),
        said: said.to_owned(),
        answers: answers.to_owned(),
    };
    asked(&hold(reason), name, &[sent], epoch("2026-12-28T06:00:00Z"))
}

// A hold: the task, the session's reason, what the GM said, what they were answering, and what it is judged.
type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Asked,
);

// Reasons whose words are not quoted or not found, the first of them those that took the figure from 93.9 to 0.0.
fn unfound() -> Vec<Row> {
    let s12 = "standalone S12";
    vec![
        // the reasons that took the figure from 93.9 to 0.0
        (
            s12,
            "after the token savings the GM 2026-12-28 put first",
            "Put S12 off.",
            "",
            Asked::Unquoted,
        ),
        (
            s12,
            "\"put S12 off till Monday\"",
            "Put S12 off till Monday.",
            "",
            Asked::Unquoted,
        ),
        (
            s12,
            "the GM 2026-12-28: \"token savings\"",
            "Token savings first. Hold S12.",
            "",
            Asked::Unquoted,
        ),
        (
            s12,
            "the GM, 2026-12-28: \"hold S12 for now\"",
            "Token savings come first.",
            "",
            Asked::Unfound,
        ),
        (
            s12,
            "the GM, 2026-12-27: hold S12 for now",
            "Hold S12 for now.",
            "",
            Asked::Unfound,
        ),
    ]
}

// Their true words, of another matter or no ask to hold.
fn not_an_ask(at: f64) -> Vec<Row> {
    let s12 = "standalone S12";
    vec![
        (
            s12,
            "the GM, 2026-12-28: \"token savings come first\"",
            "Token savings come first.",
            "",
            Asked::Other(at),
        ),
        (
            s12,
            "the GM, 2026-12-28: \"let S13 wait a while\"",
            "Do S12. Let S13 wait a while.",
            "",
            Asked::Other(at),
        ),
        (
            s12,
            "the GM, 2026-12-28: \"let that wait a while\"",
            "Let that wait a while.",
            "S120 is next.",
            Asked::Other(at),
        ),
        (
            s12,
            "the GM, 2026-12-28: \"have we done S12\"",
            "Have we done S12 yet?",
            "",
            Asked::NoHold(at),
        ),
        (
            s12,
            "the GM, 2026-12-28: \"why does S12 wait\"",
            "Why does S12 wait so long.",
            "",
            Asked::NoHold(at),
        ),
        (
            s12,
            "the GM, 2026-12-28: \"hold S12 back again\"",
            "Don't hold S12 back again.",
            "",
            Asked::NoHold(at),
        ),
    ]
}

// What they did ask.
fn asked_for_it(at: f64) -> Vec<Row> {
    let s12 = "standalone S12";
    vec![
        // what they did ask
        (
            s12,
            "the GM, 2026-12-28: \"let S12 wait a while\"",
            "Yes. Let S12 wait a while.",
            "",
            Asked::Yes(at),
        ),
        (
            s12,
            "the GM 2026-12-28 ~05:00Z: hold s12 for now (S9 first)",
            "Hold S12 for now.",
            "",
            Asked::Yes(at),
        ),
        (
            s12,
            "the GM, 2026-12-28: \"let that wait [...] the savings first\"",
            "Let that wait a while. I want the savings first.",
            "S12 is next.",
            Asked::Yes(at),
        ),
        (
            s12,
            "the GM, 2026-12-28: \"want that now. Put it off\"",
            "I do not want that now. Put it off.",
            "S12 is next.",
            Asked::Yes(at),
        ),
        (
            "502 T8",
            "the GM, 2026-12-28: let T08 of 502 wait",
            "Let T08 of 502 wait.",
            "So 502 T08 is next.",
            Asked::NoHold(at),
        ),
        (
            "502 T8",
            "the GM, 2026-12-28: let F502.T08 wait",
            "Let F502.T08 wait.",
            "",
            Asked::Yes(at),
        ),
        (
            "502 T8",
            "the GM, 2026-12-28: put feature 502 off",
            "Put feature 502 off.",
            "",
            Asked::Yes(at),
        ),
        (
            "502 T8",
            "the GM, 2026-12-28: put F502.T9 off now",
            "Put F502.T9 off now.",
            "",
            Asked::Other(at),
        ),
    ]
}

// Catches a hold that merely cites the GM and a day taken for theirs, and their true words of another matter taken for an ask to hold the task.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the first of a run to ask builds the forms of an ask, large patterns
#[test]
fn a_hold_is_theirs_only_where_a_message_asks_for_it_of_that_task() {
    let at = epoch(AT);
    let all = unfound()
        .into_iter()
        .chain(not_an_ask(at))
        .chain(asked_for_it(at));
    for (name, reason, said, answers, want) in all {
        let got = judged(name, reason, said, answers);
        assert_eq!(got, want, "{reason} / {said}");
    }
}

// Catches a complaint, a denial or an order the other way taken for an ask to hold the task, by the session's quoting it, and a plain ask not
// seen as one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the first of a run to ask builds the forms of an ask, large patterns
#[test]
fn only_an_order_or_a_leave_to_put_the_task_off_is_an_ask() {
    let is = |said: &str| {
        let reason = format!(
            "the GM, 2026-12-28: \"{}\"",
            said.trim_end_matches(['.', '?'])
        );
        judged("standalone S12", &reason, said, "")
    };
    for said in [
        "Don't put S12 off.",
        "S12 should never be put off.",
        "I didn't ask you to hold S12.",
        "I don't want you to hold S12.",
        "You keep putting S12 off.",
        "The hold on S12 was wrong.",
        "It was wrong to hold S12.",
        "Why should S12 wait.",
        "S12 can wait no longer.",
        "S12 went in later than S13.",
        "Hold on, S12 is important.",
        "Wait for S12 to finish.",
        "Hold S13 until S12 is done.",
        "Don't start S13 before S12.",
        "Don't start anything until S12 is done.",
        "Should we hold S12?",
        "Lift the hold on S12 today.",
        "Don't touch that again, S12 matters.",
        // a complaint or another order around the words of a leave
        "It's ridiculous that S12 has to wait.",
        "I am annoyed that S12 can wait.",
        "How is it that S12 has to wait.",
        "S12 has to wait.",
        "I see you decided S12 can wait.",
        "So S12 can wait forever while trivia runs.",
        "Don't touch S12's tests, finish S12 today.",
        "Don't touch S12's tests.",
        "Please hold S12 to the highest priority.",
        "You said: hold S12 for now.",
        "Hold S12 and you are fired.",
    ] {
        assert_eq!(is(said), Asked::NoHold(epoch(AT)), "{said}");
    }
    for said in [
        "Hold off on S12 for now.",
        "I want you to hold S12 a while.",
        "Please put S12 on hold.",
        "S11, S12 and S13 can wait.",
        "Leave S12 for later.",
        "I do not want to work on S12 anytime soon.",
        "S12 should be put off a week.",
        "Yes, please put S12 off until the week's reset.",
        "Okay, I think S12 can wait until S13 is done.",
        "Don't start S12 yet!",
    ] {
        assert_eq!(is(said), Asked::Yes(epoch(AT)), "{said}");
    }
}

// Catches a message that came after the start taken for the reason of the hold, and a lesser answer told over the ask itself.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the first of a run to ask builds the forms of an ask, large patterns
#[test]
fn the_best_of_the_messages_sent_by_then_is_told() {
    let sent = |utc: &str, said: &str| Theirs {
        at: epoch(utc),
        said: said.to_owned(),
        answers: String::new(),
    };
    let all = [
        sent("2026-12-28T05:00:00Z", "I said let S12 wait a while."),
        // the evening of the 28th by their clock
        sent("2026-12-29T04:00:00Z", "Let S12 wait a while."),
        sent("2026-12-29T06:00:00Z", "Let S12 wait a while."),
    ];
    let h = hold("the GM, 2026-12-28: \"let S12 wait a while\"");
    let by = |utc: &str| asked(&h, "standalone S12", &all, epoch(utc));
    assert_eq!(by("2026-12-28T04:00:00Z"), Asked::Unfound);
    assert_eq!(by("2026-12-28T06:00:00Z"), Asked::NoHold(all[0].at));
    assert_eq!(by("2026-12-30T00:00:00Z"), Asked::Yes(all[1].at));
    let want = (epoch("2026-12-28T00:00:00Z"), epoch("2026-12-29T05:00:00Z"));
    assert_eq!(days([&h, &h].into_iter()), [want]);
    let none = hold("after the savings the GM 2026-12-28 put first");
    assert_eq!(days([&none].into_iter()), []);
}

// Catches two answers told in the same words.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_answer_says_what_was_found() {
    let t = epoch(AT);
    let all = [
        Asked::Unquoted,
        Asked::Unfound,
        Asked::Other(t),
        Asked::NoHold(t),
        Asked::Yes(t),
    ];
    let said: std::collections::BTreeSet<String> = all.iter().map(Asked::said).collect();
    assert_eq!(said.len(), 5);
    assert_eq!(all[4].said(), format!("THE GM ASKED for it at {AT}"));
}

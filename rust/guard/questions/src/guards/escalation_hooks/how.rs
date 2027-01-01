// How a message to the GM is written, in five lines, said whole wherever a message is refused and after each summary of the session's
// conversation (S3340). Until then a refusal ended in the one rule just broken, and the next message broke another.
//
// The lines are those that open the points of "Writing to the GM" in `docs/instructions/main-session.md`, word for word: a test holds them to it.

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};

pub(super) const HOW: &str = "How a message to the GM is written:
- Decide what you can, and tell it as decided: no tail that hands it back
- A question stands beside why you could not decide it: the decision or rule you looked up, by its name, or what they kept for themselves
- A problem stands beside its fix, its task, or why nothing is owed; a slip of yours, beside what will do it for you next time
- Work put off is filed in the same turn (`make task-add`, `make owe` for a one-off), and a lasting promise names what holds it
- \"Done\" is said only of what was measured or looked at, and names it";

// What the GM's own prompt is followed by: the checks that still fired at messages once the list above was told (S3596), in the words of what those
// messages lacked. The list is not said there, since each prompt's words stay in the conversation and are paid for at every call after.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(super) const ASKED: &str = "Before you send the GM your answer: a question says why you could not decide it, asked again too; each fault, cause or slip you name has its \
fix or task beside it, and a slip what catches the next; what a setting should be is said after its page and `make settled SET=<setting>`.";

// The refusals of one Stop as one, with the list at its end where any of them judges the message.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
pub(super) fn refused_once(judged: bool, answers: Vec<Answer>) -> Vec<Answer> {
    let (mut said, mut rest) = (Vec::new(), Vec::new());
    for answer in answers {
        match answer {
            Answer::Refuse(why) => said.push(why),
            other => rest.push(other),
        }
    }
    if said.is_empty() {
        return rest;
    }
    if judged {
        said.push(HOW.to_owned());
    }
    rest.insert(0, Answer::Refuse(said.join("\n\n")));
    rest
}

// What a refusal that judges the message opens with; the others are of the tree or of the clock, whatever the message says.
const OF_THE_MESSAGE: [&str; 5] = [
    "FINDINGS UNFILTERED:",
    "QUESTIONS WAIT ON THE GM",
    "READY FOR THE GM:",
    "PROMISED FOR LATER, NOT OWED:",
    "WORK SAID TO BE UNDER WAY,",
];

// Whether any of `answers` refuses the message for its own words.
pub(super) fn judges(answers: &[Answer]) -> bool {
    let of = |t: &String| OF_THE_MESSAGE.iter().any(|o| t.starts_with(o));
    answers
        .iter()
        .any(|a| matches!(a, Answer::Refuse(t) if of(t)))
}

// The list, at the start that follows a summary, when the session no longer holds the page it is from.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
pub(super) fn at_start(event: &Event) -> Vec<Answer> {
    let after = field(&event.input, "source") == "compact";
    let own = field(&event.input, "agent_id").is_empty();
    if after && own {
        return vec![Answer::Print(HOW.to_owned())];
    }
    Vec::new()
}

// `answers` to a prompt without the line that ends the GM's own.
#[cfg(test)]
pub(crate) fn but_asked(mut answers: Vec<Answer>) -> Vec<Answer> {
    answers.retain(|a| *a != Answer::Print(ASKED.to_owned()));
    answers
}

#[cfg(test)]
mod tests {
    use super::{at_start, judges, refused_once, HOW};
    use karo_hooks::protocol::{Answer, Event};
    use serde_json::json;

    fn refuse(t: &str) -> Answer {
        Answer::Refuse(t.to_owned())
    }

    // Catches a line of the list that the page it is taken from no longer says, and a list grown past what is read.
    // Asserts GM_ESCALATIONS_FILTERED.question_filtered.
    #[test]
    fn every_line_is_the_instructions_own() {
        let page = include_str!("../../../../../../docs/instructions/main-session.md");
        let flat = page.split_whitespace().collect::<Vec<_>>().join(" ");
        let lines: Vec<&str> = HOW.lines().skip(1).collect();
        assert_eq!(lines.len(), 5);
        for line in lines {
            assert!(flat.contains(line), "{line}");
        }
    }

    // Catches a message refused twice at one Stop, the list said twice, and one told after a refusal that is not of the message.
    // Asserts GM_ESCALATIONS_FILTERED.question_filtered.
    #[test]
    fn one_stop_refuses_once_with_the_list_at_the_end() {
        let two = vec![
            refuse("READY FOR THE GM: a"),
            Answer::Show("s".to_owned()),
            refuse("PROMISED FOR LATER, NOT OWED: b"),
        ];
        assert!(judges(&two));
        let got = refused_once(true, two);
        let whole = format!("READY FOR THE GM: a\n\nPROMISED FOR LATER, NOT OWED: b\n\n{HOW}");
        assert_eq!(got, [Answer::Refuse(whole), Answer::Show("s".to_owned())]);
        let tree = vec![refuse("FILINGS NOT FILED: c")];
        assert!(!judges(&tree));
        assert_eq!(refused_once(false, tree), [refuse("FILINGS NOT FILED: c")]);
        assert_eq!(refused_once(true, Vec::new()), []);
    }

    // Catches a session whose conversation was summarized left without the list, and one told it with its page still at hand.
    // Asserts GM_ESCALATIONS_FILTERED.question_filtered.
    #[test]
    fn the_list_is_said_after_a_summary_alone() {
        let start = |source: &str, agent: &str| {
            at_start(&Event {
                name: "SessionStart".to_owned(),
                input: json!({"source": source, "agent_id": agent}),
            })
        };
        assert_eq!(start("compact", ""), [Answer::Print(HOW.to_owned())]);
        assert_eq!(start("startup", ""), []);
        assert_eq!(start("compact", "a1"), []);
    }
}

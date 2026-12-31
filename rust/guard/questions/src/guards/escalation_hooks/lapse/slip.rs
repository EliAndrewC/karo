// The words by which a message owns a slip of the session's or tells that a thing it had called done was not. They alone send a message of a
// turn the GM did not start to the model for its lapses, which rules on it as on any other: they choose what is read, never what is held.

use karo_text::regex::Lazy;

use super::super::{matches_any, re, words};

// A word or two of each branch of [`SLIP`].
const WORDS: [&str; 24] = [
    "correction",
    "nothing",
    "effect",
    "never",
    "actually",
    "should",
    "i was",
    "mistake",
    "fault",
    "error",
    "slip",
    "oversight",
    "lapse",
    "my part",
    "missed",
    "forgot",
    "overlooked",
    "lost",
    "check",
    "notice",
    " but",
    "early",
    "when",
    "wrong",
];

// A line each: a correction of what was told; a command that did nothing; what the session should have done; a fault it calls its own; what
// it forgot or missed; `I said it was being filed, but ...`; what it said too early or got wrong.
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_not_repeated
static SLIP: Lazy = Lazy::new(
    |t| words::said(t, &WORDS),
    || {
        re(&[
            r"(?i)\b(?:one|a|small|my)\s+correction\b|\bcorrections?\s*(?::|(?:to|on|for)\s+(?:what|the|my|a)\b)",
            r"\b(?:did|tested)\s+nothing\b|\bno\s+effect\b|\bnever\s+(?:went\s+through|took\s+effect|started|ran)\b|\b(?:was|were|has|had|did)n['’]t\s+actually\b",
            r"\bI\s+should(?:\s+have|['’]ve|n['’]t\s+have)\b|\bI\s+was\s+(?:wrong|too\s+(?:slow|late))\b",
            r"\bmy\s+(?:own\s+)?(?:mistake|fault|error|slip|oversight|lapse)\b|\bmistake\s+(?:of\s+mine|in\s+my)\b|\bI(?:\s+also)?\s+made\s+a\s+mistake\b|\bon\s+my\s+part\b",
            r"\bI(?:['’]d|\s+had|\s+also)?\s+(?:missed|forgot(?:ten)?|overlooked|lost\s+track|never\s+checked|(?:did|had)n['’]t\s+(?:check(?:ed)?|noticed?))\b",
            r"\bI(?:['’]d|\s+had)?\s+(?:said|told\s+you)\b[^.!?\n]{0,150}\bbut\b",
            r"\bI\s+said\s+too\s+early\b|\bwhen\s+I\s+told\s+you\b|\bI\s+(?:also\s+)?got\s+(?:something|that|this|it)\s+wrong\b",
        ]
        .join("|"))
    },
);

// Whether `message` holds such words.
pub(super) fn owned(message: &str) -> bool {
    matches_any(&SLIP, message)
}

#[cfg(test)]
mod tests {
    use super::super::super::builds::matched;
    use super::{owned, SLIP};

    // Catches a form of owning a slip that no longer sends its message to the model, the message of 2026-12-31 the GM asked about among them.
    // Asserts GM_ESCALATIONS_FILTERED.lapse_not_repeated.
    #[test]
    fn each_way_of_owning_a_slip_is_seen() {
        matched(
            &SLIP,
            &[
                "One correction to what I said about the coverage fixes: S3400 has not started.",
                "**Correction:** it isn't filed yet.",
                "The command I used only works while the queue is paused, so it did nothing.",
                "My earlier filing of that fault never went through.",
                "It wasn’t actually moved up.",
                "I should have told you then.",
                "I was too slow.",
                "It hadn't started, because of a mistake in my script.",
                "That was my own fault.",
                "Too late on my part.",
                "A builder took it, because I'd forgotten to hold it.",
                "I hadn't noticed.",
                "I said the fix was being filed, but that attempt stopped.",
                "I said too early that it was on your list.",
                "When I told you it was filed, the filing was still running.",
                "I also got something wrong earlier.",
            ],
        );
    }

    // Catches the words growing until every message of such a turn is read, which 526 T81 found not worth its wrong holds.
    // Asserts GM_ESCALATIONS_FILTERED.lapse_not_repeated.
    #[test]
    fn a_plain_report_owns_none() {
        for plain in [
            "The batch landed, and the next one is being tested.",
            "Four tasks are done. Nothing is waiting on you.",
            "One of them needed a fix, so I'm filing it now.",
            "I said it would land by noon. It did, but slowly.",
            "The builder should have read the log first.",
        ] {
            assert!(!owned(plain), "{plain}");
        }
    }
}

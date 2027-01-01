// A flagged sentence that points back to what was said before ("still open from my last message", "as we discussed") is ruled on with the
// session's earlier messages to the GM at hand (S3596). The reads before it are given the message alone, and on 2026-12-31T23:17Z they held a
// question whose reason, a rule by its name, stood in the message eight minutes before.
//
// Only such a sentence is asked about, by its words ([`points_back`]), so the measured reads stand as they were
// (`docs/process/GM_ESCALATIONS_FILTERED/measurements/2027-01-01/s3596-firings/`).

use karo_base::state::field;
use karo_text::regex::Lazy;
use serde_json::Value;

use super::super::{backward, matches_any, re};
use super::{shown, text_of, Reader, FAILED, SMALL};

const EARLIER: &str = include_str!("earlier.txt");

// How many of the session's messages before this one the read is given, and how many characters of them in all.
// PROCESS: GUESS
const MESSAGES: usize = 12;
// PROCESS: GUESS
const CHARS: usize = 40_000;

static BACK: Lazy = Lazy::new(
    |_| true,
    || {
        re(
            r"(?i)\bas (we|I|you)(['’]ve)? (already )?(discussed|said|told|agreed|asked|covered|explained|mentioned)\b|\bmy (last|earlier|previous) (message|question)\b|\bstill (open|waiting on you)\b|\bI (said|told you|mentioned|asked)\b",
        )
    },
);

// Whether `sentence` points back to an earlier message.
pub(super) fn points_back(sentence: &str) -> bool {
    matches_any(&BACK, sentence)
}

// The session's messages that ended a turn before `said`, oldest first, as far as [`MESSAGES`] and [`CHARS`] reach.
fn before(transcript: &str, said: &str) -> Vec<String> {
    let (mut found, mut room) = (Vec::new(), CHARS);
    let _ = backward(transcript, &mut |rec| {
        let stop = rec.pointer("/message/stop_reason").and_then(Value::as_str);
        let text = rec.pointer("/message/content").map(text_of);
        let text = shown(&text.unwrap_or_default());
        if stop == Some("end_turn") && !text.is_empty() && !said.contains(&text) {
            let size = text.chars().count();
            if size > room {
                return true;
            }
            room -= size;
            found.push(text);
        }
        found.len() == MESSAGES
    });
    found.reverse();
    found
}

// Whether the messages before `said` already give what the flag on `sentence`, of the first read's list `kind`, says is missing; an Err
// where the read failed.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_mended
pub(super) fn answered(
    (transcript, said): (&str, &str),
    (kind, sentence): (&str, &str),
    read: Reader,
) -> Result<bool, &'static str> {
    let before = before(transcript, said);
    if before.is_empty() {
        return Ok(false);
    }
    let about = format!(
        "THE EARLIER MESSAGES:\n{}\n\nTHE MESSAGE:\n{}\n\nTHE FLAG: {kind}\nTHE SENTENCE:\n{sentence}",
        before.join("\n\n-----\n\n"),
        shown(said)
    );
    let ruled = read(SMALL, EARLIER, &about).ok_or(FAILED)?;
    Ok(field(&ruled, "verdict") == "PASS")
}

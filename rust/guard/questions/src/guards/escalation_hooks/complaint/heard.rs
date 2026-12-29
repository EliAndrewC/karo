// The GM's words read for a complaint, beside the read for a correction (`miss.rs`). The prompt, `complained.txt`, and its model are the measured ones, so a change is measured again the same way
// (`docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-26T06-00-00Z/`).

use std::path::Path;

use karo_base::state::field;
use serde_json::json;

use super::super::lapse::{Reader, FAILED, LARGE};
use super::super::miss::tail;
use super::super::owed::rows;
use super::{file, moment, raise, UNWRITTEN};

const COMPLAINED: &str = include_str!("complained.txt");

// How much of what the session wrote, and of what the GM wrote back, the read is given, in characters from the end.
// PROCESS: GUESS
const READ_CHARS: usize = 3_000;

// How much of a message is kept where the read's words are not in it, in characters.
// PROCESS: GUESS
const KEPT_CHARS: usize = 300;

// The message of `gm` that holds `words`, its time and them; where none does, the last one and its own first words, since the read is given
// the complaints on record too and may copy from those.
fn own(gm: &[(String, String)], words: &str) -> Option<(String, String)> {
    let held = gm.iter().rev().find(|(_, said)| moment::holds(said, words));
    let its_own = |(utc, said): &(String, String)| {
        let said = said.trim().chars().take(KEPT_CHARS).collect();
        (utc.clone(), said)
    };
    held.map(|(utc, _)| (utc.clone(), words.to_owned()))
        .or_else(|| gm.last().map(its_own))
}

// Reads what the GM wrote back to `before`, `gm` each message's time and words, and opens a row, or raises one again, where two reads agree that it complains.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(crate) fn heard(
    clone: &Path,
    gm: &[(String, String)],
    before: &str,
    read: Reader,
) -> Result<(), &'static str> {
    let known: Vec<String> = (1..)
        .zip(&rows(&file(clone)))
        .map(|(id, r): (usize, _)| format!("#{id} \"{}\"", field(r, "words")))
        .collect();
    let known = if known.is_empty() {
        "none".to_owned()
    } else {
        known.join("\n")
    };
    let wrote: Vec<&str> = gm.iter().map(|(_, said)| said.as_str()).collect();
    let given = format!(
        "THE COMPLAINTS ON RECORD:\n{known}\n\nTHE SESSION WROTE:\n{}\n\nTHE GM WROTE:\n{}",
        tail(before, READ_CHARS),
        tail(&wrote.join("\n"), READ_CHARS)
    );
    let ask = || read(LARGE, COMPLAINED, &given).ok_or(FAILED);
    let first = ask()?;
    let holds = |said| field(said, "verdict") == "HOLD";
    if !holds(&first) || !holds(&ask()?) {
        return Ok(());
    }
    let mut new = json!({"words": field(&first, "words"), "gone": field(&first, "gone"), "called": field(&first, "called")});
    if ["words", "gone", "called"]
        .iter()
        .any(|k| field(&new, k).trim().is_empty())
    {
        return Err(FAILED);
    }
    let (utc, words) = own(gm, field(&new, "words")).ok_or(FAILED)?;
    new["utc"] = json!(utc);
    new["words"] = json!(words);
    let same = field(&first, "same").trim_start_matches('#').parse().ok();
    raise(clone, same, &new).map(|_| ()).map_err(|_| UNWRITTEN)
}

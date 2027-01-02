// What the GM was shown of a turn they did not start. Since 2026-12-28 (S2284) that is everything the session writes. From 2026-12-25 to then
// (S1588) a display hook held back each message that no mark opened, so a transcript of those days is read with the marks and the words
// below, or its counts would call a text shown that was not.
//
// Beside it, the session's verdict on a hook's wake, and what waits for the GM's next prompt: the ended day's figure, and lines to tell them.

use std::path::{Path, PathBuf};

// What a message opened with that was shown, in the days when the others were held.
const MARKS: [&str; 4] = ["ANSWER:", "CHANGED:", "FAULT:", "QUESTION:"];

// The words of the prompt's line, in those days, by which a transcript shows that the turn's texts were held.
pub const HELD_WORDS: &str = "nothing you write in it is shown to them";

// How a check speaks, in its first line, of a message the session has sent already: every text that wakes the session about one says the first
// (the tests of `lapse.rs` and `setting.rs` hold them to it), and a Stop held says the second. `make messages-held` knows by them a hook's quiet
// words about a message (S2926), and a wake that speaks of one under an opening of [`ABOUT_NO_MESSAGE`].
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub const OF_A_MESSAGE: [&str; 2] = ["your last message", "your final message"];

// The names that a Stop's refusal opens with where it judges the message's own words, and those that the later wakes on a message open with (the tests of
// `lapse.rs` and `setting.rs` hold them to it). The Stop goes by the first, and `make messages-held` knows by both a check given to the watchdog (S3700).
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub const STOP_RULES: [&str; 5] = [
    "FINDINGS UNFILTERED",
    "QUESTIONS WAIT ON THE GM",
    "READY FOR THE GM",
    "PROMISED FOR LATER, NOT OWED",
    "WORK SAID TO BE UNDER WAY",
];
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub const WAKE_RULES: [&str; 5] = [
    "QUESTION WITHOUT ITS REASON",
    "PROMISE WITH NOTHING TO HOLD IT",
    "NO FIX NAMED",
    "IT CAN HAPPEN AGAIN",
    "SETTING'S PAGE UNREAD",
];

// How a wake opens that is known to be about no message, and why it is: `make messages-held` counts every other one as fired at a message, so that a
// check moved to a wake, or worded anew, still counts (S3079). One is added here with its reason, never to bring that figure down.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub const ABOUT_NO_MESSAGE: [&str; 5] = [
    // what a helper found out for the GM
    "watchdog: news for the GM:",
    // the state of the lane, its trees and the owed list
    "watchdog:",
    // the watchdog itself has stopped
    "watchdog-guard:",
    // the laptop's memory, from a hook of the GM's own
    "Memory watch (automatic notice",
    // what others wrote on GitHub, from a hook of the GM's own
    "Issue watch - new activity",
];

// The opening of [`ABOUT_NO_MESSAGE`] that a wake saying `said` has; none where it has none, or speaks of a message on any line.
#[must_use]
pub fn about_no_message(said: &str) -> Option<&'static str> {
    let speaks = OF_A_MESSAGE.iter().any(|m| said.contains(m));
    let mut listed = ABOUT_NO_MESSAGE.into_iter();
    listed.find(|o| !speaks && said.trim_start().starts_with(o))
}

// How the session's one line on a wake opens: whether it was needed.
// PROCESS: GM_ESCALATIONS_FILTERED.wake_said
pub const VERDICTS: [&str; 2] = ["NEEDED:", "NOT NEEDED:"];

// How many characters of a verdict are asked for and counted.
// PROCESS: GUESS
pub const VERDICT_CUT: usize = 120;

// The verdict on a wake that `text` opens with, its first line alone and cut to [`VERDICT_CUT`]; none where it opens with none.
#[must_use]
pub fn verdict(text: &str) -> Option<String> {
    judges(text.trim_start().lines().next()?)
}

// The verdict that `text` gives on whichever line, the first of them.
// PROCESS: GM_ESCALATIONS_FILTERED.wake_said
#[must_use]
pub fn verdict_within(text: &str) -> Option<String> {
    text.lines().find_map(judges)
}

// `line` as a verdict, cut; none where it is none.
fn judges(line: &str) -> Option<String> {
    let line = line.trim_start().replace("**", "");
    VERDICTS
        .iter()
        .any(|v| line.starts_with(v))
        .then(|| line.trim_end().chars().take(VERDICT_CUT).collect())
}

// Whether `text` opens with a mark, bold or not.
#[must_use]
pub fn marked(text: &str) -> bool {
    let said = text.trim_start();
    let said = said.strip_prefix("**").unwrap_or(said);
    MARKS.iter().any(|m| said.starts_with(m))
}

// The figure of the day that ended, kept until the GM's next prompt.
fn day_file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join("turns-day.txt")
}

// Keeps `line`, the figure of the day that ended.
pub fn day_ended(common: &Path, line: &str) {
    let _ = std::fs::write(day_file(common), line);
}

// The figure kept, once.
#[must_use]
pub fn day_said(common: &Path) -> Option<String> {
    let said = std::fs::read_to_string(day_file(common)).ok()?;
    let _ = std::fs::remove_file(day_file(common));
    Some(said.trim().to_owned()).filter(|s| !s.is_empty())
}

// The lines to tell the GM in the next answer to them, which wake nobody.
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked
fn told_file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join("gm-next.txt")
}

// Keeps `line` for the next answer to the GM, beside those that wait.
pub fn to_tell(common: &Path, line: &str) {
    let mut all = std::fs::read_to_string(told_file(common)).unwrap_or_default();
    all.push_str(line);
    all.push('\n');
    let _ = std::fs::write(told_file(common), all);
}

// The lines that wait, once.
#[must_use]
pub fn told_next(common: &Path) -> Option<String> {
    let said = std::fs::read_to_string(told_file(common)).ok()?;
    let _ = std::fs::remove_file(told_file(common));
    let said = said.trim();
    (!said.is_empty())
        .then(|| format!("Tell the GM in this answer, each in a line of plain words:\n{said}"))
}

#[cfg(test)]
mod tests;

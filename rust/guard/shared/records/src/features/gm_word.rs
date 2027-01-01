// A WAIT FOR A WORD OF THE GM'S (S2750), as a builder's stop or its task's title tells it. No named task, time or bound ends such a wait, nor
// just any change of the task's text: S2561's hold ended 5.5 minutes on as the task it also named closed, and S2588's with its bound, the GM
// having said nothing, and a builder was then free to be started on each. The queue and the look at finished tasks both ask here.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`

// What opens the line of a task's file that lets it start, the GM having said their word.
pub const MAY_START: &str = "MAY START";

// How a builder's report says it. The GM named in other ways - on their word, their file - is no wait for them to speak.
const SAID: [&str; 5] = [
    "the gm has not ",
    "needs the gm's ",
    "waits for the gm",
    "once the gm says",
    "until the gm says",
];

// How a title opens where the task waits so; the last also as a sentence within it. Quoted inside a title, as a task about such waits
// quotes one, it says nothing of that task.
const TITLED: [&str; 3] = ["once the gm ", "held until the gm ", "not before the gm "];

// Whether a builder's reason `why` says so.
#[must_use]
pub fn said(why: &str) -> bool {
    let why = why.to_lowercase();
    SAID.iter().any(|s| why.contains(s))
}

// Whether the task titled `title`, whose builder stopped for `why`, waits for a word of the GM's that its file's `text` does not yet tell.
#[must_use]
pub fn awaited(why: &str, title: &str, text: &str) -> bool {
    let title = title.to_lowercase();
    let titled =
        TITLED.iter().any(|s| title.starts_with(s)) || title.contains(". not before the gm ");
    (said(why) || titled) && !text.lines().any(|l| l.starts_with(MAY_START))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches the reports and titles of 2026-12-28 read as no wait for the GM, one that only names them or quotes such a title read as one,
    // and a wait told on past the line that lets the task start.
    // Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
    #[test]
    fn a_wait_for_the_gm_s_word_is_told_by_the_report_or_the_title() {
        for why in [
            "the GM has not said that one in five may be judged, which its title makes the condition",
            "its first step needs the GM's yes, which no record shows",
        ] {
            assert!(awaited(why, "a task", ""), "{why}");
        }
        for title in [
            "once the GM says so, and not before: x",
            "held until the GM asks: x",
            "the page comes in. Not before the GM has settled the look",
        ] {
            assert!(awaited("", title, ""), "{title}");
            assert!(!awaited("", title, "a\nMAY START, 2026-12-28\n"), "{title}");
        }
        assert!(!awaited(
            "superseded - deleted on the GM's word",
            "a task titled 'once the GM says so, and not before'",
            ""
        ));
    }
}

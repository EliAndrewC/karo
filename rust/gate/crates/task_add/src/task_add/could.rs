// What a text must hold before a filing's dear patterns are built for it: their `karo_text::regex::Lazy`'s first question. Each is a
// condition that every match meets and may let through more, since the pattern then decides; one that kept back a match would leave its question
// unasked. A filing is a process of its own, and read seven such patterns for a title that could hold no match of them.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten

// The words of `TRIVIAL`'s pattern (`trivial.rs`), each up to where its forms part.
pub(super) const TRIVIAL: &[&str] = &[
    "typo",
    "wording",
    "clippy",
    "doc",
    "must_use",
    "rustfmt",
    "lint red",
    "at every build",
    "usage ",
    "(prose, ",
];

// Does `text` hold one of `words`, themselves in small letters, in any case?
pub(super) fn holds(text: &str, words: &[&str]) -> bool {
    let text = text.to_lowercase();
    words.iter().any(|w| text.contains(w))
}

// Does `text` hold a digit with `next` true of what follows it?
fn digit_then(text: &str, next: impl Fn(&str) -> bool) -> bool {
    let after = |(at, c): (usize, char)| c.is_numeric() && next(&text[at + c.len_utf8()..]);
    text.char_indices().any(after)
}

// A figure of minutes or hours: `saving.rs`.
pub(super) fn holds_a_time(text: &str) -> bool {
    digit_then(text, |_| true)
        && (holds(text, &["min", "hour"])
            || digit_then(text, |rest| {
                rest.starts_with(" h") || rest.starts_with(" H")
            }))
}

// The words of time, processor time or memory: `speed_up.rs`.
pub(super) fn speaks_of_time(text: &str) -> bool {
    let words = [
        "second",
        "minute",
        "slow",
        "fast",
        "processor",
        "memory",
        "mb",
        "gb",
    ];
    let unit = |rest: &str| {
        rest.strip_prefix(' ')
            .is_some_and(|unit| unit.starts_with(['m', 'M', 's', 'S']))
    };
    holds(text, &words) || digit_then(text, unit)
}

// The words of what a model reads, and of what one who works waits for: `speed_up.rs`. Of a step and a wait, which many titles speak of, the
// words that stand beside them too.
pub(super) fn speaks_of_reading(text: &str) -> bool {
    let words = [
        "token",
        "context",
        "prompt",
        "for nothing",
        "fewer ",
        "wakes nobody",
    ];
    let steps = ["builder", "step of", "steps of", "step off", "steps off"];
    let waits = [
        "builder",
        "agent",
        "reviewer",
        "session",
        "coordinator",
        "for it",
    ];
    holds(text, &words)
        || holds(text, &["step"]) && holds(text, &steps)
        || holds(text, &["wait"]) && holds(text, &waits)
}

// A task's id, with a word of need or of building: `needs.rs`.
pub(super) fn holds_a_need(text: &str) -> bool {
    let needs = [
        "after",
        "wait for",
        "waits for",
        "wait on",
        "waits on",
        "once",
        "need",
        "the way",
        "depend",
        "use",
        "buil",
        "made",
    ];
    let named = |rest: &str| rest.starts_with(char::is_numeric);
    text.match_indices(['S', 'T'])
        .any(|(at, _)| named(&text[at + 1..]))
        && holds(text, &needs)
}

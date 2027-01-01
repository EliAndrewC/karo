// What a text must hold before a filing builds a pattern for it: `could.rs`.

use karo_text::regex::Lazy;

use super::super::{needs, saving, speed_up, trivial, wide};

// Each pattern with a text for every word by which its condition lets one through.
fn forms() -> [(&'static Lazy, &'static [&'static str]); 7] {
    [
        (
            &speed_up::TIME,
            &[
                "a few Seconds",
                "per second",
                "a minute",
                "the slowest",
                "fast",
                "processors",
                "memory",
                "12MB",
                "3 GB",
                "5 ms",
                "5 s",
                "5 min",
            ],
        ),
        (
            &speed_up::READ,
            &[
                "Tokens",
                "its context",
                "the prompt cache",
                "a builder's step",
                "step of the builder",
                "one step off",
                "the agent waits",
                "waiting for it",
                "the steps off",
                "agents for nothing",
                "fewer turns",
                "wakes nobody",
                "steps of make builder",
                "a step off",
                "reviewers wait",
                "a session waited",
                "the coordinator is waiting",
                "builders wait",
                "it waits for it",
                "builders for nothing",
                "helpers for nothing",
                "a review for nothing",
                "sessions for nothing",
            ],
        ),
        (
            &saving::MINUTES,
            &[
                "531 minutes",
                "5min",
                "2.5 h",
                "2 H",
                "3 hours",
                "7 builders' minutes",
            ],
        ),
        (
            &saving::TOKENS,
            &["2.6 M Tokens", "104 thousand tokens", "0.5% of a week"],
        ),
        (
            &needs::NEEDS,
            &[
                "once S12 lands",
                "needs F534 T9",
                "After T07",
                "waits for T07",
                "wait on S3",
                "wait for S3",
                "waits on S3",
                "builds upon S3",
                "depends on S3",
                "uses S3",
                "the way S3",
                "made from S3",
                "built on F534.T9",
                "after S3 lands",
            ],
        ),
        (
            &trivial::WORDS,
            &[
                "A typo in x",
                "wording of x",
                "clippy",
                "doc_markdown",
                "must_use",
                "rustfmt",
                "lint red",
                "warns at every build",
                "doc comments",
                "doc line",
                "usage line",
                "usage text",
                "x (prose, y)",
            ],
        ),
        (&wide::MODULE, &["a.rs", "a::b", "rust/gate"]),
    ]
}

// Would catch a condition that keeps back what its pattern reads, by which a filing's question goes unasked, and one that every title meets,
// so that each filing and each test of one builds the pattern again.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_pattern_is_built_for_each_form_it_reads_and_for_no_plain_title() {
    for (pattern, read) in forms() {
        for text in read {
            assert!(pattern.is_match(text), "{text}");
        }
        // the last names a task, a step and a wait as most titles do
        for plain in [
            "make ttt prints a SHORT report, 6 bullets, the GM 2026-09-22 11:58 PM ET",
            "T07 goes on where the step has no wait",
        ] {
            assert!(pattern.on(plain).is_none(), "{plain}");
        }
    }
}

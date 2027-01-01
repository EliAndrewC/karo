// What a sentence must hold before a figure's pattern is built for it.

use super::super::{CASE_COUNT, COUNT, MULTIPLE, MULTIPLE_RULE, ODD, THRESHOLD};

// Would catch a condition that keeps back what its pattern reads, by which an unlabeled figure passes unseen, and one that every sentence
// meets, so that each pattern is built for a plan with no figure.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_figure_s_pattern_is_built_for_each_form_it_reads_and_for_no_plain_sentence() {
    for (pattern, read) in [
        (
            &COUNT,
            &[
                "183 lines",
                "Twenty-five failing tests",
                "70k tokens",
                "a Dozen files",
            ][..],
        ),
        (
            &THRESHOLD,
            &["no file OVER 1,000 lines", "at most three pages"],
        ),
        (&CASE_COUNT, &["1,261 cmd and sources Cases"]),
        (&MULTIPLE, &["704x its budget", "1.5× the time"]),
        (&MULTIPLE_RULE, &["Past 2X", "the 2x rule", "3× LEEWAY"]),
        (&ODD, &["20-odd minutes"]),
    ] {
        for text in read {
            assert!(pattern.is_match(text), "{text}");
        }
        for plain in [
            "the next check reads its page",
            "an odd case of extra lines",
        ] {
            assert!(pattern.on(plain).is_none(), "{plain}");
        }
    }
}

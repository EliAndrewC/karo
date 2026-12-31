// Which answers of a further attempt count every case of its trouble.

use super::super::tests::{block, WHOLE};
use super::{counted, is_counted, read, wrong};

fn told(second: &str, third: &str) -> String {
    let mut said = WHOLE;
    (said[1], said[2]) = (second, third);
    let text = block(said);
    wrong(&text, &read(&text)[0]).unwrap_or_default()
}

// Would catch a further attempt passed that mends its one case and says nothing of the rest, or gives counts that do not add up, no search
// or no task for those left; the feature's part of a whole id counted against the forty characters of words before it; and a first attempt,
// an open answer or a whole one refused.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.every_case_counted.
// Asserts FEATURE_NAMED_BY_NUMBER.whole_id_read.
#[test]
fn a_further_attempt_counts_every_case_of_its_trouble() {
    let whole = "a plain bug: `x`. Every case: 12 found by `git grep x`, 9 mended, 3 filed as S7.";
    for good in [
        whole,
        "every case: 2 found by `make x`, 2 mended",
        "every case: 2 found by a reading of `x.rs`,\n   0 mended, 2 filed as F532.T07",
        "other: x. No case left: it was the one caller",
        "not settled: the log is gone",
        // told as open by the check of the six
        "<x>",
        "",
    ] {
        assert_eq!(told("Yes, after S1", good), "", "{good}");
    }
    for bad in [
        "other: it mended one case and left this",
        "every case: 12 found by `git grep x`, 9 mended",
        "every case: 12 found by `git grep x`, 9 mended, 3 filed",
        "every case: 2 found by looking, 2 mended",
        "every case: 0 found by `git grep x`, 0 mended",
        "no case left: <why>",
    ] {
        for second in ["Yes, after S1", "`yes`: S1", "A further attempt after S1"] {
            assert!(told(second, bad).starts_with("3 does not count every case"));
        }
        assert_eq!(told("No: a first attempt, by `make x`", bad), "", "{bad}");
    }
    let after = |words: usize, id: &str| {
        let before = "x".repeat(words - 1);
        counted(&format!(
            "every case: 3 found by `x`, 0 mended, 3 filed as {before} {id}"
        ))
    };
    for id in ["F498.T14", "498 T14", "S7"] {
        assert!(after(40, id) && !after(46, id), "{id}");
    }
    let mut said = WHOLE;
    assert!(!is_counted(&block(said)) && !is_counted("words"));
    said[2] = whole;
    assert!(is_counted(&block(said)));
}

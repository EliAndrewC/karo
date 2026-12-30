// A landing said in words, as `make owe` reads its `WHEN=`.

use super::super::{cli_held, list};
use super::worded;
use crate::guards::escalation_hooks::builds::matched;

// Would catch an item owed on words that nothing reads, so that no landing ever wakes the session for it.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn an_owe_whose_words_name_a_landing_is_refused_with_its_condition() {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new("guard-landed-owe");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    let at = d.canonicalize().unwrap();
    let owe = |when: &str| {
        let args = ["owe", &at.to_string_lossy(), "x", when].map(str::to_owned);
        cli_held(&args, &|| ()).unwrap()
    };
    let r = owe("490 T51 landed");
    assert_eq!(r.code, 2);
    assert!(
        r.stderr.contains("WHEN=\"on-develop:490 T51\""),
        "{}",
        r.stderr
    );
    assert!(list(&at).is_empty());
    for w in [
        "r9's hand-in lands",
        "490 T51's line on develop",
        "T125 lands",
    ] {
        assert_eq!(owe(w).code, 0, "{w}");
    }
}

// Would catch a task given to a feature that is not its own, or named twice in the condition.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_landing_in_words_is_read_as_its_condition() {
    for (when, want) in [
        ("once 490 T51 and T54 land", Some("on-develop:490 T51,T54")),
        ("F490.T54 landed", Some("on-develop:490 T54")),
        (
            "490 T51 landed, and T51 lands again",
            Some("on-develop:490 T51"),
        ),
        ("S2 landed", Some("on-develop:standalone S2")),
        ("T7 and S2 landed", Some("on-develop:standalone S2")),
        ("T125 lands", None),
        ("490 T51's review", None),
    ] {
        assert_eq!(worded(when, false).as_deref(), want, "{when}");
    }
}

// Each branch of each pattern still matches through its word check.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn each_branch_of_a_landing_passes_its_word_check() {
    matched(
        &super::SAID,
        &["490 T51 landed", "F490.T5 lands", "S2 and S3 land"],
    );
    matched(&super::TASK, &["490 T54", "T5"]);
}

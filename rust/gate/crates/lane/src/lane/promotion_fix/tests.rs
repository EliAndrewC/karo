// `make promotion-fix`'s words; the command's own rules are `lane_tier/src/promotion_fix/tests.rs`.

use crate::asks::tests::repo;
use crate::lane::tests::ask;

#[test]
fn the_verb_with_no_words_says_its_usage_and_an_unreadable_knob_is_said() {
    let dir = repo("lane-promotion-fix");
    let r = ask(&["promotion-fix"], dir.path());
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("make promotion-fix MSG="), "{}", r.stderr);
    karo_os::testkit::knobs::write(dir.path(), "not json\n");
    let r = ask(&["promotion-fix"], dir.path());
    assert_eq!(r.code, 1, "{}", r.stderr);
    assert!(r.stderr.starts_with("promotion-fix: "), "{}", r.stderr);
}

#[test]
fn the_tier_s_own_tree_is_never_brought() {
    assert!(super::no_tree("").is_err());
}

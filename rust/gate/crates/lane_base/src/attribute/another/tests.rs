// Which part's red is the whole's, over a real snapshot's own words.

use super::{another, shown, tests_alone};

// A failing test's line, as cargo writes it.
fn panicked(test: &str, file: &str) -> String {
    format!("thread '{test}' panicked at {file}:158:5:\n")
}

fn notes() -> String {
    panicked(
        "carry::tests::notes::itself",
        "gate/crates/land_carry/src/carry/tests/notes.rs",
    )
}

fn stall() -> String {
    panicked(
        "stall_watchdog_hooks::tests::each_mode",
        "guard/run_state/src/guards/stall_watchdog_hooks/tests.rs",
    )
}

fn units(of: &[&str]) -> Vec<String> {
    of.iter().map(|u| (*u).to_owned()).collect()
}

const STALL: &str = "rust/guard/run_state test";
const NOTES: &str = "rust/gate/crates/land_carry test";

// Asserts RED_CHARGED_TO_ITS_CAUSE.cured_red_passed_over.
#[test]
fn a_part_red_in_a_test_the_whole_passes_is_another_red_and_one_that_shares_a_test_is_the_whole_s()
{
    let red = units(&[STALL]);
    let read = |now: &str, of: &[&str]| another((&stall(), &red), now, &|| units(of));
    assert!(read(&notes(), &[NOTES]));
    assert!(!read(&format!("{}{}", notes(), stall()), &[NOTES, STALL]));
    // the same test, its panic in a helper's file
    let helper = panicked(
        "stall_watchdog_hooks::tests::each_mode",
        "guard/base/src/x.rs",
    );
    assert!(!read(&helper, &["rust/guard/base test"]));
    // another test of the same file is another red
    let sibling = stall().replace("each_mode", "one_mode");
    assert!(read(&sibling, &[STALL]));
}

// What the second reading of a case would be, where none is made.
fn unread() -> Vec<String> {
    units(&[NOTES])
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.cured_red_passed_over.
#[test]
fn a_red_no_case_names_on_either_side_is_read_as_the_whole_s() {
    let red = units(&[STALL]);
    let read = |now: &str, of: &[&str]| another((&stall(), &red), now, &|| units(of));
    // the part: nothing named, or a crate with no failing test beside the one named (it did not build)
    assert!(!read("make: *** Error 1\n", &[]));
    assert!(!read(&notes(), &[NOTES, STALL]));
    // the whole: nothing named, or a unit no case names
    let none = |whole: &str, red: &[&str]| another((whole, &units(red)), &notes(), &unread);
    assert_eq!(unread().len(), 1);
    assert!(!none("make: *** Error 1\n", &[STALL]));
    assert!(!none(&stall(), &[STALL, "rust/guard/session test"]));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.cured_red_passed_over.
#[test]
fn a_suite_s_or_a_check_s_case_is_matched_by_its_unit() {
    let suite = |guard: &str, case: &str| format!("HOOK TESTS FAILED: {guard}\n  FAIL  {case}\n");
    let red = units(&["hooks a-hooks.sh"]);
    let whole = suite("a-hooks.sh", "case 1");
    let read = |now: &str, of: &str| another((&whole, &red), now, &|| units(&[of]));
    assert!(!read(&suite("a-hooks.sh", "case 2"), "hooks a-hooks.sh"));
    assert!(read(&suite("b-hooks.sh", "case 1"), "hooks b-hooks.sh"));
    assert!(read(&notes(), NOTES));
    let finding =
        |line: u32| format!("pipe-race: scripts/a.sh:{line}: x\nhooks-test FAILED: pipe-race\n");
    let of = units(&["scripts/a.sh named by pipe-race"]);
    assert!(!another((&finding(6), &of), &finding(9), &unread));
}

#[test]
fn an_output_of_failing_tests_alone_is_told_from_a_suite_s_and_from_none() {
    assert!(tests_alone(&stall()));
    assert!(!tests_alone(""));
    assert!(!tests_alone(&format!(
        "{}HOOK TESTS FAILED: a-hooks.sh\nFAIL: x\n",
        stall()
    )));
}

// A change is spared only a red the run without it shows: the same test, or a run that names no test. A sibling test's red, or
// another file's in the same crate, leaves the red the change's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_is_there_without_its_changes_where_a_case_of_it_is_shared_or_it_names_none() {
    let sibling = stall().replace("each_mode", "one_mode");
    assert!(shown(&stall(), &format!("{sibling}{}", stall()), STALL));
    assert!(!shown(&stall(), &sibling, STALL));
    let whole = format!("{}{}", stall(), notes());
    assert!(!shown(&whole, &stall(), NOTES));
    assert!(shown(&stall(), "error: could not compile\n", STALL));
    assert!(!shown("error: could not compile\n", &sibling, STALL));
}

// Catches a change of another language's project spared its red since `develop` is red in another test of the same package.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_failed_test_of_any_language_is_told_from_its_sibling() {
    let red = |test: &str| format!("answer: test failed\tshop\t{test}\nanswer: test done 1\n");
    assert!(shown(&red("a"), &red("a"), "shop test"));
    assert!(!shown(&red("a"), &red("b"), "shop test"));
    let broke = "answer: test broke\tshop\nanswer: test done 1\n";
    assert!(shown(&red("a"), broke, "shop test"));
    assert!(tests_alone(&red("a")));
    assert!(!tests_alone(
        "answer: lint failed\tshop\tx\nanswer: lint done 1\n"
    ));
}

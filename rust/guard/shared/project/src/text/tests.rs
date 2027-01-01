use std::path::Path;

use karo_os::tempdir::TempDir;

use super::{filled, in_tests, is_key, pattern, plain, text, IN_TESTS};
use crate::Names;

fn names() -> Names {
    Names::read("[folders]\nbread = \"loaves.old\"\n[branches]\nnext = \"rising\"\n").unwrap()
}

// Catches a name left out or put in the wrong place, and a brace of the text's own taken for a name's.
#[test]
fn a_text_is_given_with_the_projects_names_in_it() {
    for (form, given) in [
        ("{branches.next}", "rising"),
        (
            "refs/{branches.next}:{folders.bread}/",
            "refs/rising:loaves.old/",
        ),
        (r"\d{3} {x} {a.b c} {", r"\d{3} {x} {a.b c} {"),
        ("none", "none"),
    ] {
        assert_eq!(filled(&names(), form, str::to_owned), given);
    }
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
// Catches a missing name given as an empty text, which every path begins with, or as a path from `/`, for which git refuses the whole call.
#[test]
fn a_name_not_given_fits_nothing() {
    let given = filled(&names(), "{folders.cakes}/a.rs", str::to_owned);
    assert_eq!(given, "no-name-given/folders.cakes/a.rs");
    let file = filled(&names(), "{files.absent}", str::to_owned);
    assert_eq!(file, "no-name-given/files.absent");
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
// Catches a project that names no branch, or not each, whose guards would then know none.
#[test]
fn a_branch_not_named_is_the_tools_own() {
    let form =
        "{branches.next} {branches.staging} {branches.develop} {branches.main} {branches.task}";
    let given = filled(&names(), form, str::to_owned);
    assert_eq!(given, "rising staging develop main task");
    let renamed = Names::read("[branches]\nstaging = \"dough\"\n").unwrap();
    assert_eq!(renamed.name("branches.staging"), Some("dough"));
    let none = filled(&names(), "{branches.last}", str::to_owned);
    assert_eq!(none, "no-name-given/branches.last");
}

// Catches a dot in a name that fits any letter.
#[test]
fn a_name_in_a_pattern_stands_for_itself() {
    let given = filled(&names(), r"^{folders.bread}/\d{2}$", plain);
    assert_eq!(given, r"^loaves\.old/\d{2}$");
}

// Catches a call that asks for the wrong writing or gives two texts for one form.
#[test]
fn this_projects_names_are_given_and_kept() {
    assert_eq!(text("{branches.staging}"), "staging");
    assert!(std::ptr::eq(
        text("a {branches.main}"),
        text("a {branches.main}")
    ));
    assert_eq!(
        pattern("^{files.budget-table}"),
        r"^rust/gate/crates/trials/work-budget\.json"
    );
}

// Catches the names of a test's made-up project given to another test, and that project's in place of those the test was written with.
#[test]
fn a_made_up_project_s_names_are_its_test_s_alone() {
    let both = || [text("{folders.guards}/a"), text("{folders.data}/a")];
    let own = both();
    let shops = std::thread::spawn(move || {
        crate::testkit::shop();
        both()
    });
    assert_eq!(own, ["no-name-given/folders.guards/a", "map-data/a"]);
    assert_eq!(shops.join().unwrap(), ["rust/shop/guards/a", "map-data/a"]);
}

#[test]
fn a_key_is_a_table_and_a_name() {
    assert!(is_key("files.budget-table") && is_key("a.b2"));
    for word in ["a", "a.", ".b", "a.B", "a.b.c", "3.a"] {
        assert!(!is_key(word), "{word}");
    }
}

// Catches a test that is given the names of the project its tools stand in, and a command that is given a test's.
#[test]
fn a_test_is_given_the_names_it_was_written_with() {
    let dir = TempDir::new("project-names-tests");
    let package = dir.path().join("oven");
    let own = || Names::read("[folders]\ndata = \"ledgers\"\nshed = \"shed\"\n").unwrap();
    let told = package.clone().into_os_string();
    let given = |cwd: &Path| in_tests(own(), Some(cwd), Some(&told));
    assert_eq!(given(&package), own());
    let theirs = "[folders]\ndata = \"books\"\n[words]\nloaf = \"loaf\"\n";
    std::fs::write(dir.path().join(IN_TESTS), theirs).unwrap();
    let names = given(&package);
    let named = ["folders.data", "folders.shed", "words.loaf", "data"].map(|k| names.name(k));
    assert_eq!(named, [Some("books"), Some("shed"), Some("loaf"), None]);
    assert_eq!(given(dir.path()), own());
    assert_eq!(in_tests(own(), Some(&package), None), own());
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
#[should_panic(expected = "names-in-tests.toml: `a` stands in no table")]
fn a_broken_file_of_the_tests_names_is_said() {
    let dir = TempDir::new("project-names-tests-broken");
    std::fs::write(dir.path().join(IN_TESTS), "a = \"b\"\n").unwrap();
    let told = dir.path().to_path_buf().into_os_string();
    in_tests(Names::default(), Some(dir.path()), Some(&told));
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
// Catches a text that names a thing the project does not have.
#[test]
fn a_name_not_given_is_told_apart() {
    assert!(super::gives("folders.data"));
    assert!(!super::gives("folders.nowhere"));
}

mod built_in;
mod shell;

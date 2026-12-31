// Code that a run of the tests would pass over refuses the run (`untested.rs`).

use super::changed::based;
use super::{answer, calls, fakes, scratch, world_with};
use crate::rustc::World;
use karo_gate_core::ci::fixtures::{git, put};
use karo_project::answer::read;
use karo_project::{build::FILE, testkit::BUILD};

// Catches a change in a language that no setting knows passed at promotion as nothing to test, as F532.T13 found of Python's.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_changed_file_of_an_unknown_kind_or_in_no_package_refuses_the_run() {
    let (root, world) = based("untested");
    let said = || answer(&world, "test", &[], false);
    put(&root, "tools/till.py", "x = 1\n");
    let done = said();
    assert_eq!(done.code, 1, "{}", done.stdout);
    let why = "refused - tools/till.py is of a kind";
    assert!(done.stderr.contains(why), "{}", done.stderr);
    assert!(calls(&world).is_empty(), "nothing is run first");
    assert_eq!(read(&done.stdout), None, "a refusal is no answer");
    // known as code, in no package that cargo builds
    let snakes = BUILD.replace("[\".rs\"]", "[\".rs\", \".py\"]");
    put(&root, FILE, &snakes);
    let done = said();
    let why = "tools/till.py is code by [kinds]";
    assert!(done.stderr.contains(why), "{}", done.stderr);
    // nor does a package of cargo's test it for standing there
    put(&root, "rust/a/src/till.py", "x = 1\n");
    std::fs::remove_file(root.join("tools/till.py")).unwrap();
    let done = said();
    let why = "rust/a/src/till.py is code by [kinds]";
    assert!(done.stderr.contains(why), "{}", done.stderr);
    // known as none: the run goes on
    put(&root, FILE, &BUILD.replace("\".md\"", "\".md\", \".py\""));
    let done = said();
    assert_eq!(done.code, 0, "{}", done.stderr);
    // another check than the tests asks nothing of it
    std::fs::remove_file(root.join(FILE)).unwrap();
    assert_eq!(answer(&world, "dead", &[], false).code, 0);
}

// Catches a project that holds no crate, code and all, passed with "nothing to test"; and one of documents alone refused.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_project_of_another_language_is_never_nothing_to_test() {
    let root = scratch("rustc-snakes");
    fakes::bare(&root);
    git(&root, &["init", "-q"]);
    let world = world_with(&root, "exit 0");
    put(&root, "README.md", "a shop\n");
    git(&root, &["add", "-A"]);
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    put(&root, "shop/till.py", "x = 1\n");
    put(&root, "shop/Cargo.toml", "[package]\n");
    let snakes = BUILD.replace(".rs", ".py");
    put(&root, FILE, &snakes);
    git(&root, &["add", "-A"]);
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 1, "{}", done.stdout);
    assert!(
        done.stderr.contains("shop/till.py is code"),
        "{}",
        done.stderr
    );
    // and by its own words where it is asked what changed since a revision that has no merge base
    let world = world.map(|w| World {
        own: Some("none".to_owned()),
        ..w
    });
    assert!(answer(&world, "test", &[], false)
        .stdout
        .contains("nothing to test"));
}

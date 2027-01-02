// A held tree's coverage runs: what one red run tells, and what the next is answered with.

use std::path::Path;

use super::super::super::cover::part::{built, parted};
use super::super::super::cover::tries::{begin, files_of, passed};
use super::super::super::own_writes::STATE;
use super::super::fakes::{self, lcov_cargo, world_of};
use super::super::{answer, calls, two_crates, World};
use karo_project::answer::End;

const FAILS: &str =
    "---- tests::one stdout ----\nthread 'tests::one' panicked at a/src/tests.rs:3:5:\n";

fn held(root: &Path) {
    let held = serde_json::json!({"trees": [{"tree": root, "feature": "538-x", "tasks": ["T27"], "since": "s"}]});
    fakes::held(root);
    std::fs::write(
        root.join(".git").join(karo_text::builder_pool::FILE),
        held.to_string(),
    )
    .unwrap();
}

fn builds(world: &World) -> usize {
    calls(world)
        .iter()
        .filter(|c| c.starts_with("test --no-run"))
        .count()
}

// A held tree over crate `a` with a test file, whose coverage run fails one test of it and leaves line 7 unreached.
fn failing_world() -> (
    karo_os::tempdir::TempDir,
    karo_os::tempdir::Held<World>,
    std::path::PathBuf,
) {
    let (root, a, _) = two_crates();
    held(&root);
    let src = a.with_file_name("src");
    std::fs::write(src.join("tests.rs"), "").unwrap();
    let world = world_of(&root, lcov_cargo);
    std::fs::write(world.target.join("failtest"), FAILS).unwrap();
    let missed = format!(
        "SF:{}\nDA:7,0\nend_of_record\n",
        src.join("lib.rs").display()
    );
    std::fs::write(world.target.join("lcov"), missed).unwrap();
    (root, world, a)
}

fn cover(world: &World) -> crate::Reply {
    answer(world, "cover", &["rust/a".to_owned()], false)
}

const LINE: &str = "make rust-test CRATE=rust/a ONLY=\"tests::one\"";

// One reply holds the failing test, its words and the lines; a repeat with nothing but that test's file changed builds nothing and
// names the `rust-test` line, which an escape passes. It would catch a repeat run that can tell nothing new.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_repeat_run_with_the_same_failing_tests_is_answered_with_their_test_line() {
    let (root, mut world, a) = failing_world();
    // the file a stand-in's run keeps its output by (`last-run.sh`): left empty by a refusal, so that no later ask is answered with it
    let state = root.join("state");
    world.root = karo_text::env::Rooted::with(&*root, &[(STATE, state.to_str().unwrap())]);
    let first = cover(&world).stderr;
    assert!(first.contains("---- tests::one stdout ----"), "{first}");
    assert!(
        first.contains("lib.rs - lines not reached in a run with failing tests: 7\n"),
        "{first}"
    );
    assert!(!first.contains("lines no test reaches: 7"), "{first}");
    assert!(first.contains(LINE), "{first}");

    std::fs::write(a.with_file_name("src").join("tests.rs"), "// mended\n").unwrap();
    let was = builds(&world);
    std::fs::write(&state, "the code").unwrap();
    let again = cover(&world);
    assert_eq!(std::fs::read_to_string(&state).unwrap(), "");
    assert_eq!((again.code, builds(&world)), (1, was), "{}", again.stderr);
    assert!(
        again.stderr.contains("cover not run") && again.stderr.contains(LINE),
        "{}",
        again.stderr
    );
    assert!(matches!(
        begin(&world, std::slice::from_ref(&a), "a reason"),
        Ok(true)
    ));
}

// A changed source or a passed test lets the run go, the third run is counted and each is logged. It would catch a held run that
// nothing frees.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_held_run_is_freed_by_a_changed_source_or_a_passed_test_and_the_third_is_counted() {
    let (root, mut world, a) = failing_world();
    let src = a.with_file_name("src");
    cover(&world);
    std::fs::write(src.join("lib.rs"), "// changed\n").unwrap();
    assert!(!cover(&world).stderr.contains("cover not run"));
    std::fs::write(src.join("lib.rs"), "// changed again\n").unwrap();
    let third = cover(&world).stderr;
    assert!(third.contains("of this task over these crates"), "{third}");

    let dir = "rust/a".to_owned();
    passed(&world, &[(dir.clone(), End::NotRun)]);
    assert!(cover(&world).stderr.contains("cover not run"));
    // the named tests' own green run ends as a part, and frees the run; one of other names does not
    world.only = vec!["tests::other".to_owned()];
    passed(&world, &[(dir.clone(), End::Part)]);
    assert!(cover(&world).stderr.contains("cover not run"));
    world.only = vec!["tests::one".to_owned()];
    passed(&world, &[(dir, End::Part)]);
    assert!(matches!(
        begin(&world, std::slice::from_ref(&a), ""),
        Ok(false)
    ));
    let log = std::fs::read_to_string(root.join(".git/karo-events/cover-runs.jsonl")).unwrap();
    assert!(log.contains("\"task\":\"538-x T27\""), "{log}");
    assert!(log.contains("\"refused\":true"), "{log}");
    // a test in a module with no file of its own stands in the nearest file above it
    assert!(files_of(&root, "rust/a", "gone::one").is_empty());
}

// A long failing test's output is shown by its first and last lines, and a failed build's by every error with no warning.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_long_failure_is_bounded_and_a_build_s_warnings_left_out() {
    let (root, a, _) = two_crates();
    let world = world_of(&root, lcov_cargo);
    let long: String = (0..80).map(|n| format!("value {n}\n")).collect();
    std::fs::write(
        world.target.join("failtest"),
        format!("---- x::one stdout ----\n{long}"),
    )
    .unwrap();
    let said = super::super::check(&world, "cover", &a, false).stderr;
    assert!(
        said.contains("value 0\n") && said.contains("value 79\n"),
        "{said}"
    );
    assert!(
        said.contains("lines left out") && !said.contains("value 40\n"),
        "{said}"
    );

    let broke = world_of(&root, |c| {
        if c.words[1] == "--no-run" {
            return super::super::fakes::errs(
                1,
                "warning: unused\n  --> a.rs\n\nerror[E1]: one\n\nerror[E2]: two\n",
            );
        }
        super::super::fakes::says(0, "")
    });
    let said = super::super::check(&broke, "cover", &a, false).stderr;
    assert!(
        said.contains("error[E1]: one")
            && said.contains("error[E2]: two")
            && !said.contains("unused"),
        "{said}"
    );
}

// A run over one of the crates a run took, its failing tests still not passed, is held as the same run is.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_narrower_repeat_is_held_too() {
    let (_root, world, a) = failing_world();
    let both = ["rust/a".to_owned(), "rust/b".to_owned()];
    answer(&world, "cover", &both, false);
    let narrow = cover(&world);
    assert!(narrow.stderr.contains("cover not run"), "{}", narrow.stderr);
    assert!(begin(&world, std::slice::from_ref(&a), "").is_err());
    // the words given let it go
    karo_text::env::set("COVER_OK", "a reason");
    let log = world.root.join("guard-log");
    karo_text::env::set("GUARD_LOG_DIR", &log.display().to_string());
    let passed = cover(&world);
    // the escape taken is on record, with its reason
    // Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
    let kept = std::fs::read_dir(&log)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let kept = std::fs::read_to_string(kept).unwrap();
    assert!(
        kept.contains("cover-ok") && kept.contains("a reason"),
        "{kept}"
    );
    assert!(
        !passed.stderr.contains("cover not run"),
        "{}",
        passed.stderr
    );
}

// Where a coverage run of this hold took the crate, its named tests run on a build in the coverage folder and free the next coverage
// run; before one, and for a whole run, the ordinary folder is built. It would catch a second set of builds for a failing test.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
// SLOW: it goes through a whole coverage run and two test runs over files, the one way that shows where each was built.
#[test]
fn a_coverage_task_s_named_tests_run_in_the_coverage_folder() {
    let (_root, mut world, a) = failing_world();
    let served =
        |world: &World, cmd: &str| !parted(world, cmd, std::slice::from_ref(&a)).0.is_empty();
    let named = ["rust/a".to_owned()];
    let lib = a.with_file_name("src").join("lib.rs");
    std::fs::write(lib, "#[cfg(test)]\nmod tests;\n").unwrap();
    world.make = "rust-test".to_owned();
    world.only = vec!["tests::one".to_owned()];
    assert!(!served(&world, "test"));
    world.only.clear();
    cover(&world);
    assert!(!served(&world, "test") && !served(&world, "cover"));
    world.only = vec!["tests::one".to_owned()];
    assert!(served(&world, "test"));

    let was = calls(&world).len();
    let red = answer(&world, "test", &named, false);
    let said = format!("{}{}", red.stdout, red.stderr);
    assert!(
        red.code == 1 && said.contains("tests::one stdout"),
        "{said}"
    );
    std::fs::remove_file(world.target.join("failtest")).unwrap();
    std::fs::write(a.with_file_name("src").join("tests.rs"), "// mended\n").unwrap();
    answer(&world, "test", &named, false);
    let built: Vec<String> = calls(&world).split_off(was);
    let builds = built.iter().filter(|c| c.starts_with("test --no-run"));
    assert!(
        builds.clone().count() == 2 && builds.clone().all(|c| c.contains("--lib")),
        "{built:?}"
    );
    let ran = std::fs::read_to_string(world.target.join("ran-in")).unwrap();
    assert!(
        ran.contains("/dev/null") && ran.contains("tests::one"),
        "{ran}"
    );
}

// A task's checks run a crate that coverage took, with a line still unreached, on the coverage build, and keep its green for the next ask; a
// crate that coverage did not take is built in the ordinary folder beside it. It would catch every crate of a coverage task compiled a
// second time by its last check, as in trial 5 of 538.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
// SLOW: it goes through a coverage run and two test runs over files, the one way that shows where each was built.
#[test]
fn a_task_s_checks_take_the_coverage_build_and_keep_the_crate_s_green() {
    let (_root, mut world, a) = failing_world();
    let lib = a.with_file_name("src").join("lib.rs");
    std::fs::write(lib, "#[cfg(test)]\nmod tests;\n").unwrap();
    std::fs::remove_file(world.target.join("failtest")).unwrap();
    let left = cover(&world).stderr;
    assert!(left.contains("lines no test reaches: 7"), "{left}");
    world.make = "builder-checks".to_owned();
    let both = ["rust/a".to_owned(), "rust/b".to_owned()];
    let was = calls(&world).len();
    let first = answer(&world, "test", &both, false);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let asked = calls(&world).split_off(was);
    let (a, b): (Vec<_>, Vec<_>) = asked
        .iter()
        .filter(|c| c.starts_with("test --no-run"))
        .partition(|c| c.contains("--lib"));
    assert!(a.len() == 1 && b.len() == 1, "{asked:?}");

    let was = builds(&world);
    let again = answer(&world, "test", &both, false).stdout;
    assert!(again.contains("test unchanged on rust/a"), "{again}");
    assert_eq!(builds(&world), was);
}

// A crate that does not compile for coverage answers its named tests with the compiler's words. It would catch a red build read as a pass.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_named_test_whose_crate_does_not_compile_is_red_with_its_error() {
    let (root, a, _) = two_crates();
    held(&root);
    let mut world = world_of(&root, |c| {
        if c.opens("test --no-run") {
            return fakes::errs(1, "error[E1]: one\n");
        }
        fakes::says(0, "")
    });
    world.only = vec!["tests::one".to_owned()];
    let ran = built(&world, std::slice::from_ref(&a), None).done;
    assert!(ran[&a].code == 1 && ran[&a].stderr.contains("error[E1]: one"));
}

// In a coverage task a crate waits for the one it is built on to run clean, and waits again once that one is edited; the escape passes
// it, and a task of another kind has no order. It would catch a low crate taken last, which builds the others twice.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
// SLOW: the order is read from a task's file, the crates' manifests and a coverage run's record, each on the disk.
#[test]
fn a_coverage_task_takes_its_lowest_crate_first() {
    let (root, a, b) = two_crates();
    held(&root);
    std::fs::write(&b, "[package]\n[dependencies]\na = { path = \"../a\" }\n").unwrap();
    let world = world_of(&root, lcov_cargo);
    let tasks = root.join("specs/open/features/538-x/tasks");
    std::fs::create_dir_all(&tasks).unwrap();
    let file = |mark: &str| {
        let text = format!("---\nid: F538.T27\ntitle: t\ndescription: piece: rust/a (9), rust/b (1).\ntype: Check\n{mark}---\n\ntext\n");
        std::fs::write(tasks.join("F538.T27.md"), text).unwrap();
    };
    let both = [a.clone(), b.clone()];
    file("");
    assert!(matches!(begin(&world, &both, ""), Ok(false)));
    file("coverage: yes\n");
    let held = begin(&world, &both, "").unwrap_err().stderr;
    assert!(held.contains("STEP=cover CRATE=\"rust/a\"\n"), "{held}");
    assert!(matches!(begin(&world, &both, "a reason"), Ok(true)));

    std::fs::write(world.target.join("lcov"), "").unwrap();
    let low = cover(&world);
    assert_eq!(low.code, 0, "{}", low.stderr);
    assert!(matches!(begin(&world, &both, ""), Ok(false)));
    std::fs::write(a.with_file_name("src").join("lib.rs"), "// edited\n").unwrap();
    assert!(begin(&world, std::slice::from_ref(&b), "").is_err());
    // asked again it is clean as it stands, and what was kept of its run before goes
    assert_eq!(cover(&world).code, 0);
    assert!(matches!(
        begin(&world, std::slice::from_ref(&b), ""),
        Ok(false)
    ));
}

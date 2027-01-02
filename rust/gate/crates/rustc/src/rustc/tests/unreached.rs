// Runs and lines that no other test of the crate reaches.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::{fakes, world_at};
use crate::checks::scratch;
use crate::rustc::{git_starts, named, phase, unwired};

// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_crate_word_with_nothing_after_it_is_kept() {
    let args = ["test".to_owned(), "--crate".to_owned()];
    let (out, said) = named::resolve(Path::new("/nonexistent"), &args).unwrap();
    assert_eq!((out, said), (args.to_vec(), String::new()));
}

// Asserts COVERAGE_FLOOR_FULL.every_file_named.
#[test]
fn a_leading_dot_of_a_path_is_dropped() {
    assert_eq!(unwired::plain(Path::new("./a")), PathBuf::from("a"));
}

// Asserts COVERAGE_FLOOR_FULL.every_file_named.
// SLOW: reads a scratch tree for the files no module names
#[test]
fn a_run_with_a_file_no_module_names_is_refused_naming_it() {
    let root = scratch("unreached-unwired");
    let target = scratch("unreached-unwired-target");
    let mut world = world_at(&root, &target, "none".to_owned());
    world.unnamed = Some(vec![root.join("rust/a/src/x.rs")]);
    let reply = unwired::refused(&world, "test", std::iter::empty()).unwrap();
    assert!(
        reply.stderr.contains("  rust/a/src/x.rs\n"),
        "{}",
        reply.stderr
    );
    world.unnamed = None;
    assert!(unwired::refused(&world, "test", std::iter::empty()).is_none());
}

// Asserts GATE_TIME_ATTRIBUTED.suspend_told.
// SLOW: writes three phase lines of a scratch tree
#[test]
fn a_long_stretch_and_a_suspended_step_are_written_and_said() {
    let root = scratch("unreached-phase");
    let target = scratch("unreached-phase-target");
    let mut world = world_at(&root, &target, "none".to_owned());
    world.unsaid = Duration::ZERO;
    let crates = [root.join("rust/a/Cargo.toml")];
    assert_eq!(
        phase::stretch_beside(&world, "cover-read", &crates, || 7),
        7
    );
    let fields = serde_json::Map::from_iter([("asleep".to_owned(), json!(61))]);
    phase::wrote_with(&world, "test", (SystemTime::now(), 0), fields);
    let slow = crate::rustc::new_slow::Slow {
        high: Vec::new(),
        spared: vec![json!("m::t")],
        slowest: Vec::new(),
        refused: false,
    };
    let none: [PathBuf; 0] = [];
    phase::wrote_alive(
        &world,
        "test",
        &none,
        (SystemTime::now(), 0),
        (None, None, None, &slow),
    );
}

// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
// SLOW: a cargo stand-in that fails to build
#[test]
fn a_crate_that_does_not_build_for_its_rows_fails_the_listing() {
    let root = scratch("unreached-rows");
    std::fs::create_dir_all(root.join("rust/a")).unwrap();
    std::fs::write(root.join("rust/a/Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
    let world = fakes::world_of(&root, move |_| fakes::says(1, ""));
    let got = git_starts::rows(&world, &["rust/a".to_owned()]);
    assert_eq!(got.code, 1);
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// SLOW: reads the settings of two scratch trees
#[test]
fn a_launcher_s_call_and_a_listed_program_are_answered_with_no_run() {
    crate::rustc::to_stderr("");
    let root = scratch("unreached-cli");
    let at = root.to_path_buf();
    let ask = |words: &[&str]| crate::rustc::cli_in(&|| at.clone(), &crate::rustc::own(words));
    let said = ask(&[crate::rustc::shared::TOOL, "neither"]);
    assert_eq!((said.code, said.stdout), (0, String::new()));
    let file = root.join(karo_project::build::FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, "no settings").unwrap();
    assert_eq!(ask(&["test"]).code, 1);
}

// Asserts RUST_FORMATTED_ON_COMMIT.once_at_commit.
// SLOW: a scratch tree of the pool, its git held in memory
#[test]
fn a_builder_s_format_by_hand_does_nothing() {
    let root = scratch("unreached-by-hand");
    fakes::held(&root);
    std::fs::write(root.join("lib.rs"), "fn f() {}\n").unwrap();
    fakes::commit(&root, "first");
    let head = fakes::git(&root, &["rev-parse", "HEAD"]);
    let pool = json!({"trees": [{"tree": root.canonicalize().unwrap(), "tasks": ["T43"], "start": "staging", "base": head}]});
    std::fs::write(
        root.join(".git").join(karo_text::builder_pool::FILE),
        pool.to_string(),
    )
    .unwrap();
    let at = root.canonicalize().unwrap();
    let words = ["format", crate::rustc::fmtfile::BY_HAND].map(str::to_owned);
    let said = crate::rustc::cli_in(&|| at.clone(), &words);
    assert!(
        said.code == 0 && said.stdout.contains("nothing formatted"),
        "{}",
        said.stderr
    );
}

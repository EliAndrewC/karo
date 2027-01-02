// `lint --fix` over three crates or more (`lint/ahead.rs`): those whose lint nobody knows are linted first, so that only the red ones are
// fixed, and the strict lints after the joined fix go side by side.

use std::path::Path;

use super::fakes::{errs, says, Call};
use super::lint_joined::{asked, fix, lib, shape, LAND, LANE};
use super::*;
use crate::rustc::lint::ahead::KNOWN_RED;

const GATE: &str = "rust/gate";

// `world` with the variables `vars` set.
pub(super) fn told(world: Held<World>, root: &Path, vars: &[(&str, &str)]) -> Held<World> {
    world.map(|w| World {
        root: karo_text::env::Rooted::with(root, vars),
        ..w
    })
}

// A red of `krate`'s strict lint that names a place, so that it is kept.
fn red_in(c: &Call, krate: &str) -> Ran {
    if c.is("", &["-D warnings", &format!("/{krate}/Cargo.toml")]) {
        return errs(101, "error: too many lines\n --> src/lib.rs:1:1\n");
    }
    says(0, "")
}

// How often `kind`, as [`asked`] words it, was asked of each of `of`.
fn times(world: &World, kind: &str, of: &[&str]) -> Vec<usize> {
    let all = asked(world);
    let count = |k: &&str| {
        let named = [format!("{kind} {k}"), format!("{kind} all {k}")];
        all.iter().filter(|a| named.contains(a)).count()
    };
    of.iter().map(count).collect()
}

const ALL: [&str; 3] = ["gate", "land", "lane"];

// Catches a fixer that works every crate it is given, 129 minutes over 85 crates where 19 were red.
// Asserts COMPILER_PLACES_SHARED.large_lint_side_by_side.
// SLOW: two calls over three crates of a repository, each linted, fixed and formatted
#[test]
fn crates_of_unknown_lint_are_linted_first_and_only_the_red_one_is_fixed() {
    let (_root, world, _slots) = shape(|_, c| red_in(c, "lane"));
    let done = fix(&world, &[GATE, LAND, LANE]);
    assert_eq!(done.code, 1);
    // the red one keeps its red, since its fix wrote nothing: no crate is linted twice
    assert_eq!(times(&world, "strict", &ALL), [2, 2, 2]);
    assert_eq!(times(&world, "fix", &ALL), [0, 0, 2]);
    // a green one is formatted all the same
    assert_eq!(times(&world, "fmt", &ALL), [1, 1, 1]);
    let red = format!("FAILED on {LANE} (still red under -D warnings after the fixes: clippy exit 101)\nerror: too many lines");
    assert!(done.stderr.contains(&red), "{}", done.stderr);
    let green = format!("lint --fix on {LAND}: lint unchanged");
    assert!(done.stdout.contains(&green), "{}", done.stdout);
    // and a second call finds all three known, two green and one red
    let before = asked(&world).len();
    assert_eq!(fix(&world, &[GATE, LAND, LANE]).code, 1);
    let more = asked(&world)[before..].to_vec();
    assert!(!more.iter().any(|a| a.starts_with("strict")), "{more:?}");
}

// Asserts COMPILER_PLACES_SHARED.large_lint_side_by_side.
#[test]
fn crates_their_caller_says_are_red_are_fixed_at_once_and_then_linted_side_by_side() {
    let (root, world, _slots) = shape(|_, c| {
        if c.is("", &["-D warnings"]) {
            super::fakes::noted(c.beside, "places", c.var("CARGO_TARGET_DIR"));
        }
        says(0, "")
    });
    let world = told(world, &root, &[(KNOWN_RED, "1")]);
    let done = fix(&world, &[GATE, LAND, LANE]);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let all = asked(&world);
    assert_eq!(
        all[..2],
        [
            "fix pkg-gate+pkg-land+pkg-lane",
            "fix all pkg-gate+pkg-land+pkg-lane"
        ]
    );
    assert_eq!(times(&world, "strict", &ALL), [2, 2, 2]);
    let places = std::fs::read_to_string(world.target.join("places")).unwrap();
    assert!(
        places.lines().all(|p| p.contains("/lint-wide-")),
        "{places}"
    );
    assert!(done.stdout.contains("clippy's machine fixes applied"));
}

// Catches an answer of before a crate was put back handed to a crate that builds on what is there now.
// Asserts COMPILER_PLACES_SHARED.large_lint_side_by_side.
#[test]
fn a_red_lint_made_before_a_turn_moved_the_code_is_made_again_and_a_green_that_stands_is_not() {
    let (root, world, _slots) = shape(|root, c| {
        if c.is("", &["--fix", "pkg-land", "--all-features"]) {
            std::fs::write(root.join(LAND).join("src/lib.rs"), "// broken\n").unwrap();
            return errs(0, "       Fixed crates/land/src/lib.rs (1 fix)\n");
        }
        if c.is("", &["-D warnings", "/land/"]) {
            return errs(101, "error[E0432]: land\n");
        }
        // it names no place, so no red of it is kept to answer with
        let ran = red_in(c, "lane");
        errs(ran.code, ran.stderr.lines().next().unwrap_or_default())
    });
    let world = told(world, &root, &[(KNOWN_RED, "1")]);
    assert_eq!(fix(&world, &[LAND, GATE, LANE]).code, 1);
    assert_eq!(lib(&root, LAND), "// x\n");
    assert_eq!(times(&world, "strict", &ALL), [2, 2, 4]);
}

// Asserts COMPILER_PLACES_SHARED.large_lint_side_by_side.
#[test]
fn with_the_width_at_none_every_crate_is_fixed_and_linted_in_its_turn() {
    let (root, world, _slots) = shape(|_, _| says(0, ""));
    let world = told(world, &root, &[("KARO_LINT_WIDE", "0")]);
    assert_eq!(fix(&world, &[GATE, LAND, LANE]).code, 0);
    assert_eq!(asked(&world)[0], "fix pkg-gate+pkg-land+pkg-lane");
    assert_eq!(times(&world, "strict", &ALL), [2, 2, 2]);
}

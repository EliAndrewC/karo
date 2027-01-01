// The crates that wait on a broken library (`waiting.rs`).

use super::super::waiting::Broken;
use super::fakes::{self, errs, Call};
use super::joined::shape;
use super::*;

const BROKEN: &str =
    "error[E0308]: mismatched types\nerror: could not compile `pkg-plan` (lib) due to 1 previous error\n";

fn red(_: &Call) -> crate::rustc::Ran {
    errs(101, BROKEN)
}

fn builds(world: &World) -> Vec<String> {
    let made = calls(world).into_iter();
    made.filter(|c| c.starts_with("test --no-run") || c.starts_with("build"))
        .collect()
}

// Catches a crate above a broken library built again after a red joined build, in its family or in the next, and one not told what it
// waits on.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_crate_built_on_a_library_that_does_not_compile_is_not_built_again() {
    let (root, _) = shape();
    let world = fakes::world_of(&root, red);
    let named = [
        "rust/gate/crates/land",
        "rust/gate/crates/lane",
        "rust/guard",
    ];
    let done = answer(&world, "test", &own(&named), false);
    assert_eq!(done.code, 1);
    let made = builds(&world);
    assert_eq!(made.len(), 2, "{made:?}");
    for dir in named {
        let why = format!(
            "test FAILED on {dir}\nnot built: it waits on rust/gate/crates/plan, which does not compile"
        );
        assert!(done.stderr.contains(&why), "{}", done.stderr);
    }
}

// Catches a crate asked before the library it stands on where nothing is joined, and then built though that library is broken.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn the_library_is_asked_before_what_stands_on_it() {
    let (root, _) = shape();
    let world = fakes::world_of(&root, red);
    let named = ["rust/guard", "rust/gate/crates/plan"];
    let done = answer(&world, "test", &own(&named), false);
    let made = builds(&world);
    assert!(
        !made.iter().any(|c| c.contains("guard")),
        "{made:?} {}",
        done.stderr
    );
    assert!(done
        .stderr
        .contains("test FAILED on rust/guard\nnot built: it waits on"));
}

// Catches a crate said to wait on a library that only a dependency's tests name, or on one whose tests alone do not compile.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn only_a_library_that_its_build_compiles_is_waited_on() {
    let (root, world) = shape();
    let lane = root.join("rust/gate/crates/lane/Cargo.toml");
    let text = "[package]\nname = \"pkg-lane\"\n[dependencies]\nland = { path = \"../land\" }\n";
    std::fs::write(&lane, text).unwrap();
    let land = root.join("rust/gate/crates/land/Cargo.toml");
    let text =
        "[package]\nname = \"pkg-land\"\n[dev-dependencies]\nplan = { path = \"../plan\" }\n";
    std::fs::write(&land, text).unwrap();
    let broken = Broken::default();
    broken.noted("error: could not compile `pkg-plan` (lib test) due to 1 previous error\n");
    assert!(broken.waits(&world, &land).is_none());
    broken.noted(BROKEN);
    assert!(broken.waits(&world, &land).is_some());
    assert!(broken.waits(&world, &lane).is_none());
}

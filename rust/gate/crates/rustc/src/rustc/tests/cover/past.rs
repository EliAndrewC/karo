// The coverage builds of a group past a crate that does not compile (`cover/past.rs`).

use super::super::super::cover::{cover_dir, covered_each};
use super::super::fakes::{errs, lcov_cargo, says, world_of, Call};
use super::super::phases::phases;
use super::super::{calls, nested_crates, World};
use crate::rustc::Ran;

fn message(manifest: &str, level: &str, words: &str) -> String {
    let v = serde_json::json!({"reason": "compiler-message", "manifest_path": manifest,
        "message": {"level": level, "rendered": words}});
    format!("{v}\n")
}

fn binary(manifest: &str, kind: &str, exe: &str) -> String {
    let v = serde_json::json!({"reason": "compiler-artifact", "manifest_path": manifest,
        "target": {"kind": [kind]}, "executable": exe});
    format!("{v}\n")
}

// A cargo whose joined build is red, and whose build that goes on answers `past`.
fn going_on(past: String) -> impl Fn(&Call) -> Ran + Send + Sync + 'static {
    move |c| {
        if c.opens("build --tests") {
            return Ran {
                code: 101,
                stdout: past.clone(),
                stderr: String::new(),
            };
        }
        if c.is("test --no-run", &[" -p "]) {
            return errs(101, "error[E0425]: in low\n");
        }
        lcov_cargo(c)
    }
}

fn builds(world: &World) -> Vec<String> {
    let made = calls(world).into_iter();
    made.filter(|c| c.starts_with("test --no-run") || c.starts_with("build"))
        .collect()
}

// Catches the group asked again a crate at a time where cargo named the crate that failed; a crate that was built left unrun; a program's
// binary taken for its library's; a crate built on the failed one said without it; and a red line that names no crate more than the group.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_crate_that_does_not_compile_is_named_and_the_rest_are_built_in_one_call() {
    let (root, g, mid, low) = nested_crates();
    let at = |m: &std::path::Path| std::fs::canonicalize(m).unwrap().display().to_string();
    let lone = root.join("rust/g/crates/lone/Cargo.toml");
    std::fs::create_dir_all(root.join("rust/g/crates/lone/src")).unwrap();
    std::fs::write(&lone, "[package]\nname = \"lone\"\n").unwrap();
    std::fs::write(root.join("rust/g/crates/lone/src/lib.rs"), "").unwrap();
    let exe = root.join("lone-lib");
    super::super::fakes::binary(&exe, "lone", |_| says(0, ""));
    let e = "error[E0425]: in low\n";
    let past = [
        message(&at(&low), "warning", "a warning\n"),
        message(&at(&low), "error", e),
        message(&at(&low), "error", e),
        message(&at(&low), "error", "error[E0308]: in its tests\n"),
        binary(&at(&lone), "lib", &exe.display().to_string()),
        binary(&at(&lone), "bin", "/none/such"),
        binary(&at(&low), "test", "/none/such"),
    ];
    let mut world = world_of(&root, going_on(past.concat()));
    let (told, heard) = std::sync::mpsc::channel();
    world.at_once = Box::new(move |s| told.send(s.to_owned()).unwrap());
    std::fs::write(world.target.join("lcov"), "").unwrap();
    let (got, _) = covered_each(&world, &[&g, &mid, &low, &lone], None);
    let made = builds(&world);
    assert_eq!(made.len(), 2, "{made:?}");
    assert!(made[1].starts_with(
        "build --tests --profile test --keep-going --quiet --message-format=json --manifest-path"
    ));
    assert!(made[1].ends_with("-p g -p g_mid -p g_low -p lone"));
    assert!(got[&lone].0.is_empty(), "{:?}", got[&lone]);
    let both = "error[E0425]: in low\nerror[E0308]: in its tests\n";
    assert!(got[&low].1.contains(&format!("again:\n{both}")));
    for up in [&g, &mid] {
        let why = "not built, since rust/g/crates/low, which it is built on, does not compile:\n";
        assert!(got[up].1.contains(&format!("{why}{both}")), "{:?}", got[up]);
    }
    let lines = phases(&root);
    let red: Vec<_> = lines
        .iter()
        .filter(|l| l["step"] == "cover-build")
        .map(|l| l["crates"].as_array().unwrap().len())
        .collect();
    assert_eq!(red, [4, 1]);
    // the first error before anything else is built, then all that failed
    let heard: Vec<String> = heard.try_iter().collect();
    let first = "rust-checks: the coverage build of 4 crates failed; those not built on the failed one go on:\nerror[E0425]: in low";
    let then = format!(
        "rust-checks: the coverage build: rust/g/crates/low does not compile\n{}",
        both.trim_end()
    );
    assert_eq!(heard, [first, &then]);
}

// Catches a crate whose compiler was killed, for which cargo has no message, laid to nobody or to a crate it is not built on; and one
// whose link failed on a killed build's mixed state, which its own ask heals, taken for a crate that does not compile.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_crate_whose_failure_cargo_does_not_name_is_asked_alone() {
    let (root, g, mid, low) = nested_crates();
    let at = std::fs::canonicalize(&g).unwrap().display().to_string();
    let mixed = std::fs::canonicalize(&mid).unwrap().display().to_string();
    let link = "error: linking with `cc` failed\n  rust-lld: error: undefined hidden symbol: x\n";
    let past = message(&at, "error", "error: in g\n") + &message(&mixed, "error", link);
    let world = world_of(&root, going_on(past));
    let (got, said) = covered_each(&world, &[&g, &mid, &low], None);
    let made = builds(&world);
    assert_eq!(made.len(), 4, "{made:?}");
    assert!(
        made[2].ends_with(" -p g_mid") && made[3].ends_with(" -p g_low"),
        "{made:?}"
    );
    assert!(got[&g].1.contains("again:\nerror: in g\n"), "{:?}", got[&g]);
    assert!(said.contains("cover build of 1 crate(s)"));
}

// Catches a crate whose link failed on a killed build's mixed state only past the group's own heal, and is then charged with it unhealed.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_link_that_fails_past_the_group_s_heal_is_healed_by_the_crate_s_own_ask() {
    use super::super::stale::{cache, link_error};
    let (root, g, mid, low) = nested_crates();
    let at = |m: &std::path::Path| std::fs::canonicalize(m).unwrap().display().to_string();
    let link = "error: linking with `cc` failed\n  rust-lld: error: undefined hidden symbol: x\n";
    let past = message(&at(&g), "error", "error: in g\n") + &message(&at(&low), "error", link);
    let world = world_of(&root, move |c| {
        let link = || {
            std::fs::create_dir_all(c.text("session")).unwrap();
            errs(101, &c.text("link-error"))
        };
        if c.opens("build --tests") {
            return says(101, &past);
        }
        if c.is("test --no-run", &["-p g -p g_mid"]) {
            return if c.nth("test --no-run") == 1 {
                link()
            } else {
                errs(101, "error: in g\n")
            };
        }
        // the first ask of `low` alone, after that of `mid`
        if c.nth("test --no-run") == 4 {
            return link();
        }
        says(0, "")
    });
    let profile = cover_dir(&world, &g).join("target/debug");
    cache(&profile);
    let session = profile.join("incremental/k-aaa").display().to_string();
    std::fs::write(world.target.join("session"), session).unwrap();
    std::fs::write(world.target.join("link-error"), link_error(&profile)).unwrap();
    let _ = covered_each(&world, &[&g, &mid, &low], None);
    let lines = phases(&root);
    let heals: Vec<_> = lines.iter().filter(|l| l["step"] == "link-heal").collect();
    let heals: Vec<_> = heals.iter().map(|l| l["code"].as_i64().unwrap()).collect();
    assert_eq!(heals, [101, 0]);
}

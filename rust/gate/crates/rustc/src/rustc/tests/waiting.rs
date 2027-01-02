// The crates that wait on a broken library (`waiting.rs`).

use super::super::answer_wide;
use super::super::waiting::Broken;
use super::fakes::{self, errs, Call};
use super::joined::shape;
use super::*;
use crate::rustc::lint::ahead::KNOWN_RED;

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

// A clippy whose every pass over a crate says `words`; any other call is the tests' own cargo.
fn linted_as(
    words: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
) -> impl Fn(&Call) -> crate::rustc::Ran {
    move |c| {
        if !c.opens("clippy ") {
            return fakes::passes(c);
        }
        let line = c.line();
        let of = ["plan", "land", "lane", "guard"];
        let at = of
            .iter()
            .find(|n| line.contains(&format!("/{n}/Cargo.toml")));
        at.and_then(|n| words(n))
            .map_or_else(|| fakes::passes(c), |said| errs(101, &said))
    }
}

// The crates whose lint passes ran, one a pass.
fn linted(world: &World) -> Vec<String> {
    let of = |c: &String| {
        let at = c.split("/Cargo.toml").next()?;
        Some(at.rsplit('/').next()?.to_owned())
    };
    let made = calls(world).into_iter();
    made.filter(|c| c.starts_with("clippy "))
        .filter_map(|c| of(&c))
        .collect()
}

// A way the lint goes: a crate at a time, on the critical path, or side by side in one wide slot, a pass at a time for a known order.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Turn,
    Critical,
    Wide,
}

const WAYS: [Way; 3] = [Way::Turn, Way::Critical, Way::Wide];

// The lint of `named` in the way `way`, as a run of its own over what `world` holds.
fn lint_of(world: &World, root: &Path, way: Way, named: &[&str]) -> crate::Reply {
    lint_at(world, root, (way, 1), named)
}

// [`lint_of`], `width` passes at once where the way is the wide one.
fn lint_at(world: &World, root: &Path, (way, width): (Way, usize), named: &[&str]) -> crate::Reply {
    let slots = root.join(".git/slots");
    std::fs::create_dir_all(&slots).unwrap();
    let critical = crate::rustc::slot::Slots {
        stem: "critical",
        ..super::slot::quick(&slots, usize::from(way == Way::Critical))
    };
    let run = World {
        critical,
        ..world_at(root, &world.target, world.cargo.clone())
    };
    let wide = World {
        root: karo_text::env::Rooted::with(root, &[("KARO_LINT_WIDE", &width.to_string())]),
        ..world_at(root, &world.target, world.cargo.clone())
    };
    match way {
        Way::Wide => answer_wide(&wide, "lint", &own(named), false, width),
        _ => answer(&run, "lint", &own(named), false),
    }
}

const ABOVE: [&str; 3] = [
    "rust/gate/crates/land",
    "rust/gate/crates/lane",
    "rust/guard",
];
const PLAN_DIR: &str = "rust/gate/crates/plan";

fn waits_said(done: &crate::Reply, dir: &str) -> bool {
    done.stderr.contains(&format!(
        "lint FAILED on {dir}\nnot built: it waits on {PLAN_DIR}, which does not compile"
    ))
}

// Catches a lint asked of each crate above a library whose own lint showed that it does not compile, whichever way the lint goes, and a
// crate not linted that writes a red line of its own, which would name it for the error.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: a tree of its own for each of the three ways the lint goes, since a kept red of one would answer the next.
#[test]
fn no_crate_above_a_library_that_does_not_compile_is_linted() {
    for way in WAYS {
        let (root, _) = shape();
        let world = fakes::world_of(&root, linted_as(|_| Some(BROKEN.to_owned())));
        let named = [&ABOVE[..], &[PLAN_DIR]].concat();
        let done = lint_of(&world, &root, way, &named);
        assert_eq!(done.code, 1, "{way:?}");
        assert_eq!(linted(&world), ["plan", "plan"], "{way:?}");
        for dir in ABOVE {
            assert!(waits_said(&done, dir), "{way:?} {}", done.stderr);
        }
        assert_eq!(done.stderr.matches("E0308").count(), 1, "{}", done.stderr);
        let lines = super::phases::phases(&root);
        let of: Vec<_> = lines.iter().filter(|l| l["step"] == "lint").collect();
        assert_eq!(of.len(), 1, "{way:?} {of:?}");
        assert_eq!(of[0]["crates"][0], PLAN_DIR);
    }
}

// Catches a broken library that the run does not lint told by each crate above it, and by each pass of the first.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: a tree of its own for each of the three ways the lint goes, since a kept red of one would answer the next.
#[test]
fn the_first_crate_above_a_broken_library_not_linted_tells_it_for_the_rest() {
    for way in WAYS {
        let (root, _) = shape();
        let world = fakes::world_of(&root, linted_as(|_| Some(BROKEN.to_owned())));
        let done = lint_of(&world, &root, way, &ABOVE);
        assert_eq!(linted(&world), ["land"], "{way:?}");
        assert!(!waits_said(&done, ABOVE[0]), "{}", done.stderr);
        assert!(waits_said(&done, ABOVE[1]) && waits_said(&done, ABOVE[2]));
    }
}

const DENIED: &str = "error: unneeded `return`\n  --> src/lib.rs:1:1\nerror: could not compile `pkg-plan` (lib) due to 1 previous error\n";

// Catches a library red by a lint alone taken for one that does not compile, the faults of the crates above it then left untold, as it is
// found and as a kept red that stands.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: the kept red is there only after a first run over the same tree, and its key reads the tree's files.
#[test]
fn a_library_red_by_a_lint_alone_holds_no_crate_above_it() {
    let (root, _) = shape();
    let red = |of: &str| (of == "plan").then(|| DENIED.to_owned());
    let world = fakes::world_of(&root, linted_as(red));
    let named = [ABOVE[0], PLAN_DIR];
    let done = lint_of(&world, &root, Way::Turn, &named);
    assert_eq!((done.code, linted(&world).len()), (1, 4));
    assert!(!done.stderr.contains("it waits on"), "{}", done.stderr);
    // the red stands, and a crate above it that moved is linted
    let land = root.join("rust/gate/crates/land/src/lib.rs");
    std::fs::write(land, "pub fn moved() {}\n").unwrap();
    let done = lint_of(&world, &root, Way::Turn, &named);
    assert!(done.stderr.contains("its last red stands"));
    assert_eq!(linted(&world)[4..], ["land", "land"]);
}

// Catches a lint's first pass misread: a library whose errors are not all the compiler's own kept as broken, one that another crate's lint
// names not kept, and a crate said to be stopped by its own.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_lint_s_first_pass_shows_which_library_is_broken() {
    let (root, world) = shape();
    let of = |name: &str| root.join(format!("rust/gate/crates/{name}/Cargo.toml"));
    let tests = "error[E0425]: cannot find value\nerror: could not compile `pkg-plan` (lib test) due to 1 previous error\n";
    let beside = format!("{DENIED}{tests}");
    let bare = "error: could not compile `pkg-plan` (lib) due to 1 previous error\n";
    // the crate linted, its exit and words; whether another's library stopped it, and whether `land` then waits
    for (krate, code, said, stopped, waits) in [
        ("plan", 101, BROKEN, false, true),
        ("plan", 101, DENIED, false, false),
        ("plan", 101, beside.as_str(), false, false),
        ("plan", 101, bare, false, false),
        ("lane", 101, BROKEN, true, true),
        ("lane", 101, DENIED, true, true),
        ("lane", 0, BROKEN, false, false),
    ] {
        let broken = Broken::default();
        let got = broken.noted_lint(&of(krate), &errs(code, said)).1;
        let held = broken.waits(&world, &of("land")).is_some();
        assert_eq!((got, held), (stopped, waits), "{krate} {code} {said}");
    }
}

// Catches a library broken under a later pass's features alone taken for one that no crate above it can be built on.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_library_broken_in_a_later_pass_alone_holds_no_crate_above_it() {
    let (root, _) = shape();
    let world = fakes::world_of(&root, |c: &Call| {
        let later = c.line().contains("/plan/") && c.line().contains("--all-features");
        if c.opens("clippy ") && later {
            return red(c);
        }
        fakes::passes(c)
    });
    let named = [ABOVE[0], PLAN_DIR];
    let done = lint_of(&world, &root, Way::Turn, &named);
    assert_eq!((done.code, linted(&world).len()), (1, 4));
}

// Catches the crates linted beside their broken library, before its own lint could tell of it, each saying its error again and writing
// a red line: with the library linted in the run and without.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: three passes that wait for one another, over two trees.
#[test]
fn crates_linted_beside_their_broken_library_say_its_error_once() {
    for (named, tells) in [
        (vec![PLAN_DIR, ABOVE[0], ABOVE[1]], PLAN_DIR),
        (ABOVE.to_vec(), ABOVE[0]),
    ] {
        let (root, _) = shape();
        // no first pass ends before all three have begun
        let begun = std::sync::Barrier::new(3);
        let world = fakes::world_of(&root, move |c: &Call| {
            if c.opens("clippy ") && !c.line().contains("--all-features") {
                begun.wait();
            }
            red(c)
        });
        let done = lint_at(&world, &root, (Way::Wide, 3), &named);
        assert_eq!(done.code, 1);
        assert_eq!(done.stderr.matches("E0308").count(), 1, "{}", done.stderr);
        for dir in named.iter().filter(|d| **d != tells) {
            assert!(waits_said(&done, dir), "{}", done.stderr);
        }
        let lines = super::phases::phases(&root);
        let of: Vec<_> = lines.iter().filter(|l| l["step"] == "lint").collect();
        assert_eq!((of.len(), &of[0]["crates"][0]), (1, &tells.into()));
    }
}

// Catches a rerun with nothing changed that lints one more crate above the broken library each time, and says its error once more.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: a kept red is there only after a first run over the same tree, with the library linted and without.
#[test]
fn a_kept_red_holds_the_crates_above_its_library_in_the_next_run() {
    let placed = BROKEN.replacen('\n', "\n  --> src/lib.rs:1:1\n", 1);
    for named in [vec![PLAN_DIR, ABOVE[0], ABOVE[1]], ABOVE.to_vec()] {
        let (root, _) = shape();
        let said = placed.clone();
        let world = fakes::world_of(&root, linted_as(move |_| Some(said.clone())));
        lint_of(&world, &root, Way::Turn, &named);
        let first = linted(&world).len();
        let done = lint_of(&world, &root, Way::Turn, &named);
        assert_eq!((done.code, linted(&world).len()), (1, first));
        assert_eq!(done.stderr.matches("E0308").count(), 1, "{}", done.stderr);
    }
}

// Catches an error of the compiler's that has no code, a parse error, said again by the first crate above the library, found in this run
// or kept from the one before.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: a kept red is there only after a first run over the same tree.
#[test]
fn an_error_with_no_code_is_said_by_its_own_crate_alone() {
    let (root, _) = shape();
    let said = "error: expected `;`\n  --> src/lib.rs:1:1\nerror: could not compile `pkg-plan` (lib) due to 1 previous error\n";
    let world = fakes::world_of(&root, linted_as(|_| Some(said.to_owned())));
    let named = [PLAN_DIR, ABOVE[0], ABOVE[1]];
    for _ in 0..2 {
        let done = lint_of(&world, &root, Way::Turn, &named);
        assert_eq!(done.stderr.matches("expected `;`").count(), 1);
        assert!(waits_said(&done, ABOVE[0]) && waits_said(&done, ABOVE[1]));
    }
    assert_eq!(linted(&world), ["plan", "plan", "land", "land"]);
}

// The lint fix of `named`, in one call.
fn fix_of(world: &World, named: &[&str]) -> crate::Reply {
    dispatch(world, &own(&["lint", "--fix", "--crate", &named.join(" ")]))
}

fn fix_waits_said(done: &crate::Reply, dir: &str) -> bool {
    done.stderr.contains(&format!(
        "lint --fix FAILED on {dir}\nnot built: it waits on {PLAN_DIR}, which does not compile"
    ))
}

// Each crate's verdict by its `lint-fix` line, in the order written.
fn fix_verdicts(root: &Path) -> Vec<(String, String)> {
    let lines = super::phases::phases(root).into_iter();
    let text = |v: &serde_json::Value| v.as_str().unwrap().to_owned();
    lines
        .filter(|l| l["step"] == "lint-fix")
        .map(|l| (text(&l["crates"][0]), text(&l["verdict"])))
        .collect()
}

// Catches a lint fix that runs its passes over each crate above a library whose own turn showed it broken, and one that asks a crate
// named before the library first: with the family's joined pass red by it, and with the library red in its strict lint alone.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: a tree of its own for each of the two, since the calls of one world are counted from its start.
#[test]
fn no_crate_above_a_library_that_does_not_compile_is_fixed() {
    for (strict_alone, asked) in [(false, 2), (true, 4)] {
        let (root, _) = shape();
        let world = fakes::world_of(&root, move |c: &Call| {
            if c.opens("clippy ") && !(strict_alone && c.line().contains("--fix")) {
                return red(c);
            }
            fakes::passes(c)
        });
        // each lint in its turn: side by side, one above the library may begin before the library's own ends (`lint/ahead.rs`)
        let world = super::lint_ahead::told(world, &root, &[("KARO_LINT_WIDE", "0")]);
        let done = fix_of(&world, &[&ABOVE[..], &[PLAN_DIR]].concat());
        assert_eq!(done.code, 1);
        // the joined pass or passes, which name the library first, then its own
        assert_eq!(linted(&world), vec!["plan"; asked], "{}", done.stderr);
        assert_eq!(done.stderr.matches("E0308").count(), 1, "{}", done.stderr);
        for dir in ABOVE {
            assert!(fix_waits_said(&done, dir), "{}", done.stderr);
        }
        let want = [(PLAN_DIR, "red")]
            .into_iter()
            .chain(ABOVE.map(|d| (d, "waits")));
        let want: Vec<_> = want.map(|(d, v)| (d.to_owned(), v.to_owned())).collect();
        assert_eq!(fix_verdicts(&root), want);
    }
}

// Catches a broken library that a lint fix was not asked of told by each crate above it, and one fix of two families joined over it.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: a second call over the same tree, since what the first learned is there only after it.
#[test]
fn the_first_crate_fixed_above_a_broken_library_tells_it_for_the_rest() {
    let (root, _) = shape();
    let world = fakes::world_of(&root, linted_as(|_| Some(BROKEN.to_owned())));
    let world = super::lint_ahead::told(world, &root, &[(KNOWN_RED, "1")]);
    let done = fix_of(&world, &ABOVE);
    // the joined pass over the two of the gate's family, then the first alone
    assert_eq!(linted(&world), ["land", "land"]);
    assert_eq!(done.stderr.matches("E0308").count(), 1, "{}", done.stderr);
    assert!(fix_waits_said(&done, ABOVE[1]) && fix_waits_said(&done, ABOVE[2]));
    // the next call of this run joins nothing over it either
    fix_of(&world, &ABOVE);
    assert_eq!(linted(&world).len(), 2);
}

// Catches a compiler's error with no code, a parse error, said again by the first crate fixed above the library.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn an_error_with_no_code_is_said_by_its_own_crate_s_fix_alone() {
    let (root, _) = shape();
    let said =
        "error: expected `;`\nerror: could not compile `pkg-plan` (lib) due to 1 previous error\n";
    let world = fakes::world_of(&root, linted_as(|_| Some(said.to_owned())));
    let done = fix_of(&world, &[PLAN_DIR, ABOVE[2]]);
    assert_eq!(linted(&world), ["plan", "guard"]);
    assert_eq!(done.stderr.matches("expected `;`").count(), 1);
    assert!(fix_waits_said(&done, ABOVE[2]), "{}", done.stderr);
}

// Catches a library still held broken once its own turn finds that it compiles again.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_library_that_compiles_at_its_own_turn_holds_no_crate_above_it() {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    let (root, _) = shape();
    let mended = std::sync::Arc::new(AtomicBool::new(false));
    let now = mended.clone();
    let world = fakes::world_of(&root, move |c: &Call| {
        if c.opens("clippy ") && !now.load(SeqCst) {
            return red(c);
        }
        fakes::passes(c)
    });
    assert_eq!(fix_of(&world, &[ABOVE[2]]).code, 1);
    mended.store(true, SeqCst);
    let done = fix_of(&world, &[ABOVE[2], PLAN_DIR]);
    assert_eq!(done.code, 0, "{}", done.stderr);
}

// Catches a library held broken by a fix, or by a rewrite of the call's own, that was then put back.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: a tree of its own for each of the two writes put back.
#[test]
fn a_library_whose_breaking_fix_is_put_back_holds_no_crate_above_it() {
    use super::lint_rewrite::{said, PUSHED};
    for (found, breaks) in [("// x\n", "fixed"), (PUSHED, "let _ =")] {
        let (root, _) = shape();
        let lib = root.join(PLAN_DIR).join("src/lib.rs");
        std::fs::write(&lib, found).unwrap();
        let at = lib.clone();
        let world = fakes::world_of(&root, move |c: &Call| {
            if !c.opens("clippy ") || !c.line().contains("/plan/Cargo.toml") {
                return fakes::passes(c);
            }
            let text = std::fs::read_to_string(&at).unwrap();
            if c.line().contains("--fix") {
                if text == "// x\n" {
                    std::fs::write(&at, "// fixed\n").unwrap();
                    return errs(0, "       Fixed src/lib.rs (1 fix)\n");
                }
                return fakes::passes(c);
            }
            if text.contains(breaks) {
                return red(c);
            }
            errs(101, &said("format_push_string", "src/lib.rs:4:5"))
        });
        let done = fix_of(&world, &[PLAN_DIR, ABOVE[2]]);
        assert_eq!(std::fs::read_to_string(&lib).unwrap(), found);
        assert_eq!(done.code, 1);
        let guard = format!("lint --fix on {}: clippy's", ABOVE[2]);
        assert!(done.stdout.contains(&guard), "{breaks} {}", done.stderr);
    }
}

// Catches a crate whose green stands said to wait on a library broken since under another check.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
// SLOW: runs the tests of a scratch crate twice by the stand-in cargo
#[test]
fn a_crate_whose_result_stands_waits_on_no_broken_library() {
    let (root, world) = shape();
    let asked = own(&["rust/guard"]);
    assert_eq!(answer(&world, "test", &asked, false).code, 0);
    world.broken.noted(BROKEN);
    let done = answer(&world, "test", &asked, false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    std::fs::write(root.join("rust/guard/src/lib.rs"), "pub fn moved() {}\n").unwrap();
    let done = answer(&world, "test", &asked, false);
    assert!(
        done.stderr.contains("not built: it waits on"),
        "{}",
        done.stderr
    );
}

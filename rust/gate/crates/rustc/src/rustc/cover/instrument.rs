// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache, COVERAGE_FLOOR_FULL.own_lines_own_tests
// WHAT A COVERAGE BUILD INSTRUMENTS: the crates' test programs, and no library but those of [`THROUGH`]. A crate's lines count only as its own tests run them, and
// those are compiled into its test program, so a count in a library is read by nobody. A library without one is the library that an
// ordinary test build makes: cargo gives it the same name and the shared cache (`shared.rs`) the same key, so that a tree's coverage is
// served what promotion compiled.
//
// WHY (538 T41): until then the coverage flags rode a `RUSTC_WORKSPACE_WRAPPER`, so that the outside crates at least went without them
// (an instrumented regex engine made the tests that scan the tree many times slower). Every library of ours was then another than the
// ordinary one, made in each tree for itself and served to none: of the 1,070 crates coverage compiled on 2027-01-01 no cache served one,
// and a piece's first build took 562 s for 24 crates, 23 of them libraries its task had not touched.
//
// A CRATE WHOSE TESTS REACH IT THROUGH ANOTHER (538 T07): `lane_batch`'s end-to-end tests drive its run through the step of `lane_snapshot`,
// which is built on `lane_batch`'s library, not on its test program. With that library plain, 435 lines those tests run were listed as
// reached by none. So it is instrumented, for itself and for the crates built on it, which no cache serves then.
//
// HOW: cargo calls one wrapper for every crate (`RUSTC_WRAPPER`), which adds the flags to a compile of tests (`--test`) and hands the rest
// on as it is, to the wrapper an ordinary build has. A test program goes by the slot's wrapper alone: the cache keeps none, and the shared
// wrapper's one path for every tree would name its files from no root, where the report leaves out a crate's tests by their whole path.
// It is not told apart by cargo from an ordinary one, so the two never share a directory (`cover::cover_dir`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::super::shared::WRAPS;
use super::World;

// The flags `show-env` adds to RUSTFLAGS for coverage.
const COVERAGE_FLAGS: [&str; 3] = [
    "-C instrument-coverage",
    "--cfg=coverage",
    "--cfg=trybuild_no_target",
];
// The packages whose own tests reach their library through another crate, its library instrumented too, as a shell pattern. One named
// here changes the wrapper's text, so that what was built without it goes.
const THROUGH: &str = "karo_gate_lane_batch";
// What `show-env` names besides, for the report. In a build's environment the cache would put each in every key.
const OF_THE_REPORT: [&str; 3] = [
    "CARGO_LLVM_COV",
    "CARGO_LLVM_COV_SHOW_ENV",
    "CARGO_LLVM_COV_TARGET_DIR",
];
// The wrapper of the build in this environment; and, for the wrapper, the ones it hands a library's compile and a test program's on to.
const SCRIPT: &str = "KARO_COVER_WRAPPER";
const LIBRARIES: &str = "KARO_COVER_LIBRARIES";
const PROGRAMS: &str = "KARO_COVER_PROGRAMS";

// The coverage flags taken from `env`'s RUSTFLAGS into the wrapper of the coverage directory `work`. What else those hold is what
// `.cargo/config.toml` gives an ordinary build, so the variable goes whole and cargo reads the file. The wrapper is written where its text
// would change, and what was built under another text goes: cargo does not know a test program by its flags.
pub(in crate::rustc) fn tests_alone(env: &mut BTreeMap<String, String>, work: &Path) {
    let Some(flags) = env.remove("RUSTFLAGS") else {
        return;
    };
    let added: Vec<&str> = COVERAGE_FLAGS
        .into_iter()
        .filter(|f| flags.contains(f))
        .collect();
    let added = added.join(" ");
    let text = format!(
        r#"#!/bin/sh
for a; do
  if [ "$a" = --test ]; then
    exec ${PROGRAMS} "$@" {added}
  fi
done
case "$CARGO_PKG_NAME" in
  {THROUGH}) exec ${PROGRAMS} "$@" {added} ;;
esac
exec ${LIBRARIES} "$@"
"#,
    );
    let script = work.join("instrument.sh");
    if std::fs::read_to_string(&script).ok().as_deref() != Some(text.as_str()) {
        let _ = std::fs::remove_dir_all(work.join("target/debug"));
        let _ = std::fs::write(&script, &text);
        let _ =
            std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755));
    }
    env.insert(SCRIPT.to_owned(), script.display().to_string());
}

// The wrapper put before whatever the build `args` in `env` has, the shared cache's where the tree has it. After the slot is taken, which puts
// one there too.
pub(super) fn wrap(world: &World, args: &[String], env: &mut BTreeMap<String, String>) {
    let Some(script) = env.remove(SCRIPT) else {
        return;
    };
    let target = PathBuf::from(env.get("CARGO_TARGET_DIR").cloned().unwrap_or_default());
    let programs = env.get(WRAPS).cloned().unwrap_or_default();
    world.shared.wrap_in(world, &target, args, env);
    for name in OF_THE_REPORT {
        env.remove(name);
    }
    let libraries = env.insert(WRAPS.to_owned(), script).unwrap_or_default();
    env.insert(LIBRARIES.to_owned(), libraries);
    env.insert(PROGRAMS.to_owned(), programs);
}

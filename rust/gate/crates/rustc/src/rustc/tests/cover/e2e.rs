// The wrapper cargo calls in a coverage build, run (491 D4). No description stands in for it: that the shell reads the script and
// hands each compile on is the shell's to show.

use super::super::super::cover::instrument::tests_alone;
use super::scratch;
use std::collections::BTreeMap;

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache, COVERAGE_FLOOR_FULL.own_lines_own_tests.
// Catches a library instrumented, which no cache holds (538 T41); a test program that is not, or one handed to the libraries' wrapper, which
// shortens its paths, so that the report lists its tests' own lines; the library of a crate whose tests reach it through another left plain,
// so that lines its tests run are listed (538 T07); and a build with no wrapper of its own that compiles nothing.
#[test]
fn a_coverage_build_s_wrapper_instruments_the_test_programs_and_a_library_reached_through_another()
{
    let work = scratch("rustc-cover-wrapper-run");
    let flags = "-C link-arg=-fuse-ld=lld -C instrument-coverage --cfg=coverage";
    let mut env = BTreeMap::from([("RUSTFLAGS".to_owned(), flags.to_owned())]);
    tests_alone(&mut env, &work);
    // through sh, which reads the script: executing a file this test just wrote raced another test thread's fork, which held its write
    // handle open ("Text file busy")
    let said_of = |package: &str, [libraries, programs]: [&str; 2], words: &[&str]| {
        let mut call = std::process::Command::new("sh");
        call.arg(&env["KARO_COVER_WRAPPER"]).args(words);
        call.env("CARGO_PKG_NAME", package);
        call.env("KARO_COVER_LIBRARIES", libraries);
        call.env("KARO_COVER_PROGRAMS", programs);
        String::from_utf8(call.output().unwrap().stdout).unwrap()
    };
    let said = |by: [&str; 2], words: &[&str]| said_of("karo_os", by, words);
    let both = ["echo library", "echo program"];
    let library = said(both, &["rustc", "--crate-type", "lib"]);
    assert_eq!(library, "library rustc --crate-type lib\n");
    let through = said_of(
        "karo_gate_lane_batch",
        both,
        &["rustc", "--crate-type", "lib"],
    );
    let want = "program rustc --crate-type lib -C instrument-coverage --cfg=coverage\n";
    assert_eq!(through, want);
    let tests = said(both, &["rustc", "--test", "a b"]);
    let want = "program rustc --test a b -C instrument-coverage --cfg=coverage\n";
    assert_eq!(tests, want);
    assert_eq!(said(["", ""], &["echo", "x"]), "x\n");
}

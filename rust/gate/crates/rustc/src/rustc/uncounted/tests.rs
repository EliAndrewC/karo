use karo_os::tempdir::TempDir;

use super::super::unwired::plain;
use super::{of, THIN};

// What `of` finds in a crate of `files`, each a path and its text: the files by their paths in the crate, with the first words said of each.
fn found(files: &[(&str, &str)]) -> Vec<String> {
    let dir = TempDir::new("uncounted");
    for (path, text) in files {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    of(&dir.path().join("Cargo.toml"))
        .iter()
        .map(|(f, why)| {
            let short = f.strip_prefix(plain(dir.path())).unwrap();
            let said = why.split(" - ").next().unwrap();
            format!("{}: {}", short.display(), said.split(',').next().unwrap())
        })
        .collect()
}

// A source of `lines` lines of code, with comments and blank lines that are none.
fn code(lines: usize) -> String {
    format!(
        "// a program\n\n/* of\nlines */\n{}",
        "fn f() {}\n".repeat(lines)
    )
}

// Catches `hamlet.rs`'s fault let through: a program's logic in the binary itself, in a file only the binary names, or in a binary that
// stands where the manifest alone says; and a thin main, or the library's own length, refused.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_binary_past_a_thin_main_is_found_wherever_its_lines_stand() {
    let (thin, thick) = (code(THIN), code(THIN + 1));
    let got = found(&[
        ("Cargo.toml", "[lib]\npath = \"src/lib.rs\"\n[[bin]]\nname = \"far\"\npath = \"far/run.rs\"\n[[bin]]\nname = \"main\"\npath = \"src/main.rs\"\n"),
        ("src/lib.rs", &code(THIN * 3)),
        ("src/main.rs", &thin),
        ("src/bin/fits.rs", &thin),
        ("src/bin/long.rs", &thick),
        ("src/bin/parts/main.rs", "mod part;\nfn main() {}\n"),
        ("src/bin/parts/part.rs", &code(THIN - 1)),
        ("far/run.rs", &thick),
    ]);
    let past = format!("a binary of {} lines of code", THIN + 1);
    let want = ["far/run.rs", "src/bin/long.rs", "src/bin/parts/main.rs"];
    assert_eq!(got, want.map(|f| format!("{f}: {past}")));
}

// Catches F538 trial 2's fault let through (a test written under `tests/`, which ran nothing for the count), and a library's own `tests`
// module taken for one.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn an_integration_test_is_found_and_a_library_s_test_module_is_not() {
    let got = found(&[
        (
            "Cargo.toml",
            "[[test]]\nname = \"far\"\npath = \"far/it.rs\"\n",
        ),
        ("src/lib.rs", "#[cfg(test)]\nmod tests;\n"),
        ("src/tests.rs", "mod deep;\n"),
        ("src/tests/deep.rs", "#[test]\nfn t() {}\n"),
        ("tests/it.rs", "#[test]\nfn t() {}\n"),
        ("tests/data.txt", "no source\n"),
        ("far/it.rs", "#[test]\nfn t() {}\n"),
    ]);
    let want = ["far/it.rs", "tests/it.rs"];
    assert_eq!(got, want.map(|f| format!("{f}: an integration test")));
}

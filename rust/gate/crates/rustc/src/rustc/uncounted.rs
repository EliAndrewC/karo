// CODE AND TESTS THE COVERAGE RUN CANNOT COUNT ARE REFUSED. It builds a crate's library and that library's tests alone (`cover.rs`,
// `--lib`), so a binary's own lines stand in no report, and a test in a `tests/` directory runs no line for the count: a program of 242
// lines stood so (2026-12-22), and a builder waited out a coverage run to learn that the test it had written counted for nothing
// (2026-12-31).
//
// Before a run of tests, of the compile alone or of the coverage asks for a build, each of its crates is asked two things. Is each of
// its binaries a thin main - at most `THIN` lines of code, comments and blank lines left out, over every file its root names? And does it
// hold no integration test? A thin main hands its words to the library and prints the answer, so what it leaves uncounted decides nothing.
//
// NOT SEEN: an example, a bench and a `build.rs`, of which none stood on 2027-01-01; a test inside a thin main.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_rustc_base::{blanked, declared_paths, rust_sources};

use super::unwired::{opened, plain};
use super::World;
use crate::Reply;

// The most lines of code a binary may hold. A GUESS: the largest that stood on 2027-01-01, `rust/guard/src/main.rs`, held 37.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
const THIN: usize = 40;

// The roots of the crate's binaries: `src/main.rs`, each program of `src/bin/`, and each `[[bin]]`'s `path`.
fn binaries(dir: &Path, told: &str) -> Vec<PathBuf> {
    let bin = dir.join("src/bin");
    let mut roots = Vec::new();
    rust_sources(&bin, &mut roots);
    roots.retain(|f| {
        let up = f.parent();
        up == Some(&bin) || (f.ends_with("main.rs") && up.and_then(Path::parent) == Some(&bin))
    });
    roots.push(dir.join("src/main.rs"));
    roots.extend(declared_paths(told, "[[bin]]").map(|p| plain(&dir.join(p))));
    roots.retain(|f| f.is_file());
    roots.sort();
    roots.dedup();
    roots
}

// The lines of code of the program whose root is `root`, those of the modules it names itself among them.
fn code_lines(root: &Path) -> usize {
    let lines = |file: &PathBuf| {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let code = blanked(&text);
        code.lines().filter(|l| !l.trim().is_empty()).count()
    };
    opened(root).iter().map(lines).sum()
}

// The files of `manifest`'s crate that the coverage run cannot count, each with its reason.
fn of(manifest: &Path) -> Vec<(PathBuf, String)> {
    let dir = plain(manifest.parent().unwrap_or(Path::new("")));
    let told = std::fs::read_to_string(manifest).unwrap_or_default();
    let thick = binaries(&dir, &told).into_iter().filter_map(|root| {
        let lines = code_lines(&root);
        (lines > THIN).then(|| {
            (root, format!("a binary of {lines} lines of code, past a thin main's {THIN} - move what it decides into the crate's library, with its tests"))
        })
    });
    let mut tests = Vec::new();
    rust_sources(&dir.join("tests"), &mut tests);
    tests.extend(declared_paths(&told, "[[test]]").map(|p| plain(&dir.join(p))));
    tests.sort();
    tests.dedup();
    let why = "an integration test, which runs no line for the count - move it into the library, as a `#[cfg(test)]` module under `src/`";
    thick
        .chain(tests.into_iter().map(|f| (f, why.to_owned())))
        .collect()
}

// The refusal of a run over `crates` where one holds such a file, for the commands that run its tests, stand in for them or count them.
pub(super) fn refused<'a>(
    world: &World,
    cmd: &str,
    crates: impl Iterator<Item = &'a PathBuf>,
) -> Option<Reply> {
    if !["test", "check", "cover"].contains(&cmd) {
        return None;
    }
    let root: &Path = &world.root;
    let mut named = String::new();
    for (file, why) in crates.flat_map(|m| of(m)) {
        let short = file.strip_prefix(root).unwrap_or(&file);
        let _ = writeln!(named, "  {}: {why}", short.display());
    }
    (!named.is_empty()).then(|| Reply {
        stdout: String::new(),
        stderr: format!("rust-checks: the coverage run counts a crate's library and its tests alone, so it cannot count these files:\n{named}"),
        code: 1,
    })
}

#[cfg(test)]
mod tests;

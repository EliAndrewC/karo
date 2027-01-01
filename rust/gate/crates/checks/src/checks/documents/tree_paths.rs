// No crate under `rust/` compiles the path of its own tree in, but in its tests.
//
// The directory cargo gives the compiler for a package, read by `env!`, and its like are words of the tree a crate is built in. The shared compiler cache keeps a crate that holds one
// apart for each tree, and a crate built on it has that library's bytes in its own key, so all above it are compiled again in every tree.
// On 2026-12-29 one such line, in the lowest shared crate, took the share served from 95% to 3% for six hours.
//
// Read from the sources, so that it is refused before a tree is slowed by it. Passed over: a test's file, a `#[cfg(test)]` module and the
// files one declares. A module compiled for the `testkit` feature is in the library, and is judged. NOT SEEN: such a path that a macro puts
// together, or one a `build.rs` hands on.
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_rustc_base::uncommented;

use super::constant_tiers::{sources, without_tests};
use super::{re, read, rel};

static PATH: LazyLock<Regex> =
    LazyLock::new(|| re(r#"\benv!\s*[(\[{]\s*"(CARGO_MANIFEST_(?:DIR|PATH)|OUT_DIR)""#));
// A module that a `#[cfg(test)]` declares in a file of its own.
static TESTS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?m)^\s*#\[cfg\(test\)\]\s+(?:(?:#\[|//)[^\n]*\s+)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;",
    )
});

// Where the modules that `file` declares stand, each without its ending.
fn folder(file: &Path) -> PathBuf {
    let rooted = ["lib.rs", "main.rs", "mod.rs"];
    if rooted.iter().any(|r| file.ends_with(r)) {
        file.with_file_name("")
    } else {
        file.with_extension("")
    }
}

// The code outside tests of each source under the tree's `rust/` that `holds` finds something in, comments and test blocks blanked, each line
// where it was; none where there is no source at all.
pub(super) fn library(root: &Path, holds: &Regex) -> Option<Vec<(String, String)>> {
    let mut files = Vec::new();
    sources(&root.join("rust"), &mut files);
    if files.is_empty() {
        return None;
    }
    let texts: Vec<(PathBuf, String)> = files
        .into_iter()
        .map(|f| {
            let text = read(&f);
            (f, text)
        })
        .collect();
    let of_tests: Vec<PathBuf> = texts
        .iter()
        .flat_map(|(f, text)| {
            let named = TESTS.captures_iter(text).map_while(Result::ok);
            named.map(|m| folder(f).join(&m[1]))
        })
        .collect();
    // a module's file and those below it, `a.rs` and `a/b.rs`
    let tests = |file: &Path| {
        let mut of = of_tests.iter();
        of.any(|t| file.with_extension("") == *t || file.starts_with(t))
    };
    // few files hold one, and those alone are read past their comments, which costs far more
    let held = texts
        .iter()
        .filter(|(file, text)| holds.is_match(text).unwrap_or(true) && !tests(file));
    Some(
        held.map(|(file, text)| (rel(file, root), without_tests(&uncommented(text))))
            .collect(),
    )
}

// What a scan of [`library`]'s code says where there is none.
pub(super) const NO_SOURCE: &str =
    "no Rust source found under rust/ - the repository root resolved wrong";

// The scan: every such path under the tree's `rust/`.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let Some(held) = library(root, &PATH) else {
        return vec![NO_SOURCE.to_owned()];
    };
    let mut out = Vec::new();
    for (file, code) in held {
        for m in PATH.captures_iter(&code).map_while(Result::ok) {
            let at = m.get(0).map_or(0, |all| all.start());
            let line = code[..at].matches('\n').count() + 1;
            out.push(format!(
                "{file}:{line}: {} compiled in outside a test makes another library of this crate in every tree, so the shared compiler cache \
                 serves neither it nor what is built on it - fix: take the directory from the caller (a test hands over its own \
                 `env!`), or find it as the code runs",
                &m[1]
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests;

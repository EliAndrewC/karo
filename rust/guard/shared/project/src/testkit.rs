// A made-up project for the tests of the tools, so that they pass in any repository and hold no project's names: [`shop`] gives it to a
// test in place of the project whose tree the test runs in. Nothing but a test asks for it.

use std::cell::Cell;
use std::path::Path;
use std::sync::OnceLock;

use serde_json::Value;

use super::build::Build;
use super::Names;

// The shop's names.
const SHOP: &str = r#"
[folders]
data = "ledgers"
data-before = "old/ledgers"
guards = "rust/shop/guards"

[files]
shared-sheet = "SHOP-CLAIMS.md"
section-words = ".tooling/logs/shop-words.jsonl"
triage-skips = ".tooling/logs/shop-skips.jsonl"
attempts-log = "notes/shop-attempts.jsonl"
claims-index = "docs/generated/shop-index.json"
claims-pages = "docs/generated/shop-pages.json"
deferred = "rust/shop/claims-deferred.json"
budget-table = "rust/shop/budgets.json"
budget-runs = ".tooling/logs/shop-runs"

[lists]
tools = ["rust/shop"]
guard-libraries = ["rust/shop/shared"]
logs = [".tooling/logs/shop-words.jsonl", ".tooling/logs/shop-skips.jsonl", ".tooling/logs/shop-runs"]
kept-as-tested = ["figures.md", "measurements.json"]
settings-moved = ["rust/shop/claims-deferred.json", "rust/shop/budgets.json"]
tree-records = ["shop-searched.json"]
stages = ["now", "bakery"]
run-through-make = ["shop bake = loaves"]
compiling-targets = ["loaves"]
minutes-docs = ["price-list"]
drawing-targets = ["loaves"]
page-check-targets = ["price-check"]
procedures = ["baking.md"]
deleted-code = []
"#;

// The `build.toml` of a made-up project in Rust, for a test's scratch repository whose checks ask what its files are.
pub const BUILD: &str = r#"
[package]
marker = "Cargo.toml"
line = "[package]"

[kinds]
code = [".rs"]
other = ["docs/", "specs/", "tests/fixtures/", ".md", ".json", ".toml", ".tsv", ".txt", ".lock", ".sh", "Makefile"]
tests = ["tests/", "tests.rs", "_tests.rs"]
comment = "//"

[commands]
test = "scripts/gates/karo-gate.sh rust test"
"#;

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
}

// From here to the end of the test's thread, [`super::here`] answers with the shop's names. A thread or a program the test starts is given
// none of them.
#[expect(
    clippy::must_use_candidate,
    reason = "called for what it sets up, its answer read by the callers that need it"
)]
pub fn shop() -> &'static Names {
    OPEN.set(true);
    names()
}

// Whether this thread works for the shop.
pub(super) fn open() -> bool {
    OPEN.get()
}

pub(super) fn names() -> &'static Names {
    static NAMES: OnceLock<Names> = OnceLock::new();
    NAMES.get_or_init(|| Names::read(SHOP).unwrap_or_else(|why| unreachable!("{why}")))
}

// What the shop says of its build.
pub(super) fn build() -> Build {
    Build::read(BUILD, Path::new("")).unwrap_or_else(|why| unreachable!("{why}"))
}

// The names that the tools still spell out though the thing itself stands in the project that is parted from them, by their kind.
pub const ELSEWHERE: &str = ".settings/split/elsewhere.json";

// Those of the kind `kind`, for a test that holds a list of the tools against its tree: one of them may be missing there, any other name
// not. None where the file does not read, so that the test then names each that is missing.
//
// `within` is a directory of the tree, the asking test's own package's as cargo names it to the compiler. Never this crate's: a path compiled in
// here made every tree's library of it another, and with it all that are built on it, so that the shared compiler cache served none of them.
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
#[must_use]
pub fn elsewhere(within: &str, kind: &str) -> Vec<String> {
    let mut above = Path::new(within).ancestors().map(|d| d.join(ELSEWHERE));
    let file = above.find(|f| f.is_file()).unwrap_or_default();
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let all: Value = serde_json::from_str(&text).unwrap_or_default();
    let names = all[kind].as_array().into_iter().flatten();
    names.filter_map(Value::as_str).map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::{elsewhere, shop};
    use crate::{here, Kept};

    // Catches the shop's names reaching the tests beside the one that asked for them, in a value kept for the whole process too.
    #[test]
    fn the_shop_is_one_test_s_alone() {
        static DATA: Kept<Option<&str>> = Kept::new(|| here().folder("data"));
        let own = *DATA;
        shop();
        assert_eq!(
            (*DATA, here().folder("data")),
            (Some("ledgers"), Some("ledgers"))
        );
        let beside = std::thread::spawn(|| *DATA).join().unwrap();
        assert_eq!(beside, own);
    }

    // Catches the list of names that stand elsewhere unread, or a kind the tests ask for gone from it; and the tree not taken from the caller.
    // Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
    #[test]
    fn the_names_that_stand_elsewhere_are_read_by_kind() {
        let own = env!("CARGO_MANIFEST_DIR");
        for kind in ["agents", "knobs", "question lists", "targets", "verbs"] {
            assert!(!elsewhere(own, kind).is_empty(), "{kind}");
        }
        assert!(elsewhere(own, "no such kind").is_empty());
        assert!(elsewhere("/nowhere", "verbs").is_empty());
    }
}

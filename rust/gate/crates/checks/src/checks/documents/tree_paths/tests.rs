use super::scan;
use crate::checks::tests::put;

// Catches the line of 2026-12-29 let through, in a `testkit` module, and one split over lines or in a crate's root; and a test's own path
// refused: in its file, its block, a module only tests declare and what stands below that, or a comment.
// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
#[test]
fn a_tree_s_path_is_refused_in_a_library_and_let_be_in_its_tests() {
    let dir = crate::checks::scratch("tree-paths");
    assert!(scan(&dir)[0].starts_with("no Rust source found"));
    let name = ["CARGO_MANIFEST", "DIR"].join("_");
    let path = format!("const A: &str = env!(\"{name}\");\n");
    let root = "#[cfg(test)]\nmod dry;\n#[cfg(any(test, feature = \"testkit\"))]\npub mod testkit;\nconst O: &str =\n    env!(\n  \"OUT_DIR\");\n";
    put(&dir, "rust/a/src/lib.rs", root);
    put(&dir, "rust/a/src/testkit.rs", &path);
    for file in ["dry.rs", "dry/base.rs", "x/tests.rs"] {
        put(&dir, &format!("rust/a/src/{file}"), &path);
    }
    let own = format!("// {path}#[cfg(test)]\nmod tests {{\n    {path}}}\n#[cfg(test)]\n// why\npub(crate) mod held;\n");
    put(&dir, "rust/a/src/x.rs", &own);
    put(&dir, "rust/a/src/x/held.rs", &path);
    let said = scan(&dir);
    let at: Vec<&str> = said
        .iter()
        .filter_map(|l| Some(l.split_once(" compiled in")?.0))
        .collect();
    let kit = format!("rust/a/src/testkit.rs:1: {name}");
    let want = ["rust/a/src/lib.rs:6: OUT_DIR", &kit];
    assert_eq!(at, want);
}

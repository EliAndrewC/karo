// The names compiled into the tools, held to those the project gives.

use std::path::Path;

use crate::text::own;
use crate::{Names, FILE};

// The project's lists that no tool falls back on: read by `list` or `list_kept`, or by the shell. A list read by `list_or_own` belongs in
// `built-in.toml` instead.
const NO_FALLBACK: [&str; 6] = [
    "compilers",
    "container-programs",
    "files-elsewhere",
    "gated-route-gates",
    "page-check-crates",
    "sync-in-targets",
];

// Catches a name changed in one of the two files alone, and a new list that a project without it would read as empty with nobody told.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
#[test]
fn what_is_built_in_is_what_the_project_gives() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let mut given = Names::read(&std::fs::read_to_string(root.join(FILE)).unwrap()).unwrap();
    let tables = ["branches", "landing-run", "lists", "subjects"];
    given.tables.retain(|t, _| tables.contains(&t.as_str()));
    let lists = given.tables["lists"].as_object_mut().unwrap();
    lists.retain(|key, _| !NO_FALLBACK.contains(&key.as_str()));
    assert_eq!(own().tables, given.tables, "built-in.toml and names.toml");
}

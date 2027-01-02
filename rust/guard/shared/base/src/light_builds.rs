// The make targets a light builder's tree refuses, where nothing compiles ([`karo_text::builder_pool::is_light`]). The guard on a builder's
// commands refuses them (`rust/guard/builders/src/guards/builder_confine_hooks/light.rs`, whose test holds the list to the Makefile),
// and the brief's tests hold what a light tree's brief and checklists name against it
// (`rust/gate/crates/task_brief/src/builder_brief/tests/light.rs`). Both read this one list, or a builder could be sent to a command
// that is then refused.

// The make targets that build: a recipe that runs a compiling step of `karo-gate rust`, an engine, the hook suites or cargo itself, or a
// target that runs one of those. `builder-checks` and `format` are not among them: the first compiles nothing over comments and documents.
// Nor is `comment-form-fix`, whose `rust base` prints a commit, or `guard-messages`, whose suite runs there on develop's kept guard
// (`tests/hooks/guard-shim.sh`).
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there
pub static BUILDS: karo_project::Kept<Vec<&str>> = karo_project::Kept::new(|| {
    let mut all = vec![
        karo_project::text("{checks.drawn-programs}"),
        "counters-inert",
        "crate-checks",
        "done",
        "hooks-changed",
        "hooks-test",
        "idle-tests",
        "lint-changed",
        "lint-fix",
        "quick",
        "rust-changed",
        "rust-compiles",
        "rust-fill",
        "rust-recheck",
        "rust-test",
        "static",
        "test-times",
        "under-load",
    ];
    // those of the project's own make files
    all.extend(karo_project::here().list_or_own("compiling-targets"));
    all
});

#[cfg(test)]
mod tests {
    // Would catch the list a light tree refuses by lost a target that compiles, or given one that does not.
    // Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
    #[test]
    fn the_targets_that_build_are_listed() {
        assert!(super::BUILDS.contains(&"rust-test"));
        assert!(!super::BUILDS.contains(&"builder-checks"));
    }
}

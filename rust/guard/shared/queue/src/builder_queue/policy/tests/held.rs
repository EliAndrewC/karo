// A task is checked against EVERY held tree by the paths its box line names, so that no two tasks edit one crate in parallel.

use super::*;
use crate::builder_queue::policy::awaits::{awaits, Awaits};
use crate::builder_queue::policy::held::{named, named_in, ruled, written_in, Crates};

const FAITHFUL: &str = "## Review history\n\n- 2026-12-01, round 1: FAITHFUL.\n";

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn an_unlisted_task_whose_paths_a_held_tree_touches_is_held_back() {
    let (_dir, clone) = world("held", "");
    answered(&clone);
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T12 [bugfix] [touches: rust/guard/shared/records/src/tree/walk.rs] the walk\n- [ ] T13 [bugfix] [touches: rust/guard/shared/records/src/tree*] the shell walk\n- [ ] T14 [bugfix] [touches: docs/guards.md] a doc\n- [ ] T15 plain work naming no path\n- [ ] T16 [touches: rust/gate/crates/task/src/builder_tree.rs] the brief's tree\n- [ ] T17 [touches: rust/guard/shared2/src/x.rs] a sibling crate\n");
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T533 [touches: rust/gate/crates/task/src/a.rs] a command\n- [ ] T301 [touches: rust/guard/shared/] the shared crates\n");
    let at = |b: &str| {
        clone
            .join(".worktrees")
            .join(b)
            .to_string_lossy()
            .into_owned()
    };
    karo_text::builder_pool::write(
        &clone.join(".git"),
        &[
            tree(&at("b0"), "461", &["T76"]),
            tree(&at("b1"), "9101", &["T12"]),
            tree(&at("b2"), "462", &["T533"]),
            tree(&at("b3"), "", &[]),
        ],
    )
    .unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    // T13 shares the crate rust/guard/shared/records with T12's tree, T16 the crate rust/gate/crates/task with T533's
    // tree
    for gone in ["9101 T13", "9101 T16", "9101 T12"] {
        assert!(!all.contains(&gone.to_owned()), "{gone}: {all:?}");
    }
    // a doc, a line naming no path and a crate that only begins with the same letters overlap nothing
    for kept in ["9101 T14", "9101 T15", "9101 T17"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    // 462 T301 names the folder that holds T12's crate
    assert!(!all.contains(&"462 T301".to_owned()), "{all:?}");
    // each held back is said, with the tree it overlaps
    let why = |n: &str| r.passed.iter().find(|p| p.name == n).map(|p| p.why.clone());
    assert_eq!(
        why("9101 T13").as_deref(),
        // the path comes from the task's own line, so the reason says how to free a path named only as evidence
        Some("overlaps 9101 T12's held tree at rust/guard/shared/records, a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)")
    );
    assert_eq!(
        why("462 T301").as_deref(),
        Some("overlaps 9101 T12's held tree at rust/guard/shared, a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)")
    );
    // and read back to the task that holds it
    for n in ["9101 T13", "462 T301"] {
        let on = awaits("9101", &why(n).unwrap());
        assert_eq!(on, Awaits::Tasks(vec!["9101 T12".to_owned()]), "{n}");
    }
    assert!(
        why("9101 T14").is_none() && why("9101 T12").is_none(),
        "{:?}",
        r.passed
    );
    // T12's tree released: T13 and T301 are offered again
    karo_text::builder_pool::write(
        &clone.join(".git"),
        &[
            tree(&at("b0"), "461", &["T76"]),
            tree(&at("b2"), "462", &["T533"]),
        ],
    )
    .unwrap();
    let all = names(&ranked(&clone, "").work);
    for back in ["9101 T13", "9101 T12", "462 T301"] {
        assert!(all.contains(&back.to_owned()), "{back}: {all:?}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_line_s_paths_are_its_crates_and_its_other_repository_paths() {
    karo_project::testkit::shop();
    assert_eq!(
        named("- [ ] T1 fix (rust/guard/shared/records/src/tree*), `docs/guards.md`; rust/gate/crates/task/tests/a.rs and scripts/x.sh/ and the rest"),
        [
            "rust/guard/shared/records",
            "docs/guards.md",
            "rust/gate/crates/task",
            "scripts/x.sh"
        ]
    );
    assert!(named("- [ ] T2 no path at all, rust/ alone").is_empty());
    assert_eq!(
        named("- [ ] T2 the types (ledgers/buildings/types.json)"),
        ["ledgers/buildings/types.json"]
    );
    // a setting by either of its folder's names is one path
    assert_eq!(
        named("- [ ] T7 .settings/knobs.json/ and docs/settings/knobs.json"),
        [".settings/knobs.json"]
    );
    // a dated measurement is cited, never edited; any other record is a file as the rest are
    assert_eq!(
        named("- [ ] T3 docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-21/test-census/tests.tsv, .tooling/logs/guard-messages.tsv and F451/measurements/2026-12-21/x.md and specs/open/features/451-x/measurements/2026-12-21/x.md"),
        [".tooling/logs/guard-messages.tsv"]
    );
    // a hidden folder keeps the dot its name opens with, whatever quotes it; an ellipsis before a path is no part of it
    assert_eq!(
        named("- [ ] T3 (`.claude/agents/builder.md`), .tooling/affects.json's rows and ...docs/guards.md."),
        [
            ".claude/agents/builder.md",
            ".tooling/affects.json",
            "docs/guards.md"
        ]
    );
    // a possessive and a line number are no part of a path
    assert_eq!(
        named("- [ ] T4 docs/process/container.md's rule, `docs/process/performance-checklist.md`'s table, tests/gate/test_map_vocabulary.py:44 and scripts/gates/codeid.py\u{2019}s"),
        [
            "docs/process/container.md",
            "docs/process/performance-checklist.md",
            "tests/gate/test_map_vocabulary.py",
            "scripts/gates/codeid.py"
        ]
    );
    // a `rust/` path above any crate's `src/` or `tests/` stands as written
    assert_eq!(
        named("- [ ] T6 rust/Cargo.toml and rust/guard/shared"),
        ["rust/Cargo.toml", "rust/guard/shared"]
    );
    // without the clone's crates read, a Rust name names nothing
    assert!(named("- [ ] T5 shared::tree's walk, tree/quoted.rs").is_empty());
}

// A line's bracketed labels name no path: two lines of the kind `docs/tooling` would otherwise overlap at `docs/tooling`.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_line_s_bracketed_labels_name_no_path() {
    for labels in [
        "[kind: docs/tooling]",
        "[bugfix] [kind: docs/map] [procedure: docs/x]",
        "(moved from 477 T241) [benefit: 40 min/day, F491/measurements/2026-12-16/test-speed/]",
        "a line quoting `[kind: docs/tooling]`, then",
    ] {
        assert_eq!(
            named(&format!("- [ ] T1 {labels} scripts/x.sh")),
            ["scripts/x.sh"],
            "{labels}"
        );
    }
    // a bracket that is no label, or never closes, keeps its paths
    for kept in [
        "[docs/a.md]",
        "[see docs/a.md]",
        "x[kind: docs/a.md]",
        "[: docs/a.md]",
        "[kind: docs/a.md",
    ] {
        assert_eq!(named(&format!("- [ ] T1 {kept}")), ["docs/a.md"], "{kept}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn two_tasks_of_one_kind_that_share_no_path_do_not_overlap() {
    let (_dir, clone) = world("held-kind", "");
    answered(&clone);
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T12 [kind: docs/tooling] [touches: docs/a.md] a guide\n- [ ] T34 [kind: docs/tooling] [touches: docs/b.md] another\n- [ ] T35 [kind: docs/tooling] [touches: docs/a.md] the first again\n");
    let b1 = clone.join(".worktrees/b1").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&b1, "9101", &["T12"])]).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(all.contains(&"9101 T34".to_owned()), "{all:?}");
    assert!(!all.contains(&"9101 T35".to_owned()), "{all:?}");
}

// A clone whose `rust/` holds the shared crate, the task crate, a workspace, four crates each called `c`, a build's `target/`
// and a hidden directory.
fn crates_world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("held-{tag}"));
    let clone = dir.join("c");
    put(
        &clone.join("rust/guard/shared/Cargo.toml"),
        "[package]\nname = \"karo_shared\"\n\n[dependencies]\nname = \"not this\"\n",
    );
    for f in ["tree.rs", "tree/quoted.rs", "tree/bind.rs", "lib.rs"] {
        put(&clone.join("rust/guard/shared/src").join(f), "");
    }
    put(
        &clone.join("rust/gate/crates/task/Cargo.toml"),
        "[package]\nname = \"karo-gate-task\"\n",
    );
    put(&clone.join("rust/gate/crates/task/src/builder_tree.rs"), "");
    put(&clone.join("rust/gate/crates/task/src/tree.rs"), "");
    put(
        &clone.join("rust/Cargo.toml"),
        "[workspace]\nmembers = []\n",
    );
    for n in ["p1", "p2", "p3", "p4"] {
        put(&clone.join(format!("rust/{n}/c/Cargo.toml")), "[package]\n");
        put(&clone.join(format!("rust/{n}/c/src/lib.rs")), "");
    }
    put(&clone.join("rust/target/debug/x/src/quoted.rs"), "");
    put(&clone.join("rust/.hidden/src/quoted.rs"), "");
    (dir, clone)
}

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_line_s_rust_names_are_the_crates_they_name() {
    karo_project::testkit::shop();
    let (_dir, clone) = crates_world("names");
    let crates = Crates::read(&clone);
    let shared = ["rust/guard/shared"];
    let both = ["rust/gate/crates/task", "rust/guard/shared"];
    // a module path, a relative file, a bare file
    let t14 =
        "- [ ] T14 (462 T134) shared::tree's walk reads the `<` and `>` of a `[[ ... ]]` test";
    assert_eq!(named_in(t14, &crates), shared);
    let t37 =
        "- [ ] T37 shared::tree's nesting quote scan (tree/quoted.rs nested_spans, Nest::sub)";
    assert_eq!(named_in(t37, &crates), shared);
    assert_eq!(
        named_in("- [ ] T19 bind.rs replaced() drops it", &crates),
        shared
    );
    // a build's target and a hidden directory are never read
    assert_eq!(named_in("- [ ] T9 quoted.rs", &crates), shared);
    // a crate by its package's name, with or without its prefix, or by its directory's
    assert_eq!(
        named_in(
            "- [ ] T1 crate::gate_task::x and karo_shared::tree",
            &crates
        ),
        both
    );
    assert_eq!(
        named_in("- [ ] T2 task::builder_tree, tree/bind.rs", &crates),
        both
    );
    // a module path no crate is called by, read as its file
    assert_eq!(named_in("- [ ] T3 tree::quoted", &crates), shared);
    assert_eq!(named_in("- [ ] T3 src::tree and tree.rs", &crates), both);
    // a name too common, or naming nothing, names no crate
    let none =
        "- [ ] T6 lib.rs, c::lib, c::crate, c::, crate::self, std::fs, /abs/x.rs, a.rs, debug::x";
    assert!(named_in(none, &crates).is_empty());
    // a clone with no rust/ reads no crates
    assert!(named_in(t14, &Crates::read(&clone.join("none"))).is_empty());
}

// An old line's `shared::<module>` names the piece of the split shared crate that holds the module. `lane` is the directory name of
// both a shared piece and a gate crate.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn an_old_line_s_shared_module_is_the_piece_that_holds_it() {
    let dir = TempDir::new("held-pieces");
    let clone = dir.join("c");
    for (at, name, files) in [
        (
            "guard/shared/records",
            "karo_records",
            &["tree.rs", "tree/quoted.rs"][..],
        ),
        (
            "guard/shared/lane",
            "karo_lane",
            &["tiers.rs", "lane_log.rs"][..],
        ),
        (
            "guard/shared/set_down",
            "karo_set_down",
            &["guards/set_down_hooks.rs"][..],
        ),
        (
            "gate/crates/lane",
            "karo_gate_lane",
            &["tree.rs", "tiers.rs"][..],
        ),
    ] {
        let at = clone.join("rust").join(at);
        put(
            &at.join("Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\n"),
        );
        for f in files {
            put(&at.join("src").join(f), "");
        }
    }
    let crates = Crates::read(&clone);
    for (word, want) in [
        ("shared::tree's", "rust/guard/shared/records"),
        ("karo_shared::tree::quoted", "rust/guard/shared/records"),
        ("crate::shared::tiers", "rust/guard/shared/lane"),
        (
            "shared::guards::set_down_hooks",
            "rust/guard/shared/set_down",
        ),
        ("karo_lane::lane_log", "rust/guard/shared/lane"),
        // the gate's crate is the one a line calls `lane`
        ("lane::run", "rust/gate/crates/lane"),
    ] {
        let line = format!("- [ ] T1 {word} reads it");
        assert_eq!(named_in(&line, &crates), [want], "{word}");
    }
    for word in ["shared::no_such", "shared::guards", "shared::"] {
        let line = format!("- [ ] T1 {word} reads it");
        assert!(named_in(&line, &crates).is_empty(), "{word}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn an_unlisted_task_naming_its_crate_by_a_rust_name_is_held_back() {
    let (_dir, clone) = world("held-rust", "");
    answered(&clone);
    let (_crates, built) = crates_world("ranked");
    std::fs::rename(built.join("rust"), clone.join("rust")).unwrap();
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T14 [touches: shared::tree] the walk reads the `<` and `>` of a test\n- [ ] T37 [touches: tree/quoted.rs] the nesting quote scan\n- [ ] T15 plain work naming no path\n");
    let at = |b: &str| {
        clone
            .join(".worktrees")
            .join(b)
            .to_string_lossy()
            .into_owned()
    };
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&at("b1"), "9101", &["T14"])])
        .unwrap();
    let all = names(&ranked(&clone, "").work);
    // neither task's `touches` names a repository path: only the crate behind their Rust names shows that T37 clashes with T14's tree
    assert!(!all.contains(&"9101 T37".to_owned()), "{all:?}");
    assert!(all.contains(&"9101 T15".to_owned()), "{all:?}");
}

// A held tree whose task lines name no path and no Rust name the crates resolve is read by the crates its brief named (`make
// builder-brief CRATE=`, kept on its registry entry), so work on those crates is held back.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_held_tree_whose_line_names_nothing_is_read_by_its_brief_s_crates() {
    let (_dir, clone) = world("held-brief", "");
    answered(&clone);
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T12 [bugfix] [touches: rust/guard/shared/records/src/tree/walk.rs] the walk\n- [ ] T14 [touches: docs/guards.md] a doc\n- [ ] T15 plain work naming no path\n");
    let common = clone.join(".git");
    let b1 = clone.join(".worktrees/b1");
    karo_text::builder_pool::write(&common, &[tree(&b1.to_string_lossy(), "9101", &["T15"])])
        .unwrap();
    // T15's line names nothing: only its brief's crates show that T12 clashes with its tree
    let crates = ["rust/guard/shared".to_owned()];
    karo_text::builder_pool::set_crates(&common, &b1, &crates).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(!all.contains(&"9101 T12".to_owned()), "{all:?}");
    assert!(all.contains(&"9101 T14".to_owned()), "{all:?}");
    // with no crates kept, the line is all there is
    karo_text::builder_pool::set_crates(&common, &b1, &[]).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(all.contains(&"9101 T12".to_owned()), "{all:?}");
}

// A `[blocking]` or `[detection]` task must not be left out of every offer because its line and a held tree's each cite a file of
// the same crate, which neither edits. Here both cite the checks crate.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn an_unlisted_blocking_or_detection_task_is_never_held_back_by_a_path_its_line_cites() {
    let (_dir, clone) = world("held-blocking", "");
    answered(&clone);
    for f in [
        "checks/Cargo.toml",
        "checks/src/checks/documents/regex_scans.rs",
        "checks/src/checks/documents/item_labels.rs",
        "measure_lane/Cargo.toml",
    ] {
        put(&clone.join("rust/gate/crates").join(f), "");
    }
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    let cites = "[touches: rust/gate/crates/measure_lane/src/measure/slot_tell/contents.rs, rust/gate/crates/checks/src/checks/documents/regex_scans.rs] a scan";
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), format!("- [ ] T24 [touches: rust/gate/crates/checks/src/checks/documents/item_labels.rs] slow tests\n- [ ] T49 [blocking] {cites}\n- [ ] T50 [detection] {cites}\n- [ ] T51 [bugfix] {cites}\n"));
    let at = clone.join(".worktrees/b2").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&at, "9101", &["T24"])]).unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    for kept in ["9101 T49", "9101 T50"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    // a task of no such class is held back
    let why = |n: &str| {
        r.passed
            .iter()
            .find(|p| p.name == n)
            .map(|p| p.why.as_str())
    };
    let said = why("9101 T51").unwrap_or_default();
    assert!(
        said.starts_with("overlaps 9101 T24's held tree at rust/gate/crates/checks"),
        "{said}"
    );
}

// A task that is a file of its own is held to what it says it touches, never to a path its prose gives as an example.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_task_file_s_touches_are_its_paths_and_its_prose_names_none() {
    let line = |touches: &str| {
        format!("- [ ] T12 [bugfix] [touches: {touches}] as in rust/gate/crates/plan/src/x.rs")
    };
    let paths = named(&line("rust/guard/shared/records/src/a.rs, docs/guards.md"));
    assert_eq!(paths, ["rust/guard/shared/records", "docs/guards.md"]);
    assert!(named(&line("none")).is_empty());
    // a feature's file by its number, in what it touches and in a line's prose
    assert_eq!(named(&line("F498/plan.md")), ["F498/plan.md"]);
    assert_eq!(
        named("- [ ] T1 `F498/plan.md:4` and F498.T2"),
        ["F498/plan.md"]
    );
}

// The page of the procedure a task is tagged with is followed, not edited: close-outs run beside each other. Another procedure's page,
// or the page in the line of a task not tagged with it, is still a file.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_task_s_own_procedure_page_names_no_file() {
    let says = "the close-out of 526 T48, by docs/process/procedures/close-out.md, and docs/a.md";
    let of = |tag: &str| named(&format!("- [ ] T1 [kind: docs/tooling] {tag}{says}"));
    assert_eq!(of("[procedure: close-out] "), ["docs/a.md"]);
    let both = ["docs/process/procedures/close-out.md", "docs/a.md"];
    assert_eq!(of("[procedure: verdict-apply] "), both);
    assert_eq!(of(""), both);
}

// A clone where 9101 T12's tree works in a crate under `folder`, a folder of crates that is a crate itself as `rust/gate` and
// `rust/guard` are; the names of the work offered beside it.
fn offered_beside(folder: &str) -> Vec<String> {
    let (_dir, clone) = world("held-folder", "");
    answered(&clone);
    for at in [folder.to_owned(), format!("{folder}/deep/inner")] {
        put(&clone.join(at).join("Cargo.toml"), "[package]\n");
    }
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), format!("- [ ] T12 [touches: {folder}/deep/inner/src/a.rs] the work\n- [ ] T13 no other caller (git grep over {folder})\n- [ ] T14 [touches: {folder}/src/main.rs] the leaf\n- [ ] T15 [touches: {folder}/deep/inner/src/b.rs] the same crate\n- [ ] T16 [touches: {folder}] a search\n"));
    let b1 = clone.join(".worktrees/b1").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&b1, "9101", &["T12"])]).unwrap();
    names(&ranked(&clone, "").work)
}

// Catches a task held behind every tree under `rust/gate` because its line says a search ran there.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_search_over_rust_gate_holds_no_task_behind_a_tree_under_it() {
    let all = offered_beside("rust/gate");
    for kept in ["9101 T13", "9101 T14", "9101 T16"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    assert!(!all.contains(&"9101 T15".to_owned()), "{all:?}");
}

// The same of `rust/guard`.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_search_over_rust_guard_holds_no_task_behind_a_tree_under_it() {
    let all = offered_beside("rust/guard");
    for kept in ["9101 T13", "9101 T14", "9101 T16"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    assert!(!all.contains(&"9101 T15".to_owned()), "{all:?}");
}

// A folder of crates that is no crate names nothing either, and a crate that holds others still meets itself: by its files and by its
// Rust name.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_crate_that_holds_others_is_its_own_src_alone() {
    let dir = TempDir::new("held-alone");
    let clone = dir.join("c");
    for (at, name) in [
        ("rust/guard", "karo_guard"),
        ("rust/guard/shared/queue", "karo_queue"),
    ] {
        let toml = format!("[package]\nname = \"{name}\"\n");
        put(&clone.join(at).join("Cargo.toml"), &toml);
    }
    let crates = Crates::read(&clone);
    assert!(named_in("- [ ] T1 rust/guard/shared/ and rust/guard", &crates).is_empty());
    let own = ["rust/guard/src"];
    assert_eq!(named_in("- [ ] T2 rust/guard/tests/a.rs", &crates), own);
    assert_eq!(named_in("- [ ] T3 karo_guard::main", &crates), own);
    // its manifest is its own too; the code and the data of a crate under it that is gone, or not made yet, are not
    assert_eq!(named_in("- [ ] T3 rust/guard/Cargo.toml", &crates), own);
    let gone = "- [ ] T3 rust/guard/shared/src/a.rs and rust/guard/old/src/names.tsv";
    let each = ["rust/guard/shared/src", "rust/guard/old"];
    assert_eq!(named_in(gone, &crates), each);
    // a crate that holds none, named bare, is still the crate
    let leaf = ["rust/guard/shared/queue"];
    assert_eq!(named_in("- [ ] T4 rust/guard/shared/queue", &crates), leaf);
}

// A clone of a project in Python whose packages stand at `at`, with the files of `code`.
fn python(tag: &str, at: &[&str], code: &[&str]) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("held-{tag}"));
    let clone = dir.join("c");
    put(
        &clone.join(karo_project::build::FILE),
        "[package]\nmarker = \"pyproject.toml\"\nshared = [\"uv.lock\"]\n[kinds]\ncode = [\".py\"]\nother = [\"docs/\", \".md\", \".toml\", \".json\", \".lock\"]\n",
    );
    for at in at {
        put(&clone.join(at).join("pyproject.toml"), "");
    }
    for f in code {
        put(&clone.join(f), "");
    }
    (dir, clone)
}

// Catches a package of a project in another language read as nothing, so that two tasks on it are handed out together.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_package_is_what_the_project_s_build_file_marks() {
    let (_dir, clone) = python(
        "python",
        &["shop", "shop/plugins/card", "tools/scale", "docs/sample"],
        &[
            "shop/till.py",
            "shop/plugins/card/pay.py",
            "tools/scale/tests/test_scale.py",
            "docs/sample/a.py",
        ],
    );
    std::os::unix::fs::symlink(&clone, clone.join("tools/again")).unwrap();
    let crates = Crates::read(&clone);
    for (said, want) in [
        // code there and code to come, in prose and by its end alone
        ("shop/till.py and shop/new/bread.py", "shop/src"),
        ("fix till.py", "shop/src"),
        ("tools/scale/weigh.py:4", "tools/scale"),
        ("test_scale.py", "tools/scale"),
        // the package named bare, by its marker, by data of its tests, by a glob
        ("tools/scale/", "tools/scale"),
        ("tools/scale/pyproject.toml", "tools/scale"),
        ("tools/scale/tests/sums.json", "tools/scale"),
        ("tools/scale/we*", "tools/scale"),
        // a package not made yet, beside those that a package holds
        ("shop/plugins/cash/src/a.py", "shop/plugins/cash"),
        ("shop/plugins/cash", "shop/plugins/cash"),
        // what is no code stands as written
        ("tools/scale/README.md", "tools/scale/README.md"),
        ("docs/sample/a.py", "docs/sample/a.py"),
    ] {
        assert_eq!(
            named_in(&format!("- [ ] T1 {said}"), &crates),
            [want],
            "{said}"
        );
    }
    // folders of packages, a folder's name in prose, and a Rust file where Rust is no code
    for said in ["shop/ and shop/plugins", "tools/", "the shop", "bind.rs"] {
        let line = format!("- [ ] T1 {said}");
        assert!(named_in(&line, &crates).is_empty(), "{said}");
    }
    let line = "- [ ] T1 [touches: tools/scale, till.py] the scale";
    assert_eq!(named_in(line, &crates), ["tools/scale", "shop/src"]);
    // a new top folder: its package is known by its `src/`, else its file stands as written
    let line = "- [ ] T1 [touches: api/src/a.py, web/a.py] the site";
    assert_eq!(named_in(line, &crates), ["api", "web/a.py"]);
}

// Catches a project that is one package at its top handing out two tasks on its code together, or holding a page back behind them.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_project_of_one_package_meets_itself_by_its_code_alone() {
    let (_dir, clone) = python("top", &["."], &["shop/till.py", "tests/test_till.py"]);
    let crates = Crates::read(&clone);
    for said in [
        "shop/till.py",
        "shop/new/",
        "shop/deep/tests/a.py",
        "tests/sums.json",
        "test_till.py",
        "[touches: pyproject.toml] a pin",
        "[touches: shop] all of it",
        "[touches: api/new.py] a new folder",
        "[touches: ., shop, .] all of it",
    ] {
        let line = format!("- [ ] T1 {said}");
        assert_eq!(named_in(&line, &crates), ["."], "{said}");
    }
    for said in ["docs/a.md", ".claude/agents", "scripts/bake.json"] {
        assert_eq!(named_in(&format!("- [ ] T1 {said}"), &crates), [said]);
    }
}

// The whole way: with a tree on one package of a project in Python, a second task on that package waits and one on another does not. The kept
// ranking is made again once `build.toml` marks packages by another file.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn two_tasks_on_one_python_package_are_not_handed_out_together() {
    let (_dir, clone) = world("held-python", "");
    answered(&clone);
    let code = ["shop/till.py", "bakery/oven.py"];
    let (_python, built) = python("ranked", &["shop", "bakery"], &code);
    for at in ["shop", "bakery"] {
        std::fs::rename(built.join(at), clone.join(at)).unwrap();
    }
    let file = karo_project::build::FILE;
    put(
        &clone.join(file),
        &std::fs::read_to_string(built.join(file)).unwrap(),
    );
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T12 [touches: shop/till.py] the till\n- [ ] T13 [touches: shop/shelf.py] the shelf\n- [ ] T14 [touches: bakery/oven.py] the oven\n");
    let b1 = clone.join(".worktrees/b1").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&b1, "9101", &["T12"])]).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(!all.contains(&"9101 T13".to_owned()), "{all:?}");
    assert!(all.contains(&"9101 T14".to_owned()), "{all:?}");
    // what the print of a kept ranking holds
    let common = clone.join(".git");
    let now = 4_000_000_000;
    let print = || crate::builder_queue::policy::kept::Print::take(&clone, &common, now);
    let kept = print();
    assert!(kept.still(&clone, &common, now));
    put(&clone.join("bakery/cakes/pyproject.toml"), "");
    assert!(!kept.still(&clone, &common, now), "a package made");
    let kept = print();
    put(
        &clone.join(file),
        "[package]\nmarker = \"setup.cfg\"\n[kinds]\ncode = [\".py\"]\n",
    );
    assert!(!kept.still(&clone, &common, now), "another marker");
}

// Catches two tasks on one decision handed out together, whose cards, histories and triggers then met at the second's hand-in, and one kept
// waiting behind a task that names no rule or another decision. T17 and the tree's task both only serve theirs.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_decision.
#[test]
fn two_tasks_whose_rule_names_one_decision_are_not_handed_out_together() {
    let (_dir, clone) = world("held-decision", "");
    answered(&clone);
    let home = clone.join("specs/open/features/9101-open");
    put(
        &home.join("spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&home, "- [ ] T12 [rule: changes A_RULE.one; serves C_RULE.x] [touches: none] a\n- [ ] T13 [rule: serves B_RULE.x, A_RULE.two] [touches: none] b\n- [ ] T14 [rule: serves B_RULE.x] [touches: none] c\n- [ ] T15 [rule: none: A_RULE.one is another matter] [touches: none] d\n- [ ] T16 [touches: docs/process/A_RULE/why.md] e\n- [ ] T17 [rule: serves C_RULE.y] [touches: none] f\n");
    let b1 = clone.join(".worktrees/b1").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&b1, "9101", &["T12"])]).unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    for (task, offered) in [
        ("T13", false),
        ("T14", true),
        ("T15", true),
        ("T16", false),
        ("T17", false),
    ] {
        let name = format!("9101 {task}");
        assert_eq!(all.contains(&name), offered, "{task}: {all:?}");
    }
    let why = r.passed.iter().find(|p| p.name == "9101 T13").unwrap();
    assert_eq!(why.why, "overlaps 9101 T12's held tree at docs/process/A_RULE, a decision both change or serve: it waits till that task is handed in");
}

// Catches a task handed out beside a tree that has changed the very file it names, or its decision's pages, where the tree's own task says
// nothing of them: 15 of the stops of 2026-12-27 to 2027-01-01. And one held back by another file of the package, by a file put back as it was,
// by a page its decision's tools write, or though it is blocking.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_change.
#[test]
fn a_task_waits_for_the_tree_that_has_changed_the_file_it_names() {
    let (_dir, clone) = world("held-changed", "");
    answered(&clone);
    let home = clone.join("specs/open/features/9101-open");
    put(
        &home.join("spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&home, "- [ ] T12 says nothing\n- [ ] T13 [touches: docs/a.md] a\n- [ ] T14 [touches: docs/b.md] b\n- [ ] T15 [rule: serves A_RULE.one] [touches: none] c\n- [ ] T16 [rule: serves B_RULE.one] [touches: none] d\n- [ ] T17 [touches: docs/gone.md] e\n- [ ] T18 [touches: docs/new.md] f\n- [ ] T19 [blocking] [touches: docs/a.md] g\n- [ ] T20 [touches: docs/never.md] h\n");
    let b1 = clone.join(".worktrees/b1");
    let pages = [
        "docs/a.md",
        "docs/b.md",
        "docs/gone.md",
        "docs/process/A_RULE/history.md",
        "docs/process/B_RULE/refs.json",
    ];
    let git = |args: &[&str]| crate::testkit::git(&clone, args);
    for page in pages {
        put(&clone.join(page), "was\n");
    }
    git(&["add", "docs"]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qm",
        "x",
    ]);
    git(&["worktree", "add", "-q", "--detach", ".worktrees/b1"]);
    let held = tree(&b1.to_string_lossy(), "9101", &["T12"]);
    karo_text::builder_pool::write(&clone.join(".git"), std::slice::from_ref(&held)).unwrap();
    let offered = || names(&ranked(&clone, "").work);
    let has = |all: &[String], task: &str| all.contains(&format!("9101 {task}"));
    let before = offered();
    for task in ["T13", "T14", "T15", "T16", "T17", "T18", "T19", "T20"] {
        assert!(has(&before, task), "{task}: {before:?}");
    }
    for page in [pages[0], pages[3], pages[4], "docs/new.md"] {
        put(&b1.join(page), "now\n");
    }
    // written again as it was
    put(&b1.join("docs/b.md"), "was\n");
    std::fs::remove_file(b1.join("docs/gone.md")).unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    for task in ["T14", "T16", "T19", "T20"] {
        assert!(has(&all, task), "{task}: {all:?}");
    }
    for task in ["T13", "T15", "T17", "T18"] {
        assert!(!has(&all, task), "{task}: {all:?}");
    }
    let why = r.passed.iter().find(|p| p.name == "9101 T13").unwrap();
    assert_eq!(why.why, "overlaps 9101 T12's held tree at docs/a.md, which that tree has changed already: it waits till that task is handed in (rewording its line to name no such file frees it)");
    let why = r.passed.iter().find(|p| p.name == "9101 T15").unwrap();
    assert_eq!(why.why, "overlaps 9101 T12's held tree at docs/process/A_RULE/history.md, a page of its rule's decision that that tree has changed already: it waits till that task is handed in");
    // a file written before the handout is no work of the tree's; one taken out has no time to tell
    let held = Tree {
        since: "2999-01-01T00:00:00Z".to_owned(),
        ..held
    };
    karo_text::builder_pool::write(&clone.join(".git"), &[held]).unwrap();
    let all = offered();
    assert!(has(&all, "T13") && !has(&all, "T17"), "{all:?}");
}

// Catches a rule's field read by its sentence or its reason, which may cite rules the task does not write.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_decision.
#[test]
fn a_line_s_decisions_are_those_its_rule_field_serves_changes_or_adds() {
    let of = |field: &str| ruled(&format!("- [ ] S1 [rule: {field}] [touches: none] a"));
    let [a, b] = ["docs/process/A_RULE", "docs/process/B_RULE"];
    assert_eq!(
        of("serves A_RULE.one, A_RULE.two; changes B_RULE.x: C_RULE.y stays"),
        [a, b]
    );
    assert_eq!(of("\"adds A_RULE.new: as C_RULE.y says; and so on\""), [a]);
    for none in [
        "none: A_RULE.one does not speak of it",
        "unsettled",
        "serves A_RULE",
    ] {
        assert!(of(none).is_empty(), "{none}");
    }
    assert!(ruled("- [ ] S1 serves A_RULE.one").is_empty());
}

// Catches a named file written as its whole package, which the brief and the reviews then read as every file in it.
// Asserts POOL_TREES_KEPT_BUSY.paths_written_at_filing.
#[test]
fn a_line_s_paths_are_written_as_named_where_the_clone_holds_them() {
    karo_project::testkit::shop();
    let (_dir, clone) = crates_world("written");
    let crates = Crates::read(&clone);
    let line = "[kind: docs/tooling] rust/guard/shared/src/tree.rs:40, `tree/quoted.rs`, rust/guard/shared/src/gone.rs and rust/guard/shared/src/tree.rs's";
    assert_eq!(
        written_in(line, &clone, &crates),
        ["rust/guard/shared/src/tree.rs", "rust/guard/shared"]
    );
    assert!(written_in("no path at all", &clone, &crates).is_empty());
}

// Would catch: every folder walked for the clone's crates at each pick of the runner, a crate a commit brought not known, and a command
// that keeps them; and all of them read again for a hand-in that files a task (S3558).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_keeps_the_clone_s_crates_while_no_folder_of_code_moves() {
    use crate::builder_queue::policy::held::crates;
    let (_dir, clone) = world("held-crates", "");
    let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = || {
        git(&["add", "-A"]);
        git(&[&who[..], &["commit", "-q", "--allow-empty", "-m", "x"]].concat());
    };
    commit();
    let same = || std::sync::Arc::ptr_eq(&crates(&clone), &crates(&clone));
    assert!(!same());
    crate::builder_queue::lasting::RUNNER.set(true);
    assert!(same());
    let was = crates(&clone);
    let put = |path: &str| {
        let path = clone.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x\n").unwrap();
        commit();
    };
    put("specs/open/standalone-tasks/S9.md");
    assert!(std::sync::Arc::ptr_eq(&was, &crates(&clone)));
    put("rust/a/src/new.rs");
    assert!(!std::sync::Arc::ptr_eq(&was, &crates(&clone)));
}

// Would catch: the trees' processes read for work whose paths none asks, or a task held to none where its paths are.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn the_paths_of_ordinary_unlisted_work_alone_are_asked() {
    use crate::builder_queue::policy::held::asked;
    let of = |source| work("9", "T1", source, false, false);
    let plain = of(Source::Unlisted(1));
    assert!(asked(&plain));
    let (mut blocking, mut detection) = (plain.clone(), plain);
    blocking.blocking = true;
    detection.detection = true;
    assert!(!asked(&blocking) && !asked(&detection));
    assert!(!asked(&of(Source::Repair("r1".to_owned()))));
}

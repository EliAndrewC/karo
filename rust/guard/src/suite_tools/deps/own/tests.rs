// The selection over a fixture tree: each kind of a hook's own source selects its suite, and a source no suite owns selects none.

use std::path::Path;

use super::super::Tree;
use super::{answer, cli, module_dirs, select};

fn put(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const ROSTER: [&str; 6] = [
    "pool-idle-hooks.sh",
    "gate-hooks.sh",
    "entry-gate.sh",
    "karo-gate.sh",
    "parts.sh",
    "wakeup-hooks.sh",
];

fn tree(tag: &str) -> karo_os::tempdir::TempDir {
    let root = karo_os::tempdir::TempDir::new(&format!("guard-own-{tag}"));
    for (file, text) in [
        (
            "tests/hooks/test-pool-idle-hooks.sh",
            "case \"$HERE/fixtures/idle.json\"\n",
        ),
        (
            "tests/hooks/test-gate-hooks.sh",
            ". \"$HERE/shared-cases.sh\"\n",
        ),
        (
            "tests/hooks/test-entry-gate.sh",
            "\"$ROOT/scripts/gates/karo-gate.sh\"\n",
        ),
        ("tests/hooks/test-karo-gate.1.sh", "echo\n"),
        ("tests/hooks/test-karo-gate.2.sh", "echo\n"),
        ("tests/hooks/test-parts.1.sh", "echo\n"),
        ("scripts/gates/entry-gate.sh", ". \"$X/lib/record.sh\"\n"),
    ] {
        put(&root, file, text);
    }
    root
}

fn roster() -> Vec<String> {
    ROSTER.iter().map(|g| (*g).to_owned()).collect()
}

fn ask(root: &Path, changed: &[&str]) -> Vec<String> {
    let changed: Vec<String> = changed.iter().map(|c| (*c).to_owned()).collect();
    select(&Tree::at(root), &changed, &roster(), false)
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_guards_module_its_shim_and_its_suite_select_it_alone() {
    let root = tree("module");
    for own in [
        "rust/guard/src/guards/pool_idle_hooks.rs",
        "rust/guard/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/shared/hooks/src/guards/pool_idle_hooks.rs",
        "rust/guard/shared/queue/src/guards/pool_idle_hooks.rs",
        "rust/guard/src/guards/pool_idle_rule.txt",
        "rust/guard/run_state/src/guards/pool_idle_hooks.rs",
        "rust/guard/command_rules/src/guards/pool_idle_hooks.rs",
        "rust/guard/upkeep/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/builders/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/session/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/questions/src/guards/pool_idle_hooks.rs",
        "rust/guard/tree_rules/src/guards/pool_idle_hooks.rs",
        "tests/hooks/pool-idle-hooks.sh",
        "tests/hooks/test-pool-idle-hooks.sh",
        "tests/hooks/fixtures/idle.json",
    ] {
        assert_eq!(ask(&root, &[own]), ["pool-idle-hooks.sh"], "{own}");
    }
    let project = module_dirs().last().unwrap();
    let module = format!("{project}pool_idle_hooks.rs");
    assert_eq!(ask(&root, &[&module]), ["pool-idle-hooks.sh"]);
}

// SLOW: it asks a small tree laid on disk many times over
// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_script_its_shards_and_a_helper_it_names_select_it() {
    let root = tree("script");
    assert_eq!(
        ask(&root, &["scripts/gates/entry-gate.sh"]),
        ["entry-gate.sh"]
    );
    assert_eq!(
        ask(&root, &["scripts/gates/lib/record.sh"]),
        ["entry-gate.sh"]
    );
    assert_eq!(
        ask(&root, &["tests/hooks/test-karo-gate.2.sh"]),
        ["karo-gate.sh"]
    );
    assert_eq!(ask(&root, &["tests/hooks/test-parts.1.sh"]), ["parts.sh"]);
    assert_eq!(
        ask(&root, &["tests/hooks/shared-cases.sh"]),
        ["gate-hooks.sh"]
    );
    // a roster hook another suite names selects only its own suite: the launcher is named by nearly every suite
    assert_eq!(
        ask(&root, &["scripts/gates/karo-gate.sh"]),
        ["karo-gate.sh"]
    );
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn the_harness_selects_every_suite_and_a_stranger_none() {
    let root = tree("harness");
    assert_eq!(ask(&root, &["tests/hooks/hookrun.sh"]).len(), ROSTER.len());
    assert_eq!(
        ask(&root, &["tests/hooks/guard-shim.sh"]).len(),
        ROSTER.len()
    );
    for stranger in [
        "rust/gate/crates/lane_runner/src/runner/check.rs",
        "rust/guard/src/guards.rs",
        "rust/guard/shared/lane/src/tiers.rs",
        "Makefile",
        "specs/open/features/461-landing-lane/tasks.md",
        "tests/hooks/test-unknown-hooks.sh",
        "tests/hooks/test-parts.x.sh",
        "rust/guard/src/guards/",
    ] {
        assert!(ask(&root, &[stranger]).is_empty(), "{stranger}");
    }
    // gate_write_hooks.rs selects gate-hooks too: an over-run, the safe side
    assert_eq!(
        ask(&root, &["rust/guard/src/guards/gate_hooks.rs"]),
        ["gate-hooks.sh"]
    );
    assert_eq!(
        ask(&root, &["rust/guard/src/guards/gate_write_hooks.rs"]),
        ["gate-hooks.sh"]
    );
}

#[test]
fn the_command_line_reads_the_paths_from_a_file() {
    let root = tree("cli");
    put(
        &root,
        "changed",
        "tests/hooks/test-parts.1.sh\n\nscripts/gates/entry-gate.sh\n",
    );
    let file = root.join("changed").to_string_lossy().into_owned();
    let said = cli(&Tree::at(&root), &file, &roster());
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (0, "entry-gate.sh\nparts.sh\n")
    );
    let none = cli(&Tree::at(&root), "/no/such/list", &roster());
    assert_eq!(none.code, 2);
    assert!(none.stderr.contains("/no/such/list"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_python_hook_s_suite_selects_it() {
    let root = tree("python");
    let guards = vec!["record-lint.py".to_owned(), "parts.sh".to_owned()];
    let changed = vec!["tests/hooks/test-record-lint.sh".to_owned()];
    assert_eq!(
        select(&Tree::at(&root), &changed, &guards, false),
        ["record-lint.py"]
    );
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_change_to_a_source_the_suites_key_holds_selects_it() {
    // the tier writes the hooks stamp only where no suite whose key moved went unrun, so a suite is selected by every shell source its
    // key holds - a helper reached through another helper, and for sync-with-main.sh (held to scripts/ and the Makefile, which its suite
    // copies into its fixtures) any scripts/ file, but not another suite's
    let root = tree("key");
    put(
        &root,
        "scripts/gates/lib/record.sh",
        ". \"$X/lib/deeper.sh\"\n",
    );
    put(&root, "scripts/gates/lib/deeper.sh", "echo\n");
    put(&root, "scripts/sync-with-main.sh", "echo\n");
    put(&root, "tests/hooks/test-sync-with-main.sh", "echo\n");
    put(&root, "scripts/land-tooling.sh", "echo\n");
    put(&root, "Makefile", "land:\n");
    let guards: Vec<String> = ["entry-gate.sh", "sync-with-main.sh", "parts.sh"]
        .map(str::to_owned)
        .to_vec();
    let pick = |changed: &[&str]| {
        select(
            &Tree::at(&root),
            &changed.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>(),
            &guards,
            false,
        )
    };
    assert_eq!(
        pick(&["scripts/gates/lib/deeper.sh"]),
        ["entry-gate.sh", "sync-with-main.sh"]
    );
    assert_eq!(pick(&["scripts/land-tooling.sh"]), ["sync-with-main.sh"]);
    assert_eq!(pick(&["Makefile"]), ["sync-with-main.sh"]);
    assert!(pick(&["tests/hooks/test-parts.1.sh"]) == ["parts.sh"]);
    assert!(pick(&["tests/hooks/test-entry-gate.sh"]) == ["entry-gate.sh"]);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_shared_module_selects_the_guards_whose_modules_read_it() {
    // a shared module counts as the own source of every guard whose module reads it directly; a reader through another shared module is
    // left to the crates' own tests (the closure would select nearly every guard)
    let root = tree("shared");
    for (file, text) in [
        (
            "rust/guard/src/guards/pool_idle_hooks.rs",
            "use karo_tree_walk::tree::program::{bound_literals};\n",
        ),
        (
            "rust/guard/src/guards/gate_hooks/run.rs",
            "use karo_text::env;\nuse karo_os::spawn;\nuse karo_check_rounds::checks::rounds;\nuse karo_event_log::agents;\n",
        ),
        (
            "rust/guard/shared/queue/src/guards/parts.rs",
            "let p = crate::handout::root();\n",
        ),
        (
            "rust/guard/src/guards/entry_gate.rs",
            "// karo_tree_walk::tree, a mention in a comment\nuse karo_lane::tiers;\n",
        ),
        (
            "rust/guard/shared/tree_walk/src/tree.rs",
            "pub mod program;\n",
        ),
        (
            "rust/guard/shared/tree_walk/src/tree/program.rs",
            "use crate::spelled::words;\n",
        ),
        ("rust/guard/shared/text/src/spelled.rs", "use super::x;\n"),
        (
            "rust/guard/shared/queue/src/handout.rs",
            "pub fn root() {}\n",
        ),
        (
            "rust/guard/src/guards/pool_idle_hooks/tests.rs",
            "use karo_base::usage;\n",
        ),
        // a file of a guard's directory that is no Rust is not read
        (
            "rust/guard/src/guards/pool_idle_hooks/notes.md",
            "use karo_text::spelled;\n",
        ),
    ] {
        put(&root, file, text);
    }
    assert_eq!(
        ask(&root, &["rust/guard/shared/tree_walk/src/tree/program.rs"]),
        ["pool-idle-hooks.sh"]
    );
    assert_eq!(
        ask(&root, &["rust/guard/shared/os/src/spawn/run.rs"]),
        ["gate-hooks.sh"]
    );
    // a reader through `karo_check_rounds` and one through `karo_event_log` select too
    for split in [
        "rust/guard/shared/check_rounds/src/checks/rounds.rs",
        "rust/guard/shared/event_log/src/agents.rs",
    ] {
        assert_eq!(ask(&root, &[split]), ["gate-hooks.sh"], "{split}");
    }
    // a guard of one of the shared crates reads its own crate's module as crate::
    assert_eq!(
        ask(&root, &["rust/guard/shared/queue/src/handout.rs"]),
        ["parts.sh"]
    );
    assert_eq!(
        ask(&root, &["rust/guard/shared/lane/src/tiers.rs"]),
        ["entry-gate.sh"]
    );
    // a module's own tests, the crate's root, a module reached only through another, and a read in a guard's tests select none
    for stranger in [
        "rust/guard/shared/text/src/spelled.rs",
        "rust/guard/shared/tree_walk/src/tree/tests.rs",
        "rust/guard/shared/tree_walk/src/tree/tests/commands.rs",
        "rust/guard/shared/base/src/lib.rs",
        "rust/guard/shared/base/src/usage.rs",
    ] {
        assert!(ask(&root, &[stranger]).is_empty(), "{stranger}");
    }
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_makefile_piece_selects_the_suites_that_can_read_the_trees_own() {
    let root = tree("makefile");
    for (file, text) in [
        ("Makefile", "include $(MAKE_PARTS)gate.mk\n"),
        ("scripts/make/gate.mk", "gate:\n\t@scripts/gates/recipe-helper.sh\n"),
        ("scripts/gates/recipe-helper.sh", "echo\n"),
        // one writes a Makefile of its own, one is brought to the name by a library it runs under, and two read the tree's
        ("tests/hooks/test-pool-idle-hooks.sh", "printf x > \"$T/Makefile\"\n"),
        ("tests/hooks/test-gate-hooks.sh", ". \"$HERE/../../scripts/hooks/lib/copies.sh\"\n"),
        (".settings/names.toml", "x\n"),
        // the harness hands the root on for itself, not for the suite that names it
        ("tests/hooks/hookrun.sh", "ROOT=\"$HERE/../..\"\nsaid \"$ROOT\" # x\n"),
        ("tests/hooks/guard-shim.sh", "tree=${here%/tests/hooks}\ncd \"$tree\"\n"),
        // nor is a helper of the suites run by one that a script alone brings to it
        ("tests/hooks/sweep.sh", "bash \"$HERE/$1\"\n"),
        ("scripts/hooks/lib/copies.sh", ". hookrun.sh sweep.sh; COPIED=(scripts Makefile)\n"),
        // check-5108's project-tools.sh: a folder of scripts copied whole
        ("tests/hooks/test-parts.1.sh", "cp -r \"$HERE/../../scripts/hooks\" \"$T/\"; echo > \"$T/Makefile\"\n"),
        ("tests/hooks/test-entry-gate.sh", "make -f \"$HERE/../../Makefile\" gate\n"),
        ("tests/hooks/test-karo-gate.1.sh", "echo > Makefile\n"),
        // test-builder-brief-hooks.sh's form: a make on the tree, the Makefile never named (535 T17)
        ("tests/hooks/test-wakeup-hooks.sh", "R=\"$(cd \"$(dirname \"$0\")/../..\" && pwd)\"\nmake -n -C \"$R\" gate\n"),
        ("tests/hooks/test-karo-gate.2.sh", "ROOT=\"$(cd \"$HERE/../..\" && pwd)\"\ncat \"$ROOT/.settings/names.toml\"; make -C \"$ROOT\" gate # Makefile\necho > \"$T/Makefile\"\n"),
    ] {
        put(&root, file, text);
    }
    // each guard's own name there is a link to the shim, which takes the root for itself
    std::os::unix::fs::symlink("guard-shim.sh", root.join("tests/hooks/pool-idle-hooks.sh"))
        .unwrap();
    let readers = [
        "entry-gate.sh",
        "karo-gate.sh",
        "parts.sh",
        "wakeup-hooks.sh",
    ];
    assert_eq!(ask(&root, &["Makefile"]), readers);
    assert_eq!(ask(&root, &["scripts/make/gate.mk"]), readers);
    // what a recipe alone names is reached through the Makefile alone
    assert_eq!(ask(&root, &["scripts/gates/recipe-helper.sh"]), readers);
    // a file its suite names by the root
    assert_eq!(ask(&root, &[".settings/names.toml"]), ["karo-gate.sh"]);
    // the library that names it is still its reader's own source, and validation's key still holds the Makefile
    assert_eq!(
        ask(&root, &["scripts/hooks/lib/copies.sh"]),
        ["gate-hooks.sh"]
    );
    let held = Tree::at(&root).deps_for("gate-hooks.sh");
    assert!(held.iter().any(|n| n == "gate.mk"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_reader_through_any_shared_crate_is_selected() {
    // a list of the crates left out `karo_project`, `karo_held_git` and `karo_git_seam`, so their readers' suites were not chosen
    let root = tree("any-crate");
    let reads = "use karo_project::projects::Projects;\n";
    put(&root, "rust/guard/src/guards/gate_hooks.rs", reads);
    let changed = "rust/guard/shared/project/src/projects.rs";
    assert_eq!(ask(&root, &[changed]), ["gate-hooks.sh"]);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn rust_as_text_selects_only_the_suites_that_read_the_file() {
    // on tools older than the tree a guard's compiled change is not in what its suite runs; a suite that reads the source still sees it
    let root = tree("as-text");
    let module = "rust/guard/src/guards/pool_idle_hooks.rs";
    put(&root, module, "use karo_os::spawn;\n");
    let reads = format!("sed -n 1p \"$HERE/../../{module}\"\n");
    put(&root, "tests/hooks/test-entry-gate.sh", &reads);
    let said = |changed: &str, as_text| {
        put(&root, "changed", changed);
        let list = root.join("changed").to_string_lossy().into_owned();
        answer(&Tree::at(&root), &list, &roster(), as_text).stdout
    };
    assert_eq!(said(module, false), "pool-idle-hooks.sh\nentry-gate.sh\n");
    assert_eq!(said(module, true), "entry-gate.sh\n");
    let shared = "rust/guard/shared/os/src/spawn.rs";
    assert_eq!(said(shared, false), "pool-idle-hooks.sh\n");
    assert_eq!(said(shared, true), "");
    let both = format!("{shared}\ntests/hooks/test-pool-idle-hooks.sh\n");
    assert_eq!(said(&both, true), "pool-idle-hooks.sh\n");
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
// Catches a suite that starts every guard left unrun while one of them changes: 532 T49 broke `test-guard-log.sh` by escalation-hooks' Rust in
// check-5100, and it ran next in check-5107 (S3317). A suite with a guard's name as a word of its fixture is not chosen.
#[test]
fn a_suite_that_starts_guards_by_a_computed_name_is_selected_by_their_code() {
    let root = tree("starts");
    put(
        &root,
        "tests/hooks/test-entry-gate.sh",
        "\"$HERE/$1.sh\" x\nfires gate-hooks deny\nfires gone-hooks deny\n",
    );
    put(
        &root,
        "tests/hooks/test-parts.1.sh",
        "echo gate-hooks\n# \"$HERE/$1.sh\"\n",
    );
    put(
        &root,
        "rust/guard/src/guards/gate_hooks.rs",
        "use karo_hooks::payload;\n",
    );
    let both = ["gate-hooks.sh", "entry-gate.sh"];
    for moved in [
        "rust/guard/src/guards/gate_hooks/rules.rs",
        "rust/guard/shared/hooks/src/payload.rs",
    ] {
        assert_eq!(ask(&root, &[moved]), both, "{moved}");
    }
    for other in [
        "rust/guard/src/guards/pool_idle_hooks.rs",
        "rust/guard/src/guards/gone_hooks.rs",
    ] {
        let held = !ask(&root, &[other]).contains(&both[1].to_owned());
        assert!(held, "{other}");
    }
    // compiled code: put off on older tools, as the guard's own suite is
    let changed = ["rust/guard/src/guards/gate_hooks.rs".to_owned()];
    assert!(select(&Tree::at(&root), &changed, &roster(), true).is_empty());
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
// Catches a shell gate's suite left unrun while the gate binary's code it asks changes, and the sync suite's, which starts every script (S3317).
#[test]
fn the_gates_code_behind_a_scripts_word_selects_its_suite() {
    let root = tree("gate-words");
    let gate = "\"$PG/karo-gate.sh\" plan push x\n# karo-gate.sh cohort port\n\"$PG/karo-gate.sh\" own-make\n";
    put(&root, "scripts/gates/entry-gate.sh", gate);
    put(&root, "scripts/gates/karo-gate.sh", "echo\n");
    put(&root, "scripts/sync-with-main.sh", "echo\n");
    put(
        &root,
        "scripts/state-sync.sh",
        "\"$H/gates/karo-gate.sh\" land --pull\n",
    );
    put(&root, "tests/hooks/test-sync-with-main.sh", "echo\n");
    let of = |path: &str, as_text: bool| {
        let guards = ["entry-gate.sh", "sync-with-main.sh", "pool-idle-hooks.sh"];
        let guards: Vec<String> = guards.iter().map(|g| (*g).to_owned()).collect();
        select(&Tree::at(&root), &[path.to_owned()], &guards, as_text)
    };
    let both = ["entry-gate.sh", "sync-with-main.sh"];
    for path in [
        "rust/gate/crates/plan/src/lib.rs",
        "rust/gate/crates/plan_rows/src/rows.rs",
        "rust/gate/crates/core/src/own_make.rs",
        "rust/gate/src/plan/push.rs",
    ] {
        assert_eq!(of(path, false), both, "{path}");
        assert!(of(path, true).is_empty(), "{path}");
    }
    assert_eq!(
        of("rust/gate/crates/land_carry/src/carry.rs", false),
        ["sync-with-main.sh"]
    );
    // called through a function of the script's, and by a variable set to the launcher (535 T18)
    let form = "gate() { gate_ask \"$PG/karo-gate.sh\" \"$@\"; }\nOWED=\"$(gate reviews owed)\"\nLT=\"$X/karo-gate.sh\"\n\"$LT\" tasks --unfinished\n";
    put(
        &root,
        "scripts/gates/entry-gate.sh",
        &format!("{gate}{form}"),
    );
    for named in ["reviews", "tasks"] {
        let path = format!("rust/gate/crates/{named}/src/lib.rs");
        assert_eq!(of(&path, false), both, "{named}");
    }
    // a word whose code has another name, by the program's table: an arm with a block, and one of another crate
    let table = "\"own-make\" => |a| lock::cli(a),\n\"plan\" => |a| {\n  rows::cli(a)\n},\n\"land\" => karo_gate_carry::cli(a),\n\"queue\" => |a| lanes::cli(a),\n";
    put(&root, "rust/gate/programs/rest/src/lib.rs", table);
    assert_eq!(of("rust/gate/crates/core/src/lock.rs", false), both);
    assert_eq!(of("rust/gate/crates/core/src/rows.rs", false), both);
    assert_eq!(
        of("rust/gate/crates/carry/src/lib.rs", false),
        ["sync-with-main.sh"]
    );
    assert!(of("rust/gate/crates/core/src/lanes.rs", false).is_empty());
    // a suite that calls this tree's launcher itself; one that calls a fixture's is not chosen
    for (root_word, chosen) in [("$HERE/../..", true), ("$ROOT", true), ("$FIX", false)] {
        let call = format!("\"{root_word}/scripts/gates/karo-gate.sh\" claims owed\n");
        put(&root, "tests/hooks/test-pool-idle-hooks.sh", &call);
        let picked = of("rust/gate/crates/claims/src/lib.rs", false);
        assert_eq!(picked == ["pool-idle-hooks.sh"], chosen, "{root_word}");
    }
    for path in [
        "rust/gate/crates/plan/src/plan/tests.rs",
        "rust/gate/crates/plan/src/tests/push.rs",
        "rust/gate/crates/plan/Cargo.toml",
        "rust/gate/crates/cohort/src/lib.rs",
        "rust/gate/crates/planner/src/lib.rs",
    ] {
        assert!(of(path, false).is_empty(), "{path}");
    }
}

// The sources under `dir`, by repository path.
fn sources(root: &Path, dir: &str, out: &mut Vec<String>) {
    for e in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
        let path = format!("{dir}{}", e.file_name().to_string_lossy());
        if e.path().is_dir() {
            sources(root, &format!("{path}/"), out);
        } else if path.ends_with(".rs") {
            out.push(path);
        }
    }
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
// Would catch a shared module that one of the four guards newly reads and whose change would wake no case of them. A guard's edit that
// reads it is a change of `tests_of` itself, so this runs then.
// SLOW: it reads the sources of the four guards and lists those of the shared crates
#[test]
fn the_case_tables_wake_with_what_their_guards_are_made_of() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let manifest = include_str!("../../../../Cargo.toml");
    let list = manifest.split_once("tests_of = [").unwrap().1;
    let list = list.split_once(']').unwrap().0;
    let named: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
    let tables = ["house-style", "repo-safety", "shell-check", "source-block"];
    let entries: Vec<String> = tables
        .iter()
        .flat_map(|g| super::module_entries(root, &format!("{g}-hooks.sh")))
        .collect();
    let mut shared = Vec::new();
    sources(root, "rust/guard/shared/", &mut shared);
    let held = |p: &String| {
        named
            .iter()
            .any(|n| p.starts_with(n) || *n == format!("{p}/"))
    };
    let own: Vec<&String> = entries.iter().filter(|p| !held(p)).collect();
    shared.retain(|p| !held(p));
    let left = super::readers::named(&shared);
    // the fix: the path in `tests_of` of rust/guard/Cargo.toml
    assert_eq!(own, Vec::<&String>::new());
    // which one: `karo-guard deps --own <a list of sources> <guard>.sh`
    assert!(!super::readers::read_by(root, &entries, &left));
}

// Would catch a change that names no shared module taken to be read by every entry.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn no_module_named_is_read_by_none() {
    assert!(!super::readers::read_by(
        std::path::Path::new("/"),
        &[],
        &[]
    ));
}

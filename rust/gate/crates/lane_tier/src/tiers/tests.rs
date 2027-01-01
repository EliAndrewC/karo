// `make tiers` on a repository described (`task_tree`'s `told`): the record shown; a set written in the coordinator's tree with its `knob` line on the lane's
// log; each refusal, nothing written. Every world is in the develop branch layout: the main checkout holding the common directory,
// the coordinator's tree under its `.worktrees/` named in the registry.

use karo_gate_core::ci::fixtures::git;
use karo_gate_task_tree::told::repo;
use serde_json::json;

use crate::log;

const NOW: &str = "2026-11-28T20:00:00Z";

// A repository of real `git` with nothing in it, for the recipes `make` runs: they ask its top.
fn made(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = karo_os::tempdir::TempDir::new(tag);
    git(dir.path(), &["init", "-q"]);
    dir
}

// Neither the coordinator's tree nor the main checkout holds a record, and the lane's log has no line.
fn unwritten(checkout: &std::path::Path, coordinator: &std::path::Path) -> bool {
    let record = ".settings/switches.toml";
    let none = !coordinator.join(record).exists() && !checkout.join(record).exists();
    none && log::read(&checkout.join(".git")).to_vec().is_empty()
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn the_record_is_shown_and_a_set_writes_it_with_a_knob_line_on_the_lane_s_log() {
    let dir = repo("lane-tiers");
    let common = dir.path().join(".git");
    let coordinator = karo_gate_core::ci::layout_world::coordinator_tree(dir.path());
    git(dir.path(), &["config", "user.name", "Tester"]);
    let shown = super::show(&common);
    assert_eq!(shown.code, 0);
    assert!(shown
        .stdout
        .contains("  lane-dispatch      session                (default)\n"));
    let set = super::set(
        &common,
        &coordinator,
        "lane-dispatch=runner",
        " phase 1 again ",
        NOW,
    );
    assert_eq!((set.code, set.stderr.as_str()), (0, ""));
    assert!(set.stdout.starts_with(
        "tiers: lane-dispatch session -> runner\ntiers (the coordinator's tree's .settings/switches.toml;"
    ));
    assert!(set.stdout.contains("  lane-dispatch      runner                 since 2026-11-28T20:00:00Z by Tester: phase 1 again\n"), "{}", set.stdout);
    assert!(karo_lane::tiers::runner_dispatches(&common));
    let line = log::read(&common).to_vec().pop().unwrap();
    let want = json!({"utc": NOW, "event": "knob", "knob": "lane-dispatch", "from": "session", "to": "runner", "why": "phase 1 again", "who": "Tester"});
    assert_eq!(line, want);
    let batched = super::set(
        &common,
        &coordinator,
        "lane-dispatch=session",
        "the session again",
        NOW,
    );
    assert_eq!(batched.code, 0);
    // the change and the record, no note between them
    assert!(
        batched
            .stdout
            .starts_with("tiers: lane-dispatch runner -> session\ntiers ("),
        "{}",
        batched.stdout
    );
    assert_eq!(log::read(&common).to_vec().len(), 2);
    // a knob line is no batch's and no hand-in's: the lane reads as it did
    assert!(log::batches(&log::read(&common).to_vec()).is_empty());
    // the record is the coordinator's tree's, never the main checkout's
    assert!(coordinator.join(".settings/switches.toml").is_file());
    assert!(!dir.path().join(".settings/switches.toml").exists());
    let shown = super::show(&common).stdout;
    let row = "  lane-dispatch      session           ";
    assert!(shown.contains(row), "{shown}");
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_set_is_refused_with_nothing_written_outside_the_clone_and_on_a_pair_or_a_value_the_record_refuses(
) {
    let dir = repo("lane-tiers-refused");
    let common = dir.path().join(".git");
    let coordinator = karo_gate_core::ci::layout_world::coordinator_tree(dir.path());
    let tree = dir.path().join(".worktrees/tree");
    git(
        dir.path(),
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let nothing = |said: &karo_gate_core::Reply, why: &str| {
        assert_eq!((said.code, said.stdout.as_str()), (2, ""));
        assert!(
            said.stderr
                .starts_with("tiers: refused - nothing written: ")
                && said.stderr.contains(why),
            "{}",
            said.stderr
        );
        assert!(unwritten(dir.path(), &coordinator));
    };
    // a pool tree and the main checkout alike are told the coordinator's tree
    for elsewhere in [tree.as_path(), dir.path()] {
        nothing(
            &super::set(&common, elsewhere, "lane-dispatch=runner", "w", NOW),
            &format!(
                "and this tree is {} - run it in {}",
                elsewhere.display(),
                coordinator.display()
            ),
        );
    }
    nothing(
        &super::set(&common, &coordinator, "lane-dispatch", "w", NOW),
        "SET=lane-dispatch names no value - make tiers SET=<knob>=<value>",
    );
    nothing(
        &super::set(&common, &coordinator, "lane-dispatch=soon", "w", NOW),
        "lane-dispatch takes session, runner, not \"soon\"",
    );
    nothing(
        &super::set(&common, &coordinator, "base=builder", "w", NOW),
        "no knob \"base\": the knobs are check-tier-checks",
    );
    nothing(
        &super::set(&common, &coordinator, "lane-dispatch=runner", "", NOW),
        "a reason is required (REASON=...)",
    );
    nothing(
        &super::set(&common, &coordinator, "builder-reuse=fresh", "w", NOW),
        "builder-reuse is fresh already",
    );
    // no user.name: the record says unknown; a lane log that cannot be written is said, the record standing (exit 1)
    git(dir.path(), &["config", "user.name", ""]);
    std::fs::write(common.join(log::DIR), "").unwrap();
    let unlogged = super::set(&common, &coordinator, "land-tier-wait-s=60", "w", NOW);
    assert_eq!(unlogged.code, 1);
    assert!(unlogged
        .stdout
        .contains("since 2026-11-28T20:00:00Z by unknown: w"));
    assert!(unlogged.stderr.starts_with(
        "tiers: the record is written and the lane's log has no knob line for land-tier-wait-s"
    ));
    assert_eq!(
        karo_lane::tiers::seconds(&common, "land-tier-wait-s"),
        Ok(60)
    );
}

// Catches a default that would leave promotion without the changed hooks' suites, or bring the lint back to it, wherever the setting is
// put back to its default or its record lost: the default is the changed crates' tests and the changed hooks' suites, no lint, and each is
// a rule of the real Makefile. A `lint-changed` set there still runs `karo-gate rust lint --own develop` - the changed crates' own lint,
// the crates built on them not linted - and nothing else.
// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
// Asserts CHECK_RUN_AT_LATEST_STAGE.lint_at_validation.
#[test]
fn the_correctness_tier_s_default_is_the_changed_crates_tests_and_the_changed_hooks_suites() {
    use karo_lane::tiers::CHECK_TIER_CHECKS;
    use karo_lane_facts::knobs::knob;
    let dir = made("lane-check-tier-lint");
    let root = dir.path();
    let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    karo_text::makefile::copy(&tree, root);
    let (stub, seen) = (root.join("scripts/gates/karo-gate.sh"), root.join("seen"));
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    std::fs::write(
        &stub,
        format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n", seen.display()),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let make = |args: &[&str]| {
        std::process::Command::new("make")
            .args(args)
            .current_dir(root)
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS")
            .env_remove("MAKELEVEL")
            .env_remove("LINT_OWN")
            .output()
            .unwrap()
    };
    let default = knob(root, CHECK_TIER_CHECKS).unwrap().default;
    let targets: Vec<&str> = default.split(' ').collect();
    assert_eq!(targets, ["rust-changed", "hooks-changed"]);
    // one start for them all: a target with no rule is named by `make` itself
    let dry = make(&[&["-n", "check-tier"][..], &targets].concat());
    let (code, err) = (dry.status.code(), String::from_utf8_lossy(&dry.stderr));
    assert_eq!(code, Some(0), "{targets:?}: {err}");
    let ran = make(&["--no-print-directory", "check-tier", "lint-changed"]);
    let (code, err) = (ran.status.code(), String::from_utf8_lossy(&ran.stderr));
    assert_eq!(code, Some(0), "{err}");
    // the Makefile's own goal logging (`log goals ...`) aside, the recipe's one call
    let calls = std::fs::read_to_string(&seen).unwrap();
    let called: Vec<&str> = calls.lines().filter(|l| !l.starts_with("log ")).collect();
    assert_eq!(called, ["rust lint --own develop"], "{calls}");
}

// A whole test run is left only to a coverage run that comes: `--cover-next` lets the test step leave a crate's whole run to the
// coverage after it, so a recipe passing it with no coverage step behind would end green on tests nobody ran. With no coverage
// behind it the first tier runs the tests the change reaches (`--reaching`), the correctness tier each changed crate whole. The
// recipes that leave it run over a gate that notes its calls, in one `make`; which step the first tier takes is `make`'s own choice as
// it writes the recipe out, so its other settings are read there and nothing is started.
#[test]
fn the_first_tier_s_recipes_leave_the_whole_run_only_where_their_coverage_follows() {
    let dir = made("lane-cover-next");
    let root = dir.path();
    let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    karo_text::makefile::copy(&tree, root);
    let (stub, seen) = (root.join("scripts/gates/karo-gate.sh"), root.join("seen"));
    let noting = format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n", seen.display());
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    karo_gate_core::write_executable(&stub, &noting);
    // the recipes keep their green by it; what it keeps is its own tests' (`land_hand_in`'s `confirmed`)
    let green = root.join("scripts/gates/builder-green.sh");
    karo_gate_core::write_executable(&green, "#!/bin/sh\nexit 0\n");
    let make = |words: &[&str]| {
        let mut make = std::process::Command::new("make");
        make.args(words).arg("CRATE=rust/x").current_dir(root);
        for name in ["MAKEFLAGS", "MFLAGS", "MAKELEVEL", "BUILDER_COVER"] {
            make.env_remove(name);
        }
        let ran = make.output().unwrap();
        let err = String::from_utf8_lossy(&ran.stderr);
        assert_eq!(ran.status.code(), Some(0), "{words:?}: {err}");
        String::from_utf8(ran.stdout).unwrap()
    };
    for cover in [&[][..], &["BUILDER_COVER=1"]] {
        let recipe = make(&[&["-n", "builder-checks"], cover].concat());
        assert!(recipe.contains("for step in \"test --reaching\""));
        for word in ["--cover-next", "rust cover"] {
            assert!(!recipe.contains(word), "{cover:?}: {word}");
        }
    }
    make(&["crate-checks"]);
    let calls = std::fs::read_to_string(&seen).unwrap();
    let of_tests = |l: &&str| l.starts_with("rust test") || l.starts_with("rust cover");
    let ran: Vec<&str> = calls.lines().filter(of_tests).collect();
    let each = [
        "rust test --cover-next --crate rust/x",
        "rust cover --crate rust/x",
    ];
    assert_eq!(ran, each, "{calls}");
}

// A described repository with a place for what builds read.
struct Places {
    dir: karo_gate_task_tree::told::Told,
    common: std::path::PathBuf,
    coordinator: std::path::PathBuf,
    slots: std::path::PathBuf,
}

impl Places {
    fn new(tag: &str) -> Self {
        let dir = repo(tag);
        Self {
            common: dir.path().join(".git"),
            coordinator: karo_gate_core::ci::layout_world::coordinator_tree(dir.path()),
            slots: karo_lane::compiler_places::dir(dir.path()),
            dir,
        }
    }

    fn set(&self, pair: &str) -> super::Reply {
        let (common, slots) = (&self.common, &self.slots);
        super::set_here(common, &self.coordinator, pair, "w", NOW, slots)
    }

    fn read(&self) -> Option<usize> {
        karo_lane::compiler_places::read(&self.slots)
    }
}

// A refused set lays nothing for the builds, and another knob lays nothing.
#[test]
fn a_refused_set_of_the_compiler_places_and_another_knob_lay_nothing() {
    let at = Places::new("lane-tiers-places-refused");
    for (tree, pair) in [
        (at.coordinator.as_path(), "compiler-places=100"),
        (at.coordinator.as_path(), "compiler-places=8"),
        (at.coordinator.as_path(), "compiler-places"),
        (at.coordinator.as_path(), "short-places=100"),
        (at.dir.path(), "compiler-places=10"),
    ] {
        let said = super::set_here(&at.common, tree, pair, "w", NOW, &at.slots);
        assert_eq!(said.code, 2, "{pair}");
        let refused = "tiers: refused - nothing written: ";
        assert!(said.stderr.starts_with(refused), "{}", said.stderr);
    }
    assert!(unwritten(at.dir.path(), &at.coordinator));
    assert_eq!(at.set("builders=5").code, 0);
    assert!(!at.slots.exists());
}

// `compiler-places` is laid beside the tokens as it is recorded, so the next build reads it, and taken back the same way; the builds'
// other counts likewise, each in its own file.
#[test]
fn the_compiler_places_are_laid_where_builds_read_them_as_they_are_recorded() {
    let at = Places::new("lane-tiers-places");
    karo_text::env::set("HOME", at.dir.path());
    for (to, count) in [("compiler-places=10", 10), ("compiler-places=8", 8)] {
        let said = at.set(to);
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        let recorded = karo_lane::compiler_places::recorded(&at.common);
        assert_eq!((recorded, at.read()), (count, Some(count)));
    }
    let shown = super::show_here(&at.common, &at.slots).stdout;
    let added = shown.strip_prefix(&super::show(&at.common).stdout);
    assert_eq!(added, Some("builders start now on the logged-in account\n"));
    let short = karo_lane::compiler_places::SHORT;
    assert_eq!(at.set("short-places=3").code, 0);
    let told = (short.recorded(&at.common), short.read(&at.slots), at.read());
    assert_eq!(told, (3, Some(3), Some(8)));
}

// A file that cannot be written: the record stands, and both the set and the next look say what builds read, with its fix.
#[test]
fn compiler_places_that_builds_do_not_read_are_said_with_the_fix() {
    let mut at = Places::new("lane-tiers-places-lost");
    karo_text::env::set("HOME", at.dir.path());
    assert_eq!(at.set("compiler-places=10").code, 0);
    let file = at.dir.path().join("file");
    std::fs::write(&file, "").unwrap();
    let laid = std::mem::replace(&mut at.slots, file);
    let lost = at.set("compiler-places=9");
    assert_eq!(lost.code, 1);
    let want = "tiers: the record is written and builds do not read it yet (";
    assert!(lost.stderr.starts_with(want), "{}", lost.stderr);
    let shown = super::show_here(&at.common, &laid).stdout;
    let want = "compiler-places: the record says 9 and builds read 10 - echo 9 > ";
    assert!(shown.contains(want), "{shown}");
}

// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn the_map_work_knob_says_what_it_puts_on_hold() {
    let dir = repo("lane-tiers-map");
    let common = dir.path().join(".git");
    let coordinator = karo_gate_core::ci::layout_world::coordinator_tree(dir.path());
    let set = |pair: &str| super::set(&common, &coordinator, pair, "tooling first", NOW).stdout;
    let line = format!("\non hold: map since {NOW}, 0 open tasks wait");
    let off = set("map-work=off");
    assert!(off.contains(&line), "{off}");
    assert!(!set("map-work=on").contains("on hold"));
}

// Would catch a git that failed said as a tree with no name.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_folder_git_cannot_name_sets_no_knob() {
    let dir = karo_os::tempdir::TempDir::new("lane-tiers-none");
    let why = super::in_clone(&dir, &dir).unwrap_err();
    assert!(why.contains("git could not name the tree"), "{why}");
}

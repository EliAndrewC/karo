// The forms by which a suite can read the Makefile of the tree it stands in, those by which it names another's, and the files it names.

use super::reads;

const ROOT: &str = "ROOT=\"$(cd \"$HERE/../..\" && pwd)\"\n";

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.doubt_runs_it.
#[test]
fn the_trees_own_makefile_is_read_by_its_path_or_in_a_way_not_followed() {
    for line in [
        "make -s -f \"$ROOT/Makefile\" x",
        "cat \"$ROOT\"/scripts/make/*.mk",
        "cp -r \"$ROOT/scripts\" \"$T/\"",
        "cp -r \"$ROOT/scripts/.\" \"$T/\"",
        "ls \"$ROOT\"/scripts/*",
        "cp -r \"$ROOT/.\" \"$T/\"",
        "make -C \"$ROOT\" x",
        "( cd \"${ROOT}\" && make x )",
        "cat \"$ROOT/$f\"",
        "grep x \"$HERE/../../Makefile\"",
        "cat \"$(git rev-parse --show-toplevel)/$f\"",
        "R=\"$ROOT\"",
        "tree=${here%/tests/hooks}\nslot \"$tree\" x",
        "make -f \"${here%/tests/hooks}/Makefile\" x",
        "make -C \"${BASH_SOURCE[0]%%/tests/hooks/*}\" x",
        "copied() { cp \"$1/Makefile\" x; }\ncopied \"$ROOT\" y",
        "given() {\n  run \"$@\"\n}\ngiven \"$ROOT\" y",
        // check-5107's guard-log.sh and check-5083's check-tool-signals.sh, red there for what the tree held
        "OUT=$(cd \"$AT\" && env \"$HERE/$g.sh\" \"$mode\")",
        "CHECK=\"$HERE/../../scripts/gates/karo-gate.sh\"\nif \"$CHECK\" check tool-signals > out; then",
        "\"$ROOT/scripts/gates/karo-gate.sh\" check tool-signals",
    ] {
        assert!(reads(&[ROOT, line]).0, "{line}");
    }
    // set in one file and used in another
    assert!(reads(&["make -C \"$SRC\" x", "SRC=\"$HERE/../..\""]).0);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_makefile_of_the_suites_own_and_one_file_under_the_root_are_not_it() {
    for line in [
        "printf 'x:\\n' > \"$T/Makefile\"",
        "echo > Makefile; run 'git checkout Makefile'",
        "\"$ROOT/scripts/gates/karo-gate.sh\" x",
        "CHECK=\"$HERE/../../scripts/gates/karo-gate.sh\"\n\"$CHECK\" check tool-signals --root \"$T/r\"",
        "cp \"$ROOT\"/.settings/a.toml \"${ROOT}/rust/b\" x",
        "key \"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")/../..\" && pwd)/scripts/hooks/karo-guard.sh\"",
        "tree=${here%/tests/hooks}\n. \"$tree/scripts/hooks/lib/a.sh\"",
        "\"${BASH_SOURCE[0]%%/tests/hooks/*}/scripts/gates/karo-gate.sh\" x",
        "names() { mkdir -p \"$2/a\" && cp \"$1/rust/n.toml\" \"$2/a/\"; }\nnames \"$HERE/../..\" \"$C\" && cd \"$C\"",
    ] {
        assert!(!reads(&[ROOT, line]).0, "{line}");
    }
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.derived_from_code.
#[test]
fn a_file_named_by_the_root_is_read() {
    // check-5108's project-tools.sh, red for the names it read so
    let read = reads(&[
        ROOT,
        "sed -n p \"$ROOT/.settings/names.toml\"; cat \"${ROOT}\"/rust/a.rs. \"$T/no.toml\"",
    ])
    .1;
    assert_eq!(read, [".settings/names.toml", "rust/a.rs"]);
}

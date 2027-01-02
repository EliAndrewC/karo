use super::*;
use crate::checks::make_lists::cli;
use crate::checks::tests::{commit, put, repo};

// Would catch a way of naming a command passed over, and a longer name, a one-word name in prose or a path taken for the command.
// Asserts DISAGREEING_DOCUMENTS_SETTLED.wrong_one_corrected.
#[test]
fn each_way_of_naming_a_command_is_seen_and_what_only_looks_like_one_is_not() {
    let targets: BTreeSet<String> = ["old-run", "static", "map"].map(str::to_owned).into();
    for line in [
        "run make old-run again",
        "`make -s -C /x T=1 old-run`",
        "\t@$(MAKE) --no-print-directory old-run",
        "const CHAIN: &[&str] = &[\"old-run\"];",
        "static, old-run, hooks-test",
        "`old-run` | `static`",
        "old-run, static",
    ] {
        assert!(names(line, "old-run", &targets), "{line}");
    }
    for line in [
        "make old-runs",
        "make old-run-all",
        "scripts/old-run.sh",
        "the old-run guard, and more",
        "remake old-run",
        "make this old-run",
    ] {
        assert!(!names(line, "old-run", &targets), "{line}");
    }
    assert!(names("see make map", "map", &targets));
    assert!(!names("a \"map\", static", "map", &targets));
}

// Would catch the fault of F503.T105 handed in, a target removed with pages still naming it; and a refusal for a target only moved, for a
// record of its day, or for a line marked.
// Asserts DISAGREEING_DOCUMENTS_SETTLED.wrong_one_corrected.
#[test]
fn a_target_the_change_removes_is_refused_wherever_it_is_still_named() {
    let dir = repo("removed-targets");
    put(&dir, "Makefile", "root-run: x\n");
    put(&dir, "scripts/make/a.mk", "old-run: x\nmoved-run: x\n");
    put(
        &dir,
        "docs/a.md",
        "make old-run, make moved-run, make root-run\n",
    );
    put(&dir, "docs/x/history.md", "make old-run\n");
    put(
        &dir,
        "tests/t.sh",
        "! grep 'make old-run' # removed-name-ok: pins it gone\n",
    );
    put(
        &dir,
        "docs/process/audits/a.md",
        "ran make old-run\ncommand: make old-run\n",
    );
    put(&dir, ".tooling/templates/plan.md", "make old-run\n");
    commit(&dir);
    put(&dir, "Makefile", "x := 1\n");
    put(&dir, "scripts/make/a.mk", "x = 1\n");
    put(&dir, "scripts/make/b.mk", "moved-run: x\n");
    put(&dir, "rust/new.rs", "say(\"make root-run\");\n");
    let got = cli(&["--delta".to_owned(), dir.display().to_string()]);
    assert_eq!(got.code, 1);
    let found: Vec<&str> = got
        .stderr
        .lines()
        .map(|l| l.split(", a make").next().unwrap_or(l))
        .collect();
    assert_eq!(
        found,
        [
            "check-make-lists: .tooling/templates/plan.md:1: names `old-run`",
            "check-make-lists: docs/a.md:1: names `old-run`",
            "check-make-lists: docs/a.md:1: names `root-run`",
            "check-make-lists: docs/process/audits/a.md:2: names `old-run`",
            "check-make-lists: rust/new.rs:1: names `root-run`",
        ]
    );
    put(&dir, "docs/a.md", "make moved-run\n");
    put(&dir, "docs/process/audits/a.md", "ran make old-run\n");
    put(&dir, ".tooling/templates/plan.md", "nothing\n");
    put(&dir, "rust/new.rs", "say(\"nothing\");\n");
    assert_eq!(
        cli(&["--delta".to_owned(), dir.display().to_string()]).code,
        0
    );
}

// Would catch a search git could not make passed as one that found nothing.
// Asserts DISAGREEING_DOCUMENTS_SETTLED.wrong_one_corrected.
#[test]
fn a_search_git_cannot_make_is_said() {
    let dir = karo_os::tempdir::TempDir::new("removed-targets-no-git");
    let said = grep(&dir, &["-e", "x", "--", ":(nonsense)x"]).unwrap_err();
    assert!(said.starts_with("git grep: "), "{said}");
}

// Catches a target taken from one make file and held by another read as gone, and a search that never ran said without its reason.
// Asserts DISAGREEING_DOCUMENTS_SETTLED.wrong_one_corrected.
#[test]
fn a_target_still_made_is_not_gone_and_a_search_that_could_not_start_says_why() {
    let dir = repo("removed-targets-moved");
    put(&dir, "Makefile", "moved-run: x\n");
    commit(&dir);
    let taken = BTreeSet::from(["moved-run".to_owned()]);
    assert_eq!(named(&dir, &taken), Ok(Vec::new()));
    assert_eq!(not_run("no git"), "git grep: no git");
}

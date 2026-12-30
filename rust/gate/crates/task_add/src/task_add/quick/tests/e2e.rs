// What the real `make` lists of a quick, and what reaches a check through the real `make` and `sh`.

use karo_os::tempdir::TempDir;

use super::super::{again, lines, run, Before};
use crate::held::real_quick;
use crate::task_add::tests::quick_repo;

// `make quick` is one wrapper line, `$(MAKE) _quick` between two clock reads, and `make -n quick` lists that line before the sub-make's
// own. Taken for a check it would run every check again, write the stamp and run the check set aside; and as `make -n` runs that line for
// real, the listing would log a Phase line. Nor is the judgment of its time a check of what is written. The checks alone are listed and run.
#[test]
fn a_timed_quick_lists_its_checks_and_not_the_make_that_runs_them() {
    let (_dir, root) = quick_repo("task-add-quick-timed");
    real_quick();
    karo_gate_core::ci::fixtures::put(&root, "early.sh", "exit 0\n");
    let checks = "\t@sh early.sh\n\t@touch ruffed # python3 -m ruff check karo/\n\t@touch unread # building-maps building-programs --check\n";
    karo_gate_core::ci::fixtures::put(
        &root,
        "Makefile",
        &format!("TIMED = t0=0; $(3); rc=$$?; touch phased; exit $$rc\nquick:\n\t@$(call TIMED,quick,quick,$(MAKE) --no-print-directory _quick)\n\t$(if $(FROM_PREFLIGHT),,@touch judged)\n_quick:\n{checks}\t@printf 'clean\\n' > printed\n\t@touch stamped # state write green-local quick\n"),
    );
    let lines = lines(&root).unwrap();
    assert_eq!(
        lines,
        ["sh early.sh", "touch ruffed # python3 -m ruff check karo/"]
    );
    assert!(run(&root, &lines, &Vec::new()).is_empty());
    let ran: Vec<_> = ["ruffed", "phased", "judged", "stamped", "unread", "printed"]
        .into_iter()
        .filter(|f| root.join(f).exists())
        .collect();
    assert_eq!(ran, ["ruffed"]);
}

// Asserts WORK_COMPARED_WITH_DEVELOP.handed_in_from_staging.
// Catches a filing's checks judging the work it was filed beside: a commit `staging` lacks, an edit and a new file not committed. Each check
// notes what the sides it is handed differ in: the filing alone, then nothing in the second run, which asks the red one only. The tree's
// own index is left as it was.
#[test]
fn a_filing_s_checks_are_handed_what_it_wrote_and_its_second_run_is_the_red_ones() {
    let (_dir, root) = quick_repo("task-add-quick-base");
    real_quick();
    let git = |args: &[&str]| karo_gate_core::record::repo::git(&root, args);
    let put = |path: &str, text: &str| karo_gate_core::ci::fixtures::put(&root, path, text);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let notes = TempDir::new("task-add-quick-notes");
    let note = |to: &str| {
        let to = notes.path().join(to).display().to_string();
        format!("\t@echo \"$$KARO_DELTA_BASE $$KARO_TREE_READ\" >> {to}")
    };
    let make = format!("quick:\n{}\n{}; false\n", note("green"), note("red"));
    put("Makefile", &make);
    put("code.rs", "// committed\n");
    git(&["add", "-A"]);
    git(&["commit", "-qm", "the builder's own"]);
    put("code.rs", "// edited\n");
    put("new.rs", "// new\n");
    let index = git(&["status", "--porcelain"]);
    let lines = lines(&root).unwrap();
    let before = Before::of(&root);
    put("specs/filed.md", "filed\n");
    let with = run(&root, &lines, &before.sides());
    std::fs::remove_file(root.join("specs/filed.md")).unwrap();
    assert_eq!(again(&root, &lines, &with, &before.sides()), with);
    let wrote = ["green", "red"].map(|f| {
        let said = std::fs::read_to_string(notes.path().join(f)).unwrap();
        let of = |row: &str| {
            let words: Vec<_> = row.split(' ').collect();
            assert_eq!(words[2], root.display().to_string());
            let named = git(&["diff", "--name-only", words[0], words[1]]);
            named.trim().to_owned()
        };
        said.lines().map(of).collect::<Vec<_>>()
    });
    assert_eq!(wrote[0], ["specs/filed.md"]);
    assert_eq!(wrote[1], ["specs/filed.md", ""]);
    assert_eq!(git(&["status", "--porcelain"]), index);
}

// Asserts WORK_COMPARED_WITH_DEVELOP.handed_in_from_staging.
// Catches a filing's checks handed nothing where the tree cannot be written: they read what `staging` lacks, or their own base where there
// is no `staging`. An index that is gone stands for whatever keeps it from writing one.
#[test]
fn a_tree_git_cannot_write_leaves_the_checks_staging_s_base() {
    let (_dir, root) = quick_repo("task-add-quick-unwritten");
    let git = |args: &[&str]| karo_gate_core::record::repo::git(&root, args);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let head = git(&["rev-parse", "HEAD"]).trim().to_owned();
    let index = git(&["rev-parse", "--path-format=absolute", "--git-path", "index"]);
    std::fs::remove_file(index.trim()).unwrap();
    let sides = || Before::of(&root).sides();
    assert_eq!(sides(), [(karo_gate_core::delta_base::VAR, head)]);
    git(&["update-ref", "-d", "refs/heads/staging"]);
    assert_eq!(sides(), []);
}

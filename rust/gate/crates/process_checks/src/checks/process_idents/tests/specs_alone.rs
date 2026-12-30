// A change under `specs/` alone, judged with no grep of the tree, and each change that still asks the whole check.

use karo_gate_core::ci::fixtures::git;
use karo_gate_core::delta_base;

use super::super::{ASKED, DIR};
use super::layouts::new_ident;
use super::{refused, run};
use crate::checks::tests::{held as repo, put};
use crate::checks::Outcome;

const TASKS: &str = "specs/open/features/483-some-feature/tasks.md";

// A tree with one new-layout ident and one feature, committed.
fn standing(slug: &str) -> karo_os::tempdir::TempDir {
    let root = repo(slug);
    new_ident(&root, "NEW_RULE");
    put(&root, TASKS, "- [ ] T1 open\n");
    put(&root, "docs/a.md", "A page.\n");
    commit(&root);
    root
}

fn commit(root: &std::path::Path) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "standing"]);
}

// The check run on `root` against `base`, and whether it was the whole check, told by its grep of the tree.
fn against(base: &str, root: &std::path::Path, args: &[&str]) -> (Outcome, bool) {
    ASKED.with(|a| a.borrow_mut().clear());
    let out = delta_base::with(base, || run(root, args));
    (out, ASKED.with(|a| a.borrow().contains(&"grep")))
}

// Catches a filing charged for the whole tree again, and a filing's own red lost with the reading left out.
#[test]
fn a_change_under_specs_alone_reads_its_task_lines_and_no_tree() {
    let root = standing("pi-specs-alone");
    put(&root, TASKS, "- [ ] T1 open\n- [ ] T2 filed\n");
    put(
        &root,
        "specs/open/features/483-some-feature/plan/01.md",
        "### T2\n",
    );
    for args in [&[][..], &["--delta"]] {
        let (out, whole) = against("HEAD", &root, args);
        assert_eq!((out.code, whole), (0, false), "{}", out.stderr);
    }
    let (out, _) = against("HEAD", &root, &[]);
    assert!(
        out.stdout.contains("2 file(s) changed, all under specs/")
            && out.stdout.ends_with("; what is owed not read\n"),
        "{}",
        out.stdout
    );
    put(&root, TASKS, "- [x] T1 done, changes `NEW_RULE.the_rule`\n");
    for args in [&[][..], &["--delta"]] {
        let (out, whole) = against("HEAD", &root, args);
        refused(&out, "483 T1 changes NEW_RULE.the_rule, and");
        assert!(!whole);
    }
}

// Catches a filing charged for the whole tree because of the code it was filed beside: the base is that tree with its code, and the tree read
// is that and the filing, so an edit and a new file git does not track are in neither's difference.
#[test]
fn a_filing_beside_uncommitted_code_reads_its_task_lines_and_no_tree() {
    let root = standing("pi-specs-beside");
    put(&root, "docs/a.md", "A page, changed.\n");
    put(&root, "docs/new.md", "A new page.\n");
    let written = || {
        git(&root, &["add", "-A"]);
        let tree = git(&root, &["write-tree"]);
        git(&root, &["reset", "-q"]);
        tree
    };
    let before = written();
    let base = git(
        &root,
        &["commit-tree", &before, "-p", "HEAD", "-m", "before"],
    );
    put(&root, TASKS, "- [ ] T1 open\n- [ ] T2 filed\n");
    let read = format!("{} {}", written(), root.display());
    let (out, whole) = karo_base::untracked::given(&read, || against(&base, &root, &[]));
    assert_eq!((out.code, whole), (0, false), "{}", out.stderr);
    assert!(out.stdout.contains("1 file(s) changed, all under specs/"));
}

// Catches a judgment lost: each change here can turn the whole check red, or names no base to be read against.
#[test]
fn a_change_that_reaches_more_is_given_the_whole_check() {
    let root = standing("pi-specs-more");
    let since = |base: &str, what: &str| {
        let (out, whole) = against(base, &root, &[]);
        assert!(whole, "{what}");
        out
    };
    let asks = |what: &str| since("HEAD", what);
    assert_eq!(asks("nothing").code, 0);
    // a path outside `specs/`, and one moved out of `docs/`: both its paths count
    put(&root, "docs/a.md", "A page, changed.\n");
    asks("docs");
    git(&root, &["checkout", "-q", "--", "docs/a.md"]);
    git(
        &root,
        &[
            "mv",
            "docs/a.md",
            "specs/open/features/483-some-feature/a.md",
        ],
    );
    asks("moved");
    git(&root, &["reset", "-q", "--hard"]);
    // a checklist wherever it stands
    let list = "specs/open/features/483-some-feature/self-assessment.md";
    put(&root, list, "No tag.\n");
    refused(&asks("checklist"), "is a checklist with no");
    std::fs::remove_file(root.join(list)).unwrap();
    // a path an ident's own file names, added and then deleted
    let named = "specs/open/features/483-some-feature/request.md";
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        &format!("His words: {named}.\n"),
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    put(&root, named, "His words.\n");
    refused(&asks("added"), "refs.json is stale, its names");
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    std::fs::remove_file(root.join(named)).unwrap();
    asks("deleted, uncommitted");
    // the whole check reads the index, so it says the deletion once it is committed
    commit(&root);
    refused(&since("HEAD^", "deleted"), "refs.json is stale, its names");
    git(&root, &["reset", "-q", "--hard", "HEAD^"]);
    // no base named: validation's own run
    ASKED.with(|a| a.borrow_mut().clear());
    assert_eq!(run(&root, &[]).code, 0);
    assert!(ASKED.with(|a| a.borrow().contains(&"grep")));
}

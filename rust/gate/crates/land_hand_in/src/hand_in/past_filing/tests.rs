// Which moves of `staging` a hand-in reads nothing of; the carry itself is tested in `hand_in/tests/staged.rs`.

use super::unread;

fn reads_none(moved: &[&str], work: &[&str]) -> bool {
    let all = |p: &[&str]| p.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
    unread(&all(moved), &all(work))
}

#[test]
fn only_another_feature_s_spec_files_are_unread() {
    let work = [
        "rust/a.rs",
        "specs/open/features/501-x/tasks.md",
        "specs/notes.md",
    ];
    for moved in [
        vec![
            "specs/open/features/500-y/tasks.md",
            "specs/open/features/500-y/plan.md",
        ],
        vec!["specs/open/features/498-z/tasks.md"],
        vec!["specs/other.md"],
        vec![],
    ] {
        assert!(reads_none(&moved, &work), "{moved:?}");
    }
    for moved in [
        "specs/open/features/501-x/plan.md",
        "specs/notes.md",
        "rust/b.rs",
        "docs/process/audits/x.md",
    ] {
        let none = reads_none(&["specs/open/features/500-y/tasks.md", moved], &work);
        assert!(!none, "{moved}");
    }
}

// Catches a commit made of a merge git refused.
#[test]
fn a_merge_git_refuses_leaves_the_whole_carry_owed() {
    use super::super::tests::{found_saying, pool, refusing, stepping};
    let (_dir, _root, tree) = pool("past-filing-refused");
    let git = |args: &[&str]| karo_gate_core::ci::fixtures::git(&tree, args);
    let base = git(&["rev-parse", "HEAD"]);
    let f = found_saying(&tree, "9001 T01: the work");
    let mut hand = super::super::hand_of(&f, super::super::Named::default()).unwrap();
    hand.base.clone_from(&base);
    stepping(refusing("merge-tree", "vetoed"));
    assert_eq!(super::made(&hand, &base, &base), Ok(None));
    assert_eq!(super::carried(&mut hand, &base, &base), None);
}

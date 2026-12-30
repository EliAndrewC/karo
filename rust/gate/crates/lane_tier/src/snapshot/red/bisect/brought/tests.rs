// One change taken out of a prefix, or none where a later one edits what it adds.

use super::super::tests::at_first;
use super::*;

// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_change_comes_out_of_a_prefix_unless_a_later_one_edits_its_file() {
    let (dir, c) = at_first(
        "brought-without",
        &[("bad.txt", "b\n"), ("two.txt", "2\n"), ("bad.txt", "c\n")],
    );
    let at = |k: usize| git(dir.path(), &["checkout", "-q", "--detach", &c[k - 1]]).unwrap();
    at(2);
    let (i, of, base, revert) = without(dir.path(), &c, &[], (0, 2)).unwrap().unwrap();
    assert_eq!((i, &of, base), (0, &c[0], 2));
    let names = git(dir.path(), &["ls-tree", "--name-only", &revert]).unwrap();
    assert_eq!(names.lines().collect::<Vec<_>>(), ["a.txt", "two.txt"]);
    at(3);
    assert!(without(dir.path(), &c, &[], (0, 3)).unwrap().is_none());
    let left = git(dir.path(), &["status", "--porcelain"]).unwrap();
    assert_eq!(left, "", "the tree is left as it was");
}

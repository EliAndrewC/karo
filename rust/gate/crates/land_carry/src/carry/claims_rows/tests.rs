// The blocks file beside the claims index.

use super::*;

// Would catch a blocks file that already stands so written and told as resolved again.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn blocks_that_stand_so_already_are_left() {
    let dir = karo_os::tempdir::TempDir::new("claims-stand");
    let root = dir.path();
    let git = |words: &[&str]| {
        let said = karo_os::testkit::git::run(&root.to_string_lossy(), words);
        assert!(said.ok(), "{}", said.err);
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(root.join(INDEX).parent().unwrap()).unwrap();
    std::fs::create_dir_all(root.join(BLOCKS).parent().unwrap()).unwrap();
    std::fs::write(root.join(INDEX), "{}\n").unwrap();
    std::fs::write(root.join(BLOCKS), "{}\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "base"]);
    let unmerged = [INDEX.to_owned()];
    written(root, "HEAD", &unmerged).unwrap();
    assert_eq!(written(root, "HEAD", &unmerged), Ok(None));
}

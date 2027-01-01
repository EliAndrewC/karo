use std::path::Path;

use super::text;
use karo_text::names::STAGING;

const FILE: &str = "a/set.toml";

fn git(at: &Path, args: &[&str]) -> String {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let said = super::git(at, &[&who[..], args].concat());
    said.unwrap_or_else(|| panic!("{args:?}")).trim().to_owned()
}

// `staging` moved onto a commit in which the file reads `to`, none taking it out; the tree put back where it stood, as it read there.
fn staged(at: &Path, to: Option<&str>) {
    let was = git(at, &["rev-parse", "HEAD"]);
    git(at, &["checkout", "-q", "--detach", "-f", *STAGING]);
    std::fs::create_dir_all(at.join("a")).unwrap();
    match to {
        Some(to) => std::fs::write(at.join(FILE), to).unwrap(),
        None => std::fs::remove_file(at.join(FILE)).unwrap(),
    }
    git(at, &["add", "-A"]);
    git(at, &["commit", "-q", "-m", "set"]);
    git(at, &["update-ref", *STAGING, "HEAD"]);
    git(at, &["checkout", "-q", "--detach", "-f", &was]);
}

// Asserts TASK_TICK_BRANCH.waits_read_develop.
// Would catch a setting followed only once the tree is moved, and a change the tree alone has passed over for an older text.
#[test]
fn a_tree_left_behind_gives_staging_s_text_and_one_that_changed_the_file_its_own() {
    let clone = crate::testkit::clone_at("newest");
    let at: &Path = &clone;
    let now = || text(at, FILE);
    std::fs::create_dir_all(at.join("a")).unwrap();
    std::fs::write(at.join(FILE), "own").unwrap();
    assert_eq!(now().as_deref(), Some("own"), "no staging");
    std::fs::remove_dir_all(at.join("a")).unwrap();
    git(at, &["commit", "-q", "--allow-empty", "-m", "first"]);
    git(at, &["update-ref", *STAGING, "HEAD"]);
    assert_eq!(now(), None);
    // added since the tree's commit
    staged(at, Some("one"));
    assert_eq!(now().as_deref(), Some("one"));
    git(at, &["checkout", "-q", "--detach", *STAGING]);
    staged(at, Some("two"));
    staged(at, Some("three"));
    assert_eq!(now().as_deref(), Some("three"), "left at one");
    {
        let _one = crate::ref_tips::Reading::begin();
        assert_eq!(now().as_deref(), Some("three"), "left at one, in a reading");
        // the tree's text is staging's: no log is asked (S3579)
        std::fs::write(at.join(FILE), "three").unwrap();
        let logs = std::rc::Rc::new(std::cell::Cell::new(0));
        let count = std::rc::Rc::clone(&logs);
        let asked = move |cmd: &std::process::Command, _: &str| {
            count.set(count.get() + usize::from(cmd.get_args().any(|a| a == "log")));
            None
        };
        let before = crate::spawn::answering(Some(std::rc::Rc::new(asked)));
        assert_eq!(now().as_deref(), Some("three"));
        crate::spawn::answering(before);
        assert_eq!(logs.get(), 0);
    }
    // filed from the tree, the tree not moved: one that staging has replaced since
    std::fs::write(at.join(FILE), "two").unwrap();
    assert_eq!(now().as_deref(), Some("three"));
    std::fs::write(at.join(FILE), "mine").unwrap();
    assert_eq!(now().as_deref(), Some("mine"));
    std::fs::remove_file(at.join(FILE)).unwrap();
    assert_eq!(now(), None, "taken out by the tree");
    staged(at, None);
    assert_eq!(now(), None, "taken out on staging");
    assert_eq!(text(&at.join("gone"), FILE), None);
}

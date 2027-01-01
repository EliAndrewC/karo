// A switch set in a tree that stands behind `staging`.

use super::*;

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
// Would catch a switch put back at its default in a tree left behind staging, where the entry taken out reads as the one staging replaced: the
// set would say it was done and staging's value would go on.
#[test]
fn a_default_set_in_a_tree_left_behind_is_written_out_and_stands() {
    let clone = karo_os::testkit::clone_at("tiers-set-behind");
    let at: &Path = &clone;
    let git = |args: &[&str]| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        karo_os::newest::git(at, &[&who[..], args].concat()).unwrap()
    };
    let staging = *karo_text::names::STAGING;
    git(&["commit", "-q", "--allow-empty", "-m", "first"]);
    let first = git(&["rev-parse", "HEAD"]);
    write(at, &json!({BUILDER_REUSE: {"state": "warm"}}).to_string());
    git(&["add", ".settings"]);
    git(&["commit", "-q", "-m", "set"]);
    git(&["update-ref", staging, "HEAD"]);
    git(&["checkout", "-q", "--detach", first.trim()]);
    let done = set(at, BUILDER_REUSE, "fresh", BY).unwrap();
    assert_eq!((done.from.as_str(), done.to.as_str()), ("warm", "fresh"));
    assert_eq!(value(at, BUILDER_REUSE), Ok("fresh".to_owned()));
    let text = std::fs::read_to_string(at.join(SWITCHES)).unwrap();
    assert!(text.contains("state = \"fresh\""), "{text}");
}

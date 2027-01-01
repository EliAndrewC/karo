// A tree left behind `staging`, asked for its settings: what `staging` set since, what the tree set itself, and the answer kept.

use std::path::{Path, PathBuf};

use karo_os::newest;
use karo_os::testkit::{clone_at, knobs::write};
use karo_text::names::STAGING;
use serde_json::json;

use super::super::list::LIST;
use super::super::{value, BUILDER_REUSE, EMBED_PLACES};
use super::{kept_at, texts, KEPT, SWITCHES};

const WHO: [&str; 4] = ["-c", "user.name=t", "-c", "user.email=t@t"];

fn git(at: &Path, args: &[&str]) -> String {
    let said = newest::git(at, &[&WHO[..], args].concat());
    said.expect("git").trim().to_owned()
}

fn committed(at: &Path) -> String {
    git(at, &["add", "-A"]);
    git(at, &["commit", "-q", "--allow-empty", "-m", "set"]);
    git(at, &["rev-parse", "HEAD"])
}

// `staging` moved onto a commit made by `change`, the tree left on the commit it stood at.
fn staged(at: &Path, change: impl Fn()) {
    let was = git(at, &["rev-parse", "HEAD"]);
    git(at, &["checkout", "-q", "--detach", "-f", *STAGING]);
    change();
    committed(at);
    git(at, &["update-ref", *STAGING, "HEAD"]);
    git(at, &["checkout", "-q", "--detach", "-f", &was]);
}

fn reuse(at: &Path) -> String {
    value(at, BUILDER_REUSE).unwrap()
}

fn places(at: &Path) -> String {
    value(at, EMBED_PLACES).unwrap()
}

fn kept(at: &Path) -> PathBuf {
    kept_at(at, SWITCHES).unwrap()
}

// Asserts TASK_TICK_BRANCH.waits_read_develop.
// Would catch a switch followed only once the tree is moved, one set in the tree lost to an older one, and a set of one switch in a tree left
// behind that holds every other at the tree's age.
#[test]
fn each_switch_of_a_tree_left_behind_is_staging_s_unless_the_tree_set_it() {
    let clone = clone_at("followed");
    let at: &Path = &clone;
    committed(at);
    git(at, &["update-ref", *STAGING, "HEAD"]);
    let set = |body: serde_json::Value| move || write(at, &body.to_string());
    assert_eq!(reuse(at), "fresh");
    assert!(!kept(at).exists(), "the tree stands at staging");
    // the tree's commit holds no record at all
    staged(at, set(json!({BUILDER_REUSE: {"state": "warm"}})));
    assert!(!at.join(SWITCHES).exists());
    assert_eq!(reuse(at), "warm");
    // another switch set here, in a text that staging never held
    set(json!({EMBED_PLACES: {"state": "3"}}))();
    assert_eq!((reuse(at), places(at)), ("warm".into(), "3".into()));
    // the same switch set here and not filed stands, over each later one of staging's that is another
    set(json!({BUILDER_REUSE: {"state": "fresh", "utc": "now"}}))();
    assert_eq!(reuse(at), "fresh");
    // taken out on staging again: its default, where the tree holds what staging held
    std::fs::remove_dir_all(at.join(".settings")).unwrap();
    git(at, &["checkout", "-q", "--detach", *STAGING]);
    staged(at, set(json!({EMBED_PLACES: {"state": "2"}})));
    assert_eq!((reuse(at), places(at)), ("fresh".into(), "2".into()));
    // a record staging does not hold any more, or one that does not parse there, leaves the tree's own
    staged(at, set(json!("broken")));
    assert_eq!((reuse(at), places(at)), ("warm".into(), "1".into()));
    staged(at, || std::fs::remove_file(at.join(SWITCHES)).unwrap());
    std::fs::remove_file(kept(at)).unwrap();
    assert_eq!((reuse(at), places(at)), ("warm".into(), "1".into()));
    assert!(kept(at).exists(), "git is not asked at each read");
}

// Asserts TASK_TICK_BRANCH.waits_read_develop.
// Would catch a value set on staging refused, or a default moved there not read, because the tree's list of settings is as old as the tree.
#[test]
fn the_list_of_the_settings_is_followed_row_by_row_with_the_values() {
    let clone = clone_at("followed-list");
    let at: &Path = &clone;
    let row = |default: &str, more: &str| json!({"takes": ["a", "b", more], "default": default});
    let list = |rows: serde_json::Value| {
        std::fs::create_dir_all(at.join(".settings")).unwrap();
        std::fs::write(at.join(LIST), rows.to_string()).unwrap();
    };
    list(json!({"one": row("a", "a"), "two": row("a", "a"), "gone": row("a", "a")}));
    committed(at);
    git(at, &["update-ref", *STAGING, "HEAD"]);
    staged(at, || {
        list(json!({"one": row("a", "c"), "two": row("b", "a"), "new": row("b", "b")}));
        write(at, r#"{"one": {"state": "c"}}"#);
    });
    let read = ["one", "two", "new"].map(|n| value(at, n).unwrap());
    assert_eq!(read, ["c", "b", "b"]);
    assert!(value(at, "gone").is_err());
    // a name only the build knows is still answered
    assert_eq!(reuse(at), "fresh");
}

// Asserts TASK_TICK_BRANCH.waits_read_develop.
// Would catch a hook that starts a git at each read of a switch, and a kept answer given for another text or another commit.
#[test]
fn the_answer_is_kept_for_every_process_until_staging_or_the_tree_moves() {
    let clone = clone_at("followed-kept");
    let at: &Path = &clone;
    committed(at);
    git(at, &["update-ref", *STAGING, "HEAD"]);
    let warm = json!({BUILDER_REUSE: {"state": "warm"}}).to_string();
    staged(at, || write(at, &warm));
    // another process, with nothing kept in it
    let fresh = || {
        KEPT.take();
        reuse(at)
    };
    assert_eq!(fresh(), "warm");
    let file = kept(at);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("warm", "fresh")).unwrap();
    assert_eq!(fresh(), "fresh", "read from the file, git not asked");
    // the same process reads no file again
    std::fs::remove_file(&file).unwrap();
    assert_eq!(reuse(at), "fresh");
    std::fs::write(&file, text.replace("warm", "fresh")).unwrap();
    staged(at, || {
        write(at, &json!({EMBED_PLACES: {"state": "2"}}).to_string())
    });
    assert_eq!((fresh(), places(at)), ("fresh".into(), "2".into()));
    staged(at, || write(at, &warm));
    assert_eq!(fresh(), "warm");
}

// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn an_object_s_text_is_read_by_its_length_and_a_missing_one_is_none() {
    let said = b"a1 blob 3\na\nb\nx:y missing\na2 blob 0\n\na3 blob 9\ncut";
    let read = texts(said);
    let some = |t: &str| Some(t.to_owned());
    assert_eq!(read, [some("a\nb"), None, some(""), some("cut")]);
}

// Would catch a record that does not read replaced by another text than the tree's own.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
// SLOW: a clone and a commit on staging for the followed record
// SLOW: a clone and a commit on staging for the followed record
#[test]
fn a_record_that_does_not_read_is_the_tree_s_own() {
    let clone = clone_at("followed-unread");
    let at: &Path = &clone;
    committed(at);
    git(at, &["update-ref", *STAGING, "HEAD"]);
    staged(at, || write(at, "{}"));
    let own = "not json".to_owned();
    assert_eq!(super::record(at, own.clone()), own);
}

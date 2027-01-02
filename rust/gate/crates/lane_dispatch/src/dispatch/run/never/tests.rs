// Would catch a task that waits on nothing left unsaid, the same set said at each sweep, or one come again after its mend left unsaid.

use std::path::Path;

use karo_gate_core::ci::fixtures::put;
use karo_lane::lane_wake::take_unread_split;

use super::{first, said};
use crate::dispatch::stand::{git, repo};

const NOW: &str = "2026-12-31T15:05:00Z";
const FILE: &str = "specs/open/standalone-tasks/S1.md";

fn waiting(t: &Path, on: &str) {
    put(
        t,
        FILE,
        &format!("---\nid: S1\ntitle: t\nwaits-on: {on}\n---\n"),
    );
    git(t, &["add", "-A"]);
    git(t, &["commit", "-qm", "s"]);
    git(t, &["branch", "-f", "staging"]);
}

// Asserts nothing of a process: the fault of S3306.
#[test]
fn never_said_once_for_each_set() {
    let (t, common) = repo("s3306-never");
    assert!(said(&common, NOW).is_empty());
    assert_eq!(first(t.path()), "");
    waiting(t.path(), "S9");
    assert_eq!(said(&common, NOW).len(), 2);
    let woke: Vec<String> = take_unread_split(&common)
        .into_iter()
        .filter(|(_, info)| !info)
        .map(|(l, _)| l)
        .collect();
    let held = woke[0].starts_with("lane: S1 waits on S9, which no task file");
    assert!(held, "{woke:?}");
    assert!(first(t.path()).ends_with(" - and "));
    assert!(said(&common, NOW).is_empty());
    waiting(t.path(), "");
    assert_eq!(said(&common, NOW).len(), 1);
    waiting(t.path(), "S9");
    assert_eq!(said(&common, NOW).len(), 2);
}

// Would catch a round that met on `staging` left unsaid, said at each sweep, or one a hold closes passed over.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
// SLOW: commits to a real repository, whose `staging` the sweep reads the round from
#[test]
fn a_standing_round_is_said_once() {
    let (t, common) = repo("s3706-round");
    waiting(t.path(), "S2");
    put(
        t.path(),
        "specs/open/standalone-tasks/S2.md",
        "---\nid: S2\ntitle: t\nwaits-on: S1\n---\n",
    );
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-qm", "r"]);
    git(t.path(), &["branch", "-f", "staging"]);
    assert_eq!(said(&common, NOW).len(), 2);
    let woke = take_unread_split(&common);
    let held = woke[0].0.contains("S1 waits on S2, which waits on S1");
    assert!(held, "{woke:?}");
    assert!(said(&common, NOW).is_empty());
    waiting(t.path(), "");
    assert_eq!(said(&common, NOW).len(), 1);
    waiting(t.path(), "S2");
    assert_eq!(said(&common, NOW).len(), 2);
}

// Would catch a hold's or a report's names read as no task, so its round is missed, or a lane repair read as one.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_held_name_is_worded_as_a_wait_words_it() {
    let words = ["468 T108", "standalone-tasks S12", "468", "S7", "r224"].map(super::word);
    let words: Vec<&str> = words.iter().map(|w| w.as_deref().unwrap_or("-")).collect();
    assert_eq!(words, ["F468.T108", "S12", "F468", "S7", "-"]);
}

// Catches a hold on a feature's close that is not read as a wait on that feature, or one on another condition read as a wait.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_hold_waits_on_the_feature_it_names_and_on_no_other_condition() {
    let (t, common) = repo("t538-never-held");
    let hold = |name: &str, on: &str| {
        let (names, on) = ([name.to_owned()], [on.to_owned()]);
        karo_lane::pool_hold::set_as(&common, &names, ("a reason", NOW), (None, &on)).unwrap();
    };
    hold("900 T1", "F901");
    hold("900 T2", "GM");
    let held = super::unfiled(&common, t.path(), 0.0);
    let on = |who: &str| held.iter().find(|(w, _)| w == who).unwrap().1.clone();
    assert_eq!(on("F900.T1"), ["F901"]);
    assert!(on("F900.T2").is_empty());
}

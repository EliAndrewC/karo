// Would catch a wish of the GM's said at every sweep, never, under a pause, or again with the next one.

use karo_gate_core::ci::fixtures::put;
use karo_lane::lane_wake::take_unread_split;
use karo_lane::pool_hold;

use super::super::tests::{designate, moves_named};
use super::{said, FILE, WISHES};
use crate::dispatch::stand::{git, repo};

// Asserts POOL_TREES_KEPT_BUSY.wishes_outside_said.
#[test]
fn a_wish_nobody_designated_is_said_once() {
    let (t, common) = repo("s3480-wishes");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let wish = |id: &str| {
        let text =
            format!("---\nid: {id}\ntitle: t\ntype: Lane\npurpose: to see {id}\n---\n\ntext\n");
        put(
            t.path(),
            &format!("specs/open/standalone-tasks/{id}.md"),
            &text,
        );
        git(t.path(), &["add", "-A"]);
        git(t.path(), &["commit", "-qm", id]);
        git(t.path(), &["branch", "-f", "staging"]);
    };
    let at = |hours: u64| karo_os::iso::utc(karo_os::iso::now_secs() + hours * 3600);
    let ask = |hours: u64| said(&common, &at(hours), false).len();
    wish("S1");
    assert_eq!(ask(72), 0);
    designate(&common, &["standalone S9"], "d1");
    pool_hold::pause(&common, "the GM", "t").unwrap();
    assert_eq!(ask(72), 0);
    pool_hold::resume(&common).unwrap();
    // too young, and the next look an hour on
    assert_eq!(ask(24), 0);
    assert_eq!(ask(72), 2);
    assert_eq!(ask(74), 0);
    wish("S2");
    assert_eq!(ask(74), 0);
    assert_eq!(ask(76), 2);
    let all = take_unread_split(&common).into_iter();
    let woke: Vec<String> = all.filter(|(_, info)| !info).map(|(l, _)| l).collect();
    assert_eq!(woke.len(), 2, "{woke:?}");
    let held = woke[0].contains("lane: 1 task(s) that came of the GM's words");
    assert!(held, "{woke:?}");
    let held_2 =
        woke[1].contains("standalone S2 (not their words: to see S2)") && !woke[1].contains("S1");
    assert!(held_2, "{woke:?}");
    assert_eq!(moves_named(&common, WISHES).len(), 2);
    // a note that cannot be written keeps it unsaid
    let note = karo_text::names::lane_dir(&common).join(FILE);
    std::fs::remove_file(&note).unwrap();
    std::fs::create_dir_all(note.join("x")).unwrap();
    assert_eq!(ask(80), 0);
}

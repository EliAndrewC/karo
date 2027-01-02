use std::path::Path;

use super::super::super::events::ts;
use super::super::super::feature_report::tests::{git, put};
use super::super::window;

fn commit(root: &Path, when: &str, files: &[(&str, &str)]) {
    for (p, text) in files {
        put(root, p, text);
    }
    git(root, when, &["add", "-A"]);
    git(root, when, &["commit", "-q", "-m", "x"]);
}

fn told(root: &Path, from: &str, only: &str) -> String {
    let at = |t: &str| ts(t).unwrap();
    let w = (at(from), at("2026-12-01T23:00:00Z"));
    let text = window(root, w, only, &[]).unwrap();
    text.split_once("## The share withdrawn")
        .unwrap()
        .1
        .to_owned()
}

// Would catch a withdrawal not counted in any of its forms (a file's field, an old list's line or the one under it, a spec's status), the word alone in a title taken for one, a feature only
// closed in the window counted as filed in it, a task moved away counted as finished, and a share of exactly none told as any other.
#[test]
fn what_was_filed_and_withdrawn_since_is_told_as_a_share() {
    let dir = karo_os::tempdir::TempDir::new("withdrawn");
    let root = dir.path();
    karo_gate_core::ci::fixtures::held(root, &["-b", "main"]);
    let task = |id: &str, more: &str| {
        format!("---\nid: {id}\ntitle: a slip\ntype: Lane\n{more}---\n\nWhy.\n")
    };
    let own = |state: &str, id: &str| format!("specs/{state}/standalone-tasks/{id}.md");
    let spec = |state: &str, name: &str| format!("specs/{state}/features/{name}/spec.md");
    let draft = "# t\n\n**Status**: Draft\n";
    commit(
        root,
        "2026-12-01T10:00:00Z",
        &[(&spec("open", "7-old"), draft)],
    );
    let ids = ["S1", "S2", "S3", "S4"];
    let files = ids.map(|id| (own("open", id), task(id, "")));
    let mut files: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let new = ["8-a", "9-b", "10-c", "11-d", "12-e"].map(|n| spec("open", n));
    files.extend(new.iter().map(|p| (p.as_str(), draft)));
    let listed = ["T1", "T2", "T3", "T4"].map(|t| {
        let id = format!("F8.{t}");
        (
            format!("specs/open/features/8-a/tasks/{id}.md"),
            task(&id, ""),
        )
    });
    files.extend(listed.iter().map(|(p, t)| (p.as_str(), t.as_str())));
    commit(root, "2026-12-01T20:00:00Z", &files);
    // nothing withdrawn yet, and no promise ruled
    let text = told(root, "2026-12-01T19:00:00Z", "");
    for want in [
        "- tasks: 0 of 8 (0.0%); still open 8, finished 0 - exactly none, which is a sign to look into\n",
        "- features: 0 of 5 (0.0%); still open 5, finished 0 - exactly none",
    ] {
        assert!(text.contains(want), "{want} in {text}");
    }
    assert!(!text.contains("promise"), "{text}");

    for id in ["S1", "S2", "S3"] {
        std::fs::remove_file(root.join(own("open", id))).unwrap();
    }
    for name in ["7-old", "9-b", "11-d", "12-e"] {
        std::fs::remove_dir_all(root.join(format!("specs/open/features/{name}"))).unwrap();
    }
    for (path, _) in &listed[..3] {
        std::fs::remove_file(root.join(path)).unwrap();
    }
    commit(
        root,
        "2026-12-01T21:00:00Z",
        &[
            (&own("closed", "S1"), &task("S1", "withdrawn: 2026-12-01: a copy\n")),
            (&own("closed", "S2"), &task("S2", "verify: withdrawn is only said here\n")),
            (&spec("closed", "7-old"), "**Status**: Withdrawn (the GM)\n"),
            (&spec("closed", "9-b"), "**Status**: Rejected 2026-12-01\n"),
            (&spec("closed", "12-e"), "**Status**: Superseded by 8\n"),
            (&spec("open", "10-c"), "**Status**: Draft, not withdrawn\n"),
            (&spec("closed", "11-d"), "**Status**: Done\n"),
            ("specs/open/features/8-a/tasks-done.md", "- [x] T1 one Withdrawn 2026-12-01: moot\n- [x] T2 two, Withdrawn where T1 is enough\n      verify: DONE. landed\n- [x] T3 three\n      verify: DONE. withdrawn: a copy\n"),
        ],
    );
    let rulings = [
        ("FILE", "8 T1", "2026-11-29"),
        ("FILE", "8 T2", "2026-12-17"),
        ("FILE", "6 T1", "2026-12-17"),
        ("FILE", "none", "2026-12-18"),
        ("EXTEND", "8 T3", "2026-12-19"),
    ];
    let rulings = rulings.map(|(r, named, day)| {
        format!("{{\"utc\":\"{day}T01:00:00Z\",\"ruling\":\"{r}\",\"named\":\"{named}\"}}\n")
    });
    std::fs::write(root.join(".git/karo-promises.jsonl"), rulings.concat()).unwrap();
    let text = told(root, "2026-12-01T19:00:00Z", "");
    for want in [
        "- tasks: 3 of 8 (37.5%); still open 2, finished 2, not found under the id it was filed with 1\n",
        "- features: 2 of 5 (40.0%); still open 2, finished 1\n",
        "in any window (the last ruled 2026-12-17; S2924 ended such rulings): 1 of 3 (33.3%); still open 0, finished 1, not found under the id it was filed with 1\n",
    ] {
        assert!(text.contains(want), "{want} in {text}");
    }
    // one feature's report tells its tasks alone
    let text = told(root, "2026-12-01T19:00:00Z", "8");
    let held_2 = text.ends_with("- tasks: 2 of 4 (50.0%); still open 1, finished 1\n");
    assert!(held_2, "{text}");
    // and a feature that was only closed in a window was not filed in it, nor was one filed whose directory is gone again found
    std::fs::remove_dir_all(root.join("specs/open/features/10-c")).unwrap();
    assert!(told(root, "2026-12-01T20:30:00Z", "")
        .contains("- tasks: none filed\n- features: none filed\n"));
    let text = told(root, "2026-11-30T00:00:00Z", "");
    let held_3 = text.contains("- features: 3 of 6 (50.0%); still open 1, finished 1, not found");
    assert!(held_3, "{text}");
}

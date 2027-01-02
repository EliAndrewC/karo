// A late note in the ticked task's file is taken out of it and kept open as a task of its own, a letter of the task's number that no text
// of the feature names; a plain note stays; a note no letter is left for stays, and that is said.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;
use karo_gate_plan::plan::folded::{FOLDED, LATE};

use std::path::Path;

// [`super::split`] of the open `task` of the feature at `d`, its tasks written as `list` gives them.
fn split(root: &Path, d: &Path, list: &str, task: &str) -> super::Split {
    task_files(d, list);
    let text = crate::open_tasks::whole(d).unwrap();
    super::split(root, d, &text, task).unwrap()
}

// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_is_kept_open_as_a_lettered_box_and_a_plain_one_rides() {
    let dir = karo_os::tempdir::TempDir::new("task-late-split");
    let d = dir.join("specs/open/features/9001-x");
    put(&d, "plan-done.md", "## T02a an old task\n");
    let text = format!("- [ ] T02 two\n      research: rendering\n{FOLDED}a lint\n{FOLDED}a quote{LATE}b4 held T02]\n{FOLDED}a slip{LATE}T02's hand-in waited]\n- [ ] GM review (make gm-reviewed F=9001)\n");
    let done = split(&dir, &d, &text, "T02");
    let want = format!(
        "- [ ] T02 [touches: none] two\n      research: rendering\n{FOLDED}a lint\n\
        - [ ] T02b a quote [description] a quote (folded into T02 late, b4 held T02: kept open at its tick, 477 T37)\n\
        - [ ] T02c a slip [description] a slip (folded into T02 late, T02's hand-in waited: kept open at its tick, 477 T37)\n"
    );
    assert!(done.text.ends_with(&want), "{}", done.text);
    let names: Vec<_> = done.files.iter().map(|(p, _)| p.clone()).collect();
    let own = ["T02", "T02b", "T02c"].map(|id| d.join(format!("tasks/F9001.{id}.md")));
    assert_eq!(names, own);
    assert_eq!(done.said.len(), 2);
    let first = &done.said[0];
    let kept = first.starts_with("tick: kept open T02b - a note folded into T02");
    assert!(kept, "{first}");
    // nothing late: the text as it was, and no file to write
    let none = split(&dir, &d, "- [ ] T02 two\n", "T02");
    assert!(none.text.ends_with("- [ ] T02 [touches: none] two\n"));
    assert!(none.said.is_empty() && none.files.is_empty());
    // a lettered task's split takes its number's next letter
    let list = format!("- [ ] T02a two\n{FOLDED}x{LATE}y]\n");
    let next = split(&dir, &d, &list, "T02a").text;
    assert!(next.contains("- [ ] T02b x"), "{next}");
}

// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_no_letter_is_left_for_stays_under_its_task_and_is_said() {
    let dir = karo_os::tempdir::TempDir::new("task-late-full");
    let d = dir.join("specs/open/features/9001-x");
    let every: String = ('a'..='z').flat_map(|l| ['T', '0', '5', l, ' ']).collect();
    put(&d, "plan.md", &every);
    let text = format!("- [ ] T05 five\n{FOLDED}x{LATE}b2 held T05]\n");
    let done = split(&dir, &d, &text, "T05");
    let stays = format!("{FOLDED}x{LATE}b2 held T05]\n");
    assert!(done.text.ends_with(&stays), "{}", done.text);
    let said = &done.said[0];
    assert!(said.contains("no letter of T05 is free"), "{said}");
}

// The task's last hand-in is read from the pool's log, another feature's or task's line passed over. A commit git cannot show, or one
// holding no open box of the task, leaves the text as it is; one holding the box marks the note it lacks late.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_note_is_marked_late_only_against_a_hand_in_s_commit_that_holds_the_box() {
    use karo_gate_core::ci::fixtures::git;
    let dir = karo_os::tempdir::TempDir::new("task-late-handed");
    let root = dir.join("repo");
    let d = root.join("specs/open/features/9001-x");
    std::fs::create_dir_all(&root).unwrap();
    crate::tests::held_at(&root);
    let commit = |tasks: &str| {
        task_files(&d, tasks);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "x"]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let line = |detail: &str, sha: &str| {
        format!("{{\"event\": \"done\", \"detail\": \"{detail}\", \"commit\": \"{sha}\"}}\n")
    };
    let pool = root.join(".git").join(karo_text::names::POOL_LOG);
    let text = format!("- [ ] T02 two\n{FOLDED}new\n");
    let ticked = commit("- [x] T02 two\n");
    let open = commit("- [ ] T02 two\n");
    for last in [line("9001 T02", &ticked), line("9001 T02", "0bad")] {
        std::fs::write(&pool, line("9001 T02", &open) + &last).unwrap();
        let done = split(&root, &d, &text, "T02");
        assert!(done.said.is_empty() && done.files.is_empty());
        assert!(done.text.ends_with(&format!("{FOLDED}new\n")));
    }
    let others =
        line("9001 T02", &open) + &line("9002 T02", "0bad") + &line("9001 T01,T03", "0bad");
    std::fs::write(&pool, others).unwrap();
    let done = split(&root, &d, &text, "T02");
    let short: String = open.chars().take(10).collect();
    let kept = format!("- [ ] T02a new [description] new (folded into T02 late, filed after T02's hand-in {short}:");
    assert!(done.text.contains(&kept), "{}", done.text);
    assert_eq!(done.said.len(), 1);
}

// A task's late notes become files beside it, its plain note stays in it, and each new task's line is in the
// text, so that the tick counts it open. Nothing is on the disk before `write`, since the tick may still be refused.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_becomes_a_file_beside_its_task_s() {
    let dir = karo_os::tempdir::TempDir::new("task-late-file");
    crate::tests::held_at(&dir);
    let d = dir.join("specs/open/features/9001-x");
    let host = |notes: &str| {
        format!(
            "---\nid: F9001.T02\ntitle: two\ntype: Lane\n---\n\n{FOLDED}a lint\n{notes}\nWhy.\n"
        )
    };
    task_files(&d, "- [ ] T01 one\n");
    put(
        &d,
        "tasks/F9001.T02.md",
        &host(&format!("{FOLDED}a slip{LATE}b4 held T02]\n")),
    );
    let text = crate::open_tasks::whole(&d).unwrap();
    let done = super::split(&dir, &d, &text, "T02").unwrap();
    let title = "a slip (folded into T02 late, b4 held T02: kept open at its tick, 477 T37)";
    let end = format!(
        "- [ ] T02 [touches: none] two\n{FOLDED}a lint\n- [ ] T02a a slip [description] {title}\n"
    );
    assert!(done.text.ends_with(&end), "{}", done.text);
    assert!(done.said[0].starts_with("tick: kept open T02a"));
    let new = d.join("tasks/F9001.T02a.md");
    assert!(!new.exists());
    done.write(&d).unwrap();
    let read = |p: &Path| std::fs::read_to_string(p).unwrap();
    assert_eq!(read(&d.join("tasks/F9001.T02.md")), host(""));
    let own =
        format!("---\nid: F9001.T02a\ntitle: a slip\ndescription: '{title}'\ntype: Lane\nresearch: rendering\n---\n\n");
    assert_eq!(read(&new), own);
    let staged = karo_gate_core::ci::fixtures::git(&dir, &["ls-files"]);
    assert!(staged.contains("tasks/F9001.T02a.md"), "{staged}");

    // a standalone task's is named by its id alone, and a host whose header cannot be read stops the tick
    let home = dir.join("specs/open/standalone-tasks");
    put(
        &home,
        "S2.md",
        &format!(
            "---\nid: S2\ntitle: two\ntype: Hook\nkind: local/tooling\n---\n\n{FOLDED}x{LATE}y]\n"
        ),
    );
    let text = crate::open_tasks::whole(&home).unwrap();
    let done = super::split(&dir, &home, &text, "S2").unwrap();
    assert_eq!(done.files[1].0, home.join("S2a.md"));
    assert!(done.files[1].1.starts_with("---\nid: S2a\n"));
    // its host's type and kind are its own: a lettered task with no kind names no domain, and its tick is refused
    assert!(done.files[1]
        .1
        .contains("\ntype: Hook\nkind: local/tooling\n"));
    // a moved host's kind stands in its title's tag
    let moved = "---\nid: S2\ntitle: (moved) [kind: speed/map] two\ntype: Hook\n---\n\n";
    put(&home, "S2.md", &format!("{moved}{FOLDED}x{LATE}y]\n"));
    let text = crate::open_tasks::whole(&home).unwrap();
    let done = super::split(&dir, &home, &text, "S2").unwrap();
    let held_2 = done.files[1].1.contains("\nkind: speed/map\n");
    assert!(held_2, "{}", done.files[1].1);
    put(&home, "S2.md", "no header\n");
    assert!(super::split(&dir, &home, &text, "S2").is_err());
}

// Would catch a long note's words lost where its task's title and description are cut.
// Asserts TASK_IS_ITS_OWN_FILE.form_refused.
#[test]
fn a_long_late_note_stands_whole_in_the_text_of_its_task() {
    let dir = karo_os::tempdir::TempDir::new("task-late-long");
    let d = dir.join("specs/open/features/9001-x");
    let note = format!("a slip: {}end", "word ".repeat(200));
    let text = format!("- [ ] T02 two\n{FOLDED}{note}{LATE}b4 held T02]\n");
    let done = split(&dir, &d, &text, "T02");
    let (_, own) = &done.files[1];
    let (fields, rest) = karo_records::features::task_file::split(own).unwrap();
    let of = |key: &str| fields.iter().find(|(k, _)| *k == key).unwrap().1;
    let faults = karo_text::task_parts::faults(of("title"), of("description"));
    assert_eq!(faults, [""; 0]);
    assert!(rest.contains(&note), "{own}");
}

// Catches a hand-in's tasks.md read as absent where its commit holds one, and the reasons of a file run together.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
// SLOW: it commits a feature
#[test]
fn a_hand_in_s_own_list_is_read_from_its_commit() {
    use karo_gate_core::ci::fixtures::git;
    let dir = karo_os::tempdir::TempDir::new("task-late-list");
    let root = dir.join("repo");
    let d = root.join("specs/open/features/9001-x");
    std::fs::create_dir_all(&root).unwrap();
    crate::tests::held_at(&root);
    put(&d, "tasks.md", "# Tasks\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "x"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let line =
        format!("{{\"event\": \"done\", \"detail\": \"9001 T02\", \"commit\": \"{sha}\"}}\n");
    std::fs::write(root.join(".git").join(karo_text::names::POOL_LOG), line).unwrap();
    let (at, text) = super::handed(&root, &d, "T02").unwrap();
    assert!(at == sha && text.contains("# Tasks"), "{text}");
    let why = ["a".to_owned(), "b".to_owned()];
    assert_eq!(super::joined(why.into()), "a; b");
}

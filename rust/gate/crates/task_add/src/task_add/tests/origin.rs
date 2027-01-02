// Where a task comes from: worked out from what the filing gives, asked in one word where that does not tell, and written in its file.

use karo_text::builder_pool;

use super::asks::{by_hand, laid, last, ANSWERS};

const FILE: [&str; 2] = ["--form", "file"];
const BUG: [&str; 3] = ["--form", "file", "--bugfix"];

// The answers of a whole filing with `more`, and no origin but the one it gives.
fn with<'a>(more: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let given = |k: &str| k == "TASK_ORIGIN" || more.iter().any(|(own, _)| *own == k);
    let rest = ANSWERS.into_iter().filter(|(k, _)| !given(k));
    more.iter().copied().chain(rest).collect()
}

// The text of the task filed from `root`, which is not refused.
fn filed(root: &std::path::Path, args: &[&str], title: &str, more: &[(&str, &str)]) -> String {
    let said = by_hand(root, args, title, &with(more));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let rel = said.stdout.split(" filed in ").nth(1).unwrap();
    std::fs::read_to_string(root.join(rel.lines().next().unwrap())).unwrap()
}

// How many filings of `title` the crate's scratch guard log holds as refused for their origin alone.
fn logged(title: &str) -> usize {
    let rows = std::fs::read_dir(karo_os::log::dir())
        .into_iter()
        .flatten()
        .flatten();
    let rows = rows.map(|e| std::fs::read_to_string(e.path()).unwrap_or_default());
    rows.filter(|row| row.contains(&format!("\"{title}\"")) && row.contains("\"origin:alone\""))
        .count()
}

// Would catch: a bug filed with nothing said of where it comes from, a filer asked what the filing already tells, the refusals for this
// word alone not in the log, a recent fault not counted as a regression, and a word that says another thing than the cause beside it.
// Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
#[test]
fn the_origin_is_worked_out_or_asked_in_one_word() {
    let (_dir, root) = laid("origin-filed");
    let bug = ("TASK_BUGFIX", "major 2026-12-28");
    let caused = ("TASK_BUGFIX", "major 2026-12-28 by 468 T63");
    let new = ("TASK_ORIGIN", "new");
    let new = filed(&root, &FILE, "a page for the cooks", &[new]);
    assert!(new.contains("\norigin: new\n"), "{new}");
    // a bug, and the rest of another task's work filed by the session as no bug
    for (args, more) in [(&BUG[..], &[bug][..]), (&FILE, &[])] {
        let (alone, bare) = (
            format!("what S9 left, {}", args.len()),
            format!("S9 and more, {}", args.len()),
        );
        let said = by_hand(&root, args, &alone, &with(more));
        assert_eq!(said.code, 2, "{}", said.stdout);
        assert!(last(&said).contains("ORIGIN='<new, old, recent <task>"));
        // the log counts what the question costs by itself, and no filing refused for more
        assert_eq!(by_hand(&root, args, &bare, more).code, 2);
        assert_eq!((logged(&alone), logged(&bare)), (1, 0));
    }
    for (title, more, field) in [
        ("a line refused", &[caused][..], "recent 468 T63"),
        (
            "a line refused twice",
            &[caused, ("TASK_ORIGIN", "recent")],
            "recent 468 T63",
        ),
        ("a lamp is out", &[bug, ("TASK_ORIGIN", "old")], "old"),
        (
            "a gate is stuck",
            &[bug, ("TASK_ORIGIN", "recent S9")],
            "recent S9",
        ),
        (
            "a well is dry",
            &[bug, ("TASK_ORIGIN", "unfinished S9")],
            "unfinished S9",
        ),
    ] {
        let text = filed(&root, &BUG, title, more);
        assert!(text.contains(&format!("\norigin: {field}\n")), "{text}");
        let counted = field.strip_prefix("recent ");
        let tag = counted.map(|c| format!("\nregresses: {c}\n"));
        assert_eq!(text.contains("\nregresses: "), tag.is_some(), "{text}");
        assert!(tag.is_none_or(|t| text.contains(&t)), "{text}");
    }
    for (more, why) in [
        (
            &[caused, ("TASK_ORIGIN", "old")][..],
            "says another thing than the cause",
        ),
        (
            &[caused, ("TASK_ORIGIN", "recent S9")],
            "says another thing than the cause",
        ),
        (&[bug, ("TASK_ORIGIN", "planned")], "`planned` is no origin"),
        (&[bug, ("TASK_ORIGIN", "recent")], "names no task or commit"),
        (
            &[bug, ("TASK_ORIGIN", "unfinished")],
            "ORIGIN=unfinished names no task",
        ),
    ] {
        let said = by_hand(&root, &BUG, "a hinge squeaks", &with(more));
        assert_eq!(said.code, 2, "{why}");
        assert!(said.stderr.contains(why), "{}", said.stderr);
    }
    // a program has nobody to ask
    let own = ("TASK_SPEEDUP", "no: the watchdog's own filing");
    let text = filed(&root, &BUG, "a build went past", &[bug, own]);
    assert!(text.contains("\norigin: unknown\n"), "{text}");
}

// Would catch: a half left by a task filed as new work from its own tree, and the builder made to type its own task's id.
// Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
#[test]
fn a_builder_is_asked_and_its_own_task_is_what_it_left_unfinished() {
    let (_dir, main) = laid("origin-builder");
    // the tree of the repository there is the coordinator's, which is held for no task
    let root = main.with_file_name("b7");
    karo_gate_core::ci::fixtures::git(
        &main,
        &["worktree", "add", "-q", "--detach", root.to_str().unwrap()],
    );
    let common = karo_text::layout::common_dir(&root).unwrap();
    let hold = |tasks: &[&str]| {
        let tree = builder_pool::Tree {
            tree: root.clone(),
            feature: "standalone-tasks".to_owned(),
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            since: String::new(),
        };
        builder_pool::write(&common, &[tree]).unwrap();
    };
    let half = ("TASK_ORIGIN", "unfinished");
    hold(&["S9"]);
    let said = by_hand(&root, &FILE, "the rest of the pages", &with(&[]));
    assert!(last(&said).contains("ORIGIN='"), "{}", said.stderr);
    let text = filed(&root, &FILE, "the rest of the pages", &[half]);
    assert!(text.contains("\norigin: unfinished S9\n"), "{text}");
    hold(&["S9", "S10"]);
    let said = by_hand(&root, &FILE, "the last of the pages", &with(&[half]));
    assert!(said.stderr.contains("names no task"), "{}", said.stderr);
}

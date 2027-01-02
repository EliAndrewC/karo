// `make labels`: what a weight would move, a weight set, a label added, and the tasks' fields written.

use karo_gate_core::ci::fixtures::{put, task_files};

use super::cli_with;
use crate::held::{labels_put, layout_world, published};
use crate::Reply;

fn ask(root: &std::path::Path, pairs: &[(&str, &str)]) -> Reply {
    cli_with(root, &|k| {
        let own = k.strip_prefix("LABELS_")?;
        let found = pairs.iter().find(|(name, _)| *name == own);
        found.map(|(_, v)| (*v).to_owned())
    })
}

// A world with the labels and three open tasks: one of the page, one of neither, one that names the status line in passing.
fn world(tag: &str) -> (karo_gate_task_tree::told::Told, std::path::PathBuf) {
    let (dir, root) = layout_world(tag);
    labels_put(&root);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 a plain thing\n- [ ] T02 the ttt page is slow\n- [ ] T03 a hook is wrong: seen on the status line\n",
    );
    crate::world::filed_on_develop(&root);
    published(&root);
    (dir, root)
}

// Would catch: a weight set with no words of the GM, or without what it moves being shown; one that does not hold at the next reading; and one
// that puts a file in git's way.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn a_weight_is_shown_first_and_set_on_the_gms_words() {
    let (_dir, root) = world("labels-weight");
    put(
        &crate::world::common_of(&root),
        "pool-features.txt",
        "9001 all note=the GM\n",
    );
    let bare = ask(&root, &[]).stdout;
    let held = bare.contains("labels: status-line: weight 1, its bugs next\n");
    assert!(held, "{bare}");
    assert!(bare.contains("bugs next: the GM (as it starts)"), "{bare}");
    let two = [("LABEL", "ttt"), ("WEIGHT", "2")];
    let shown = ask(&root, &two);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(
        shown.stdout.contains("9001 T02: place 2 -> 1"),
        "{}",
        shown.stdout
    );
    assert!(
        shown.stdout.contains("nothing set: WORDS="),
        "{}",
        shown.stdout
    );
    assert!(ask(&root, &[]).stdout.contains("labels: ttt: weight 1, "));
    let words = ("WORDS", "the GM, 2026-12-30: sooner");
    let set = ask(&root, &[two[0], two[1], words]).stdout;
    let held_2 = set.contains("place 2 -> 1") && set.contains("ttt set: weight 2, its bugs 2");
    assert!(held_2, "{set}");
    let bare = ask(&root, &[]).stdout;
    let held_3 = bare.contains("weight 2: the GM, 2026-12-30: sooner (set 2");
    assert!(held_3, "{bare}");
    let next = karo_queue::builder_queue::policy::ranked(&root, "");
    assert_eq!(next.work[0].work.name(), "9001 T02");
    let held_4 = next.work[0].why.contains("x2 by label ttt");
    assert!(held_4, "{}", next.work[0].why);
    let new = [("LABEL", "plain"), ("NAMES", "a plain"), ("WEIGHT", "9")];
    let new = ask(&root, &new).stdout;
    let held_5 = new.contains("9001 T01: place 2 -> 1") && new.contains("nothing set");
    assert!(held_5, "{new}");
    let none = ask(&root, &[("LABEL", "status-line"), ("BUGS", "3")]).stdout;
    let held_6 = none.contains("no task that could start now carries status-line");
    assert!(held_6, "{none}");
    let status = karo_gate_core::ci::fixtures::git(&root, &["status", "--porcelain"]);
    assert_eq!(status, "");
}

// Would catch: a label that a command cannot add, or that no task already filed comes under, and a malformed ask answered as if it held.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn a_label_is_added_by_command_and_a_malformed_ask_refused() {
    let (_dir, root) = world("labels-added");
    let added = ask(&root, &[("LABEL", "hooks"), ("NAMES", "a hook, a guard")]);
    assert!(
        added.stdout.contains("hooks set: weight 1"),
        "{}",
        added.stderr
    );
    let all = ask(&root, &[("SWEEP", "1")]).stdout;
    assert!(all.contains("  F9001.T03: hooks\n"), "{all}");
    for (pairs, why) in [
        (&[("LABEL", "ttt")][..], "nothing to set"),
        (
            &[("LABEL", "gone"), ("WEIGHT", "2")],
            "there is no label `gone`",
        ),
        (
            &[("LABEL", "ttt"), ("WEIGHT", "much")],
            "`much` is no weight",
        ),
        (&[("T", "F9001.T01")], "CARRY= is not"),
        (
            &[("T", "F9001.T01"), ("CARRY", "gone")],
            "there is no label `gone`",
        ),
        (&[("T", "S77"), ("CARRY", "ttt")], "S77 is no open task"),
    ] {
        let no = ask(&root, pairs);
        assert_eq!(no.code, 2, "{}", no.stdout);
        assert!(no.stderr.contains(why), "{why}: {}", no.stderr);
    }
    // an entry of the record that does not read is said under those that do
    let record = crate::world::common_of(&root).join(super::labels::FILE);
    let mut rows = std::fs::read_to_string(&record).unwrap();
    rows.push_str("no row\n");
    std::fs::write(&record, rows).unwrap();
    let all = ask(&root, &[]).stdout;
    let left = all.contains("labels: hooks: ") && all.ends_with(", left out)\n");
    assert!(left, "{all}");
    let out = karo_gate_core::ci::fixtures::no_repo("labels-out");
    assert_eq!(super::cli(&out).code, 2);
    std::fs::remove_file(root.join(karo_text::settings_file::LABELS)).unwrap();
    std::fs::remove_file(crate::world::common_of(&root).join(super::labels::FILE)).unwrap();
    assert_eq!(ask(&root, &[]).stdout, "labels: there are none\n");
}

// Would catch: a sweep that writes where it only lists, one that guesses at a task no program can settle, one that writes over a field a
// person gave, and a file it changes elsewhere.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn a_sweep_writes_what_is_settled_and_names_the_rest() {
    let (dir, root) = world("labels-sweep");
    let file = |id: &str| {
        let path = root.join(format!("specs/open/features/9001-x/tasks/F9001.{id}.md"));
        std::fs::read_to_string(path).unwrap()
    };
    let was = [file("T01"), file("T02"), file("T03")];
    let listed = ask(&root, &[("SWEEP", "1")]).stdout;
    let held = listed.contains("3 open tasks read; the labels of 1 worked out (to write");
    assert!(held, "{listed}");
    assert!(listed.contains("  F9001.T02: ttt\n"), "{listed}");
    assert!(listed.contains("  F9001.T03: status-line?\n"), "{listed}");
    assert_eq!(was, [file("T01"), file("T02"), file("T03")]);
    ask(&root, &[("SWEEP", "write")]);
    assert_eq!(was[0], file("T01"));
    assert_eq!(was[2], file("T03"));
    assert!(file("T02").contains("\nlabels: ttt\n"), "{}", file("T02"));
    let said = ask(&root, &[("T", "F9001.T02 F9001.T03"), ("CARRY", "none")]);
    assert!(
        said.stdout.contains("2 of F9001.T02 F9001.T03 carry none"),
        "{}",
        said.stderr
    );
    assert!(file("T02").contains("\nlabels: none\n"));
    let after = ask(&root, &[("SWEEP", "write")]).stdout;
    let held_2 = after.contains("the labels of 0 worked out") && after.contains(" 0 name");
    assert!(held_2, "{after}");
    // a filing of the feature under way holds its lock, and no file of it is written
    let d = root.join("specs/open/features/9001-x");
    dir.held_lock(0, usize::MAX, std::thread::yield_now);
    let no = super::write(
        &root,
        &[(&d, &super::open(&root).unwrap()[1].1, "ttt".to_owned())],
        &crate::tests::env_of(&[("KARO_TASK_ADD_LOCK_WAIT", "0")]),
    );
    assert!(no.unwrap_err().contains("still holds"));
}

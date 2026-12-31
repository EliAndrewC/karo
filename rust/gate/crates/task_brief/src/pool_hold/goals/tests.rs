// `make goals`: a goal kept, listed with what keeps its tasks, checked and taken off.

use karo_gate_core::ci::fixtures::{put, task_files};
use karo_gate_core::Reply;
use karo_lane::pool_hold;

use super::{read, run, FILE};
use crate::told::{layout_world, Told};
use crate::world::common_of;

const UTC: &str = "2026-12-31T16:00:00Z";

// A checkout whose feature 9001 has an open task that can start, one that waits on it, one on a standalone task and one done; and a task that waits on one that is nowhere.
fn world(tag: &str) -> (Told, std::path::PathBuf) {
    let (dir, root) = layout_world(tag);
    let home = root.join("specs/open/features/9001-x");
    task_files(
        &home,
        "- [ ] T01 one\n- [ ] T02 after T01\n- [ ] T03 [waits-on: S1] three\n- [x] T09 done\n",
    );
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n",
    );
    for (id, on) in [("S1", "F9001.T01"), ("S2", "S2909")] {
        put(
            &root,
            &format!("specs/open/standalone-tasks/{id}.md"),
            &format!("---\nid: {id}\ntitle: t\nwaits-on: {on}\n---\n"),
        );
    }
    (dir, root)
}

fn ask(root: &std::path::Path, words: &[(&str, &str)]) -> Reply {
    let var = |k: &str| {
        let of = words.iter().find(|(w, _)| *w == k);
        of.map_or_else(String::new, |(_, v)| (*v).to_owned())
    };
    run(root, &var, UTC)
}

fn keep(root: &std::path::Path, words: &str, by: &str) {
    let r = ask(root, &[("GOAL", words), ("BY", by), ("SEEN", "it runs")]);
    assert_eq!(r.code, 0, "{}", r.stderr);
}

// Would catch a goal whose task waits for ever listed as any other wait, as F532.T36's was, and a wait's own state left out.
// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn a_goal_is_listed_with_what_keeps_each_of_its_tasks() {
    let (_dir, root) = world("goals-listed");
    assert!(ask(&root, &[]).stdout.contains("goals: none kept"));
    keep(&root, "do Python work", "S2 F9001.T02 F9001.T03 F9001.T09");
    keep(&root, "finish the split", "9001");
    keep(&root, "a thing nobody filed", "");
    let said = ask(&root, &[]).stdout;
    for want in [
        "goals: 1. \"do Python work\" - reached when: it runs",
        "3 open, 1 of the tasks named done",
        "standalone S2 - can never start: its waits-on names S2909, which is nowhere here",
        "waited on: standalone S1 - ",
        "waited on: 9001 T01 - can start",
        "goals:   9001 T01 - can start",
        "no task or feature is named for it",
        super::PAGE,
    ] {
        assert!(said.contains(want), "{want}\n{said}");
    }
    // a hold is said with its reason
    let held = ["9001 T01".to_owned()];
    pool_hold::set(&common_of(&root), &held, "the GM's talk", UTC).unwrap();
    assert!(ask(&root, &[]).stdout.contains("the GM's talk"));
}

// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn a_check_answers_every_goal_and_gives_what_the_gm_is_told() {
    let (_dir, root) = world("goals-answered");
    let common = common_of(&root);
    let none = ask(&root, &[("ANSWER", "nothing was asked for")]).stdout;
    assert!(none.contains("no goal is kept") && none.contains("nothing was asked for"));
    keep(&root, "a", "S1");
    keep(&root, "b", "S2");
    for (answer, why) in [
        ("1: reached, it ran", "2 not answered"),
        ("1: maybe, it ran; 2: open, x", "is not"),
        ("1: reached, ; 2: open, x", "is not"),
        ("1 reached", "is not"),
        ("1: reached", "is not"),
        ("3: open, x", "no goal's number"),
    ] {
        let r = ask(&root, &[("ANSWER", answer)]);
        let held = r.code == 2 && r.stderr.contains(why);
        assert!(held, "{answer}: {}", r.stderr);
    }
    let r = ask(
        &root,
        &[("ANSWER", "1: reached, it ran; 2: open, S2 is freed")],
    );
    assert!(
        r.stdout.contains("tell the GM: the goals, checked"),
        "{}",
        r.stdout
    );
    assert!(r
        .stdout
        .contains("\"a\" reached, it ran; \"b\" open, S2 is freed"));
    assert_eq!(read(&common).checked, UTC);
    // one reached is asked no more
    let r = ask(&root, &[("ANSWER", "2: reached, it ran too")]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let said = ask(&root, &[]).stdout;
    assert!(said.contains("reached: it ran too") && said.contains("last checked"));
    // set again in the same words, it is open again
    keep(&root, "a", "S1");
    assert!(!read(&common).goals[0].reached);
    assert!(ask(&root, &[])
        .stdout
        .contains("goals: 2. \"b\" - reached: it ran too"));
    assert!(ask(&root, &[("DROP", "1")])
        .stdout
        .contains("\"a\" taken off"));
    assert_eq!(read(&common).goals.len(), 1);
}

// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn what_cannot_be_kept_is_refused() {
    let (_dir, root) = world("goals-refused");
    for (words, why) in [
        (vec![("GOAL", "a")], "SEEN="),
        (vec![("GOAL", "a"), ("SEEN", "s"), ("BY", "S77")], "S77"),
        (vec![("GOAL", "a"), ("SEEN", "s"), ("BY", "777")], "777"),
        (vec![("GOAL", "a"), ("SEEN", "s"), ("BY", "x")], "no task"),
        (vec![("GOAL", "a"), ("DROP", "1")], "go alone"),
        (vec![("DROP", "1")], "no goal's number"),
    ] {
        let r = ask(&root, &words);
        assert!(r.code == 2 && r.stderr.contains(why), "{why}: {}", r.stderr);
    }
    // no pool to keep them in, and a record that cannot be written
    assert_eq!(ask(std::path::Path::new("/"), &[]).code, 2);
    std::fs::create_dir_all(common_of(&root).join(FILE)).unwrap();
    let r = ask(&root, &[("GOAL", "a"), ("SEEN", "s")]);
    assert!(
        r.code == 1 && r.stderr.contains("not written"),
        "{}",
        r.stderr
    );
}

// Would catch a task held off until others land listed without them, or a word of a reason that is no task taken for one.
// Asserts POOL_TREES_KEPT_BUSY.out_of_work_checked.
#[test]
fn what_a_reason_waits_on_is_read_in_each_of_its_forms() {
    let of = |why: &str| super::waited("532 T30", why);
    assert_eq!(of("it waits on T12, S7"), ["532 T12", "standalone S7"]);
    assert_eq!(
        of("held off until standalone S1, F534.T02 land"),
        ["standalone S1", "534 T02"]
    );
    assert_eq!(of("it waits on F534"), ["534"]);
    assert!(of("it waits on the time its line gives").is_empty());
    assert!(of("held on session").is_empty());
}

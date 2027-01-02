// A task that comes much later than the rest of its feature, filed apart from it and moved out at its hold.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_tree::told::Told;
use karo_lane::pool_hold;

use super::super::tests::env_of;
use super::super::tests::own_file::{file, read, world, STANDALONE};
use crate::{reply, Reply};

const KIND: (&str, &str) = ("TASK_KIND", "mechanism/tooling");
const FAR: (&str, &str) = ("TASK_NOT_BEFORE", "2999-01-01T00:00Z");

fn soon() -> String {
    karo_os::iso::utc(super::super::super::now_secs() + 86_400)
}

fn own(root: &Path, id: &str, more: &str) {
    let text = format!("---\nid: F9001.{id}\ntitle: it is {id}\ntype: Lane\nkind: local/tooling\n{more}---\n\nIt.\n");
    put(
        root,
        &format!("specs/open/features/9001-x/tasks/F9001.{id}.md"),
        &text,
    );
}

// Catches a late task filed in its feature all the same, its feature not named, or a task that is due soon taken out of it.
// Asserts FEATURE_TASK_CAP.late_task_split_out.
#[test]
fn a_task_due_long_after_the_rest_is_filed_apart_and_names_its_feature() {
    let (_dir, root) = world("late-filed");
    own(&root, "T02", "");
    let (said, _) = file(&root, &["9001"], "the count after a month", &[KIND, FAR]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains(&format!("S1 filed in {STANDALONE}/S1.md")),
        "{}",
        said.stdout
    );
    for words in [
        "S1 is a standalone task and not one of F9001: it waits until 2999-01-01T00:00",
        "make task-move T=S1 TO=9001",
    ] {
        assert!(said.stdout.contains(words), "{}", said.stdout);
    }
    let text = read(&root, &format!("{STANDALONE}/S1.md")).text;
    let held =
        text.starts_with("Of feature F9001, and filed apart from it: it waits until 2999-01-01");
    assert!(held, "{text}");
}

// Catches a task that waits on a late one kept in the feature, one due soon taken out of it, and a feature not begun that loses the first task
// filed in it: with no other work, nothing says that it comes later than the rest.
// Asserts FEATURE_TASK_CAP.late_task_split_out.
#[test]
fn what_is_due_soon_and_what_stands_alone_in_its_feature_stay() {
    let root = karo_os::tempdir::TempDir::new("late-split");
    let d = root.join("specs/open/features/9001-x");
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open\n",
    );
    let late = "---\nid: S1\ntitle: it\ndescription: once. (waits: 2999-01-01T00:00Z)\ntype: Lane\nkind: local/tooling\n---\n\nIt.\n";
    put(&root, &format!("{STANDALONE}/S1.md"), late);
    let asked = |until: &str, waits: &str| {
        let words = ("the count", until);
        let filed = super::Filed {
            words,
            types: "Lane",
            waits,
            fields: &[],
            research: "rendering",
        };
        super::split(&root, Some(("9001", &d)), filed)
    };
    let far = "why (waits: 2999-01-01T00:00Z)";
    assert_eq!(asked(far, ""), None, "nothing else is in it");
    own(&root, "T02", "");
    assert!(asked(far, "").is_some());
    let (_, told) = asked("why", "S1").unwrap();
    let held = told.contains("not one of F9001: it waits on S1: it waits until 2999");
    assert!(held, "{told}");
    assert_eq!(asked(&format!("why (waits: {})", soon()), ""), None);
    assert_eq!(asked("why", "F9001.T02"), None);
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Done\n",
    );
    assert_eq!(asked(far, ""), None, "a closed feature refuses it itself");
}

// A pool of the coordinator's tree, feature 9001 with a task to work, T02, and another, T03.
fn pool(tag: &str) -> (Told, PathBuf, PathBuf) {
    let (told, root) = crate::held::layout_world(tag);
    std::fs::remove_dir_all(root.join("specs/open/features/9001-x")).ok();
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open\n",
    );
    own(&root, "T02", "");
    own(&root, "T03", "");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the feature"]);
    let common = karo_text::layout::common_dir(&root).unwrap();
    (told, root, common)
}

// `make pool-hold` of 9001's `task`, answered as held; `how` the `UNTIL=` or `ON=` it was given.
fn holding(root: &Path, common: &Path, task: &str, how: (&str, &str)) -> Reply {
    let name = format!("9001 {task}");
    let until = (how.0 == "POOL_HOLD_UNTIL").then(|| karo_records::features::waits::time(how.1));
    let on: Vec<String> = match until {
        Some(_) => Vec::new(),
        None => vec![how.1.to_owned()],
    };
    let by = ("the reason", "2026-12-31T00:00:00Z");
    pool_hold::set_as(
        common,
        std::slice::from_ref(&name),
        by,
        (until.flatten(), &on),
    )
    .unwrap();
    let env = [("POOL_HOLD_TASKS", name.as_str()), how];
    super::held(
        root,
        reply("held\n".to_owned(), String::new(), 0),
        &env_of(&env),
    )
}

const UNTIL: (&str, &str) = ("POOL_HOLD_UNTIL", "2999-01-01T00:00Z");

// Catches a task held for months left in its feature, or moved without its hold or without what waits on it.
// Asserts FEATURE_TASK_CAP.late_task_split_out.
#[test]
fn a_task_held_long_after_the_rest_is_moved_out_with_its_hold() {
    let (_told, root, common) = pool("late-held");
    own(&root, "T04", "waits-on: F9001.T03\n");
    let said = holding(&root, &common, "T03", UNTIL).stdout;
    let held_2 =
        said.starts_with("held\n") && said.contains("9001 T03 was moved out of its feature");
    assert!(held_2, "{said}");
    assert!(!root
        .join("specs/open/features/9001-x/tasks/F9001.T03.md")
        .exists());
    assert!(!root
        .join("specs/open/features/9001-x/tasks/F9001.T04.md")
        .exists());
    assert_eq!(read(&root, &format!("{STANDALONE}/S2.md")).waits_on, ["S1"]);
    let held = pool_hold::recorded(&common);
    assert!(held[0].name.starts_with("standalone S"), "{held:?}");
    // the last one that could be worked stays: its move would close the feature, which is for a reader to judge
    assert_eq!(holding(&root, &common, "T02", UNTIL).stdout, "held\n");
    assert!(root
        .join("specs/open/features/9001-x/tasks/F9001.T02.md")
        .is_file());
}

// Catches a move that takes away what the feature itself waits for, one made in a builder's tree, one of a task a builder has, and a hold of no known length acted on.
// Asserts FEATURE_TASK_CAP.late_task_split_out.
// SLOW: a whole move in a repository
#[test]
fn a_held_task_that_cannot_be_moved_stays_and_its_command_is_said() {
    let (_told, root, common) = pool("late-stays");
    let command = "make task-move T=T03 F=9001 TO=standalone";
    let stays = |said: &str, why: &str| {
        assert!(said.contains(why) && said.contains(command), "{said}");
        assert!(root
            .join("specs/open/features/9001-x/tasks/F9001.T03.md")
            .is_file());
    };
    let said = holding(&root, &common, "T03", ("POOL_HOLD_ON", "session")).stdout;
    stays(&said, "Where it is to wait well past the rest of it");
    // a builder's tree, or a task that a builder has
    let other = root.parent().unwrap().join("elsewhere");
    put(&other, "specs/open/features/9001-x/spec.md", "# X\n");
    for id in ["T02", "T03"] {
        own(&other, id, "");
    }
    std::os::unix::fs::symlink(&common, other.join(".git")).unwrap();
    stays(
        &holding(&other, &common, "T03", UNTIL).stdout,
        "this is not the coordinator's tree",
    );
    let registry = common.join(karo_text::builder_pool::FILE);
    let mut pool: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&registry).unwrap()).unwrap();
    pool["trees"].as_array_mut().unwrap().push(serde_json::json!(
        {"tree": "/nowhere/b1", "feature": "9001-x", "tasks": ["T03"], "since": "2026-12-31T00:00:00Z"}
    ));
    std::fs::write(&registry, pool.to_string()).unwrap();
    stays(
        &holding(&root, &common, "T03", UNTIL).stdout,
        "a builder's tree or a hand-in on the lane holds 9001 T03",
    );
    // a refused hold is answered as it was, and what stands nowhere is passed over
    let bad = super::held(
        &root,
        reply(String::new(), "no\n".to_owned(), 2),
        &env_of(&[UNTIL]),
    );
    assert_eq!((bad.code, bad.stdout.as_str()), (2, ""));
    // as is one asked where there is no repository
    let out = karo_gate_core::ci::fixtures::no_repo("late-no-repo");
    let held = reply("held\n".to_owned(), String::new(), 0);
    let env = env_of(&[("POOL_HOLD_TASKS", "9001 T03"), UNTIL]);
    assert_eq!(super::held(&out, held, &env).stdout, "held\n");
    let none = [("POOL_HOLD_TASKS", "9009 T01 9001 T77"), UNTIL];
    let said = super::held(
        &root,
        reply(String::new(), String::new(), 0),
        &env_of(&none),
    );
    assert_eq!(said.stdout, "");
    let soon = soon();
    let said = holding(&root, &common, "T03", ("POOL_HOLD_UNTIL", &soon)).stdout;
    assert_eq!(said, "held\n");
}

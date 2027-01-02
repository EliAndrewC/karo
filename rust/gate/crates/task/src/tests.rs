// The verbs, dispatched.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_base::testkit::{held_repo, root_of};
use karo_gate_task_tree::builder_tree::run;
use karo_gate_task_tree::world::{env, into_layout, pool_of};

#[test]
fn the_binary_s_three_verbs_are_dispatched() {
    let dir = held_repo("dispatch");
    // the pool's verb asks its coordinator's tree, so the scratch repository is put into the pool's layout
    let root = into_layout(&root_of(&dir));
    assert!(crate::cli("tick", &[], &root)
        .stderr
        .starts_with("usage: tick-task.py"));
    assert!(crate::cli("task-start", &[], &root)
        .stderr
        .starts_with("usage: task_start.py"));
    assert!(crate::cli("task-unstart", &[], &root)
        .stderr
        .starts_with("usage: make task-unstart"));
    assert!(crate::cli("task-withdraw", &[], &root)
        .stderr
        .starts_with("usage: make task-withdraw"));
    assert_eq!(crate::cli("pool-hold", &[], &root).code, 0);
    assert!(crate::cli("builder-done", &[], &root)
        .stderr
        .starts_with("usage: make builder-done"));
}

// Catches a verb of the project's own answered by nothing, its words or folder lost, or one it does not list taken as done.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_verb_of_the_project_s_own_is_its_listed_program_s() {
    let dir = held_repo("dispatch-listed");
    let root = root_of(&dir);
    let words = ["allow".to_owned(), "a.rs".to_owned()];
    let none = crate::cli("phase-read", &words, &root);
    assert_eq!(none.code, 2);
    assert!(none
        .stderr
        .contains("lists no such command in .settings/project/tasks.toml"));
    let list = format!("phase-read = \"sh {}/say.sh\"\n", root.display());
    karo_gate_core::ci::fixtures::put(&root, ".settings/project/tasks.toml", &list);
    karo_gate_core::ci::fixtures::put(&root, "say.sh", "echo \"$@\"; echo why >&2; exit 3\n");
    let said = crate::cli("phase-read", &words, &root);
    let got = (said.code, said.stdout.as_str(), said.stderr.as_str());
    assert_eq!(got, (3, "allow a.rs\n", "why\n"));
}

// Two made-up projects with one task id, one feature's name and the same branches, asked by the same words (F532's SC-010). Catches a
// command that looks a task, a branch or a held tree up by its name alone: it would answer for the other project, or move its tree.
#[test]
fn each_of_two_projects_with_the_same_names_answers_for_itself() {
    let world = |tag: &str, title: &str| {
        let dir = held_repo(tag);
        let checkout = root_of(&dir);
        let file = "specs/open/features/9001-x/tasks/F9001.T01.md";
        let text = std::fs::read_to_string(checkout.join(file)).unwrap();
        assert!(text.contains("the first"));
        put(&checkout, file, &text.replace("the first", title));
        git(&checkout, &["add", "-A"]);
        git(&checkout, &["commit", "-qm", title]);
        let root = into_layout(&checkout);
        let env = env(&dir);
        (dir, checkout, root, env)
    };
    let worlds = [world("bakery", "the bread"), world("smithy", "the nails")];
    let ask = |at: usize, words: &[&str]| {
        let (_, _, root, env) = &worlds[at];
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        let said = run(&words, root, env);
        assert_eq!(said.code, 0, "{}", said.stderr);
        said.stdout
    };
    let held = |at: usize| {
        let pool = pool_of(&worlds[at].2);
        let trees = pool.into_iter().filter(|t| t.tasks == ["T01"]);
        trees.map(|t| t.tree).collect::<Vec<_>>()
    };
    let branch = |at: usize| {
        let refs = ["for-each-ref", "--format=%(refname)", "refs/heads/task/"];
        git(&worlds[at].2, &refs)
    };
    let first = ask(0, &["take", "T01", "9001"]);
    assert_eq!((held(0).len(), held(1).len()), (1, 0));
    assert_eq!((branch(0).lines().count(), branch(1).as_str()), (1, ""));
    let second = ask(1, &["take", "T01", "9001"]);
    assert_eq!(branch(0), branch(1));
    for (at, (tree, title)) in [(first, "the bread"), (second, "the nails")]
        .into_iter()
        .enumerate()
    {
        let tree = Path::new(tree.trim());
        assert!(tree.starts_with(&worlds[at].1), "{}", tree.display());
        assert_eq!(held(at), [tree]);
        let task =
            std::fs::read_to_string(tree.join("specs/open/features/9001-x/tasks/F9001.T01.md"));
        assert!(task.unwrap().contains(title));
        let list = ask(at, &["list"]);
        assert!(list.contains(&*tree.to_string_lossy()), "{list}");
        let other = worlds[1 - at].1.to_string_lossy();
        assert!(!list.contains(&*other), "{list}");
    }
    ask(0, &["release", "T01", "9001"]);
    assert_eq!((held(0).len(), held(1).len()), (0, 1));
}

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;

use super::{of_factory, scheduled, set_for, Pair};
use crate::tiers::{BUILDER_ACCOUNT, RUN_DISPATCH};

fn put(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

// Two projects beside one that is not listed, the setting `other` naming `other`.
fn worked(dir: &TempDir, other: &str) -> [PathBuf; 3] {
    let trees = ["f", "o", "s"].map(|n| dir.path().join(n));
    for tree in &trees {
        std::fs::create_dir_all(tree.join(".git")).unwrap();
    }
    let row = |n: &str| {
        let at = dir.path().join(n);
        format!(
            "[projects.{n}]\npath = \"{}\"\nfolder = \"{n}\"\n",
            at.display()
        )
    };
    let list = format!(
        "shared = \"/host\"\nfactory = \"f\"\nother = \"{other}\"\n{}{}",
        row("f"),
        row("o")
    );
    put(&trees[0].join(".settings/project/projects.toml"), &list);
    trees.map(|t| t.join(".git"))
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a project that is not worked counted with the two, and the setting `other` changed with nothing following it.
#[test]
fn the_setting_names_the_other_project_of_the_pair() {
    let dir = TempDir::new("pair-of");
    let [f, o, s] = worked(&dir, "o");
    let serving = f.parent().unwrap();
    let pair = Pair {
        factory: f.clone(),
        other: o.clone(),
        name: "o".to_owned(),
    };
    for common in [&f, &o] {
        assert_eq!(of_factory(common, Some(serving)), Some(pair.clone()));
    }
    assert_eq!(
        (pair.beside(&f), pair.beside(&o)),
        (o.as_path(), f.as_path())
    );
    assert_eq!(of_factory(&s, Some(serving)), None);
    // a program of a tree of the factory's own names no checkout
    assert_eq!(of_factory(&f, None), Some(pair));
    assert_eq!(of_factory(&o, None), None);
    let _ = worked(&dir, "");
    assert_eq!(of_factory(&f, Some(serving)), None);
    assert_eq!(super::of(&s), None);
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches the other project's builders on an account of their own, or started by its runner beside the factory's.
#[test]
fn the_other_project_takes_the_factory_s_setting_where_its_record_names_none() {
    let dir = TempDir::new("pair-set");
    let [f, o, _] = worked(&dir, "o");
    let pair = of_factory(&f, None).unwrap();
    let place = |c: &Path| set_for(c, BUILDER_ACCOUNT, Some(&pair));
    for common in [&f, &o] {
        assert_eq!(place(common), dir.path().join("f"));
    }
    assert_eq!(set_for(&o, BUILDER_ACCOUNT, None), dir.path().join("o"));
    let switches = |n: &str| dir.path().join(n).join(".settings/switches.toml");
    put(&switches("o"), "[builder-account]\nstate = \"eli\"\n");
    assert_eq!(place(&o), dir.path().join("o"));
    // its own runner starts its builders while the factory's starts none
    assert!(!scheduled(&o, &pair));
    let runner = format!("[{RUN_DISPATCH}]\nstate = \"runner\"\n");
    put(&switches("f"), &runner);
    assert!(scheduled(&o, &pair) && !scheduled(&f, &pair));
    assert!(!super::scheduled_for(&o));
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches the light builders counted for each project, twice their number at work on one token budget.
#[test]
fn the_light_builders_are_one_count_for_both() {
    let dir = TempDir::new("pair-light");
    let [f, o, _] = worked(&dir, "o");
    let pair = of_factory(&f, None).unwrap();
    let light = karo_text::builder_pool::Tree {
        tree: dir.path().join("o/.worktrees/light1"),
        feature: "900".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&o, &[light]).unwrap();
    let left = |c: &Path| crate::tiers::lights_in(c, Some(&pair));
    assert_eq!((left(&f), left(&o)), (1, 2));
    assert_eq!(crate::tiers::lights_in(&o, None), 2);
}

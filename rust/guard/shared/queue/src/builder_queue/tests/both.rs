use std::path::Path;

use karo_lane::pair::Pair;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree};

use super::super::{at_work_in, builders_in};

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a count of builders for each of two projects worked, which would put twice the recorded number at work in the one container.
#[test]
fn the_two_projects_worked_share_the_factory_s_one_builder_count() {
    let dir = TempDir::new("both-count");
    let [f, o] = ["f", "o"].map(|n| dir.path().join(n).join(".git"));
    let hold = |common: &Path, held: usize| {
        let trees: Vec<Tree> = (1..=held)
            .map(|n| Tree {
                tree: common.with_file_name(format!("b{n}")),
                feature: "900".to_owned(),
                tasks: vec![format!("T{n}")],
                since: String::new(),
            })
            .collect();
        std::fs::create_dir_all(common).unwrap();
        builder_pool::write(common, &trees).unwrap();
    };
    hold(&f, 2);
    hold(&o, 1);
    let set = |n: &str, count: usize| {
        let at = dir.path().join(n).join(".settings/switches.toml");
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, format!("[builders]\nstate = \"{count}\"\n")).unwrap();
    };
    set("f", 5);
    // the other project's own record is not asked
    set("o", 9);
    let pair = Pair {
        factory: f.clone(),
        other: o.clone(),
        name: "o".to_owned(),
    };
    assert_eq!((at_work_in(&f), at_work_in(&o)), (2, 1));
    let of = |common: &Path, pair| builders_in(common.parent(), Some(common), pair);
    assert_eq!((of(&f, Some(&pair)), of(&o, Some(&pair))), (4, 3));
    assert_eq!((of(&f, None), of(&o, None)), (5, 9));
    hold(&f, 6);
    assert_eq!(of(&o, Some(&pair)), 0);
}

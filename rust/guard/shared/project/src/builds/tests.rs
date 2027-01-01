use std::path::{Path, PathBuf};

use super::{compilers, folder, named, or_nowhere, or_tools, NOWHERE, TOOLS};
use crate::testkit::shop;
use crate::Names;

fn given(folder_: &str) -> Option<String> {
    folder(&Names::read(&format!("[folders]\nbuilds = \"{folder_}\"\n")).unwrap())
}

// Catches a folder that the sweeps would empty though it holds more than builds: the home itself, one above it, or one anywhere on the disk.
// Asserts DISK_SWEPT_BY_AGE.only_under_root.
#[test]
fn a_folder_that_is_not_under_the_home_is_none() {
    assert_eq!(given(".cache/shop").as_deref(), Some(".cache/shop"));
    for bad in ["", ".", "..", "/", "/srv/builds", "a/../.."] {
        assert_eq!(given(bad), None, "{bad}");
    }
}

// Catches a project that names none given a folder all the same, which its sweeps would then empty.
// Asserts DISK_SWEPT_BY_AGE.only_under_root.
#[test]
fn a_project_that_names_none_has_none() {
    shop();
    let home = Path::new("/h");
    assert_eq!(named(home), None);
    assert_eq!(or_nowhere(home), PathBuf::from(NOWHERE));
    assert_eq!(or_tools(home), home.join(TOOLS));
    assert!(compilers().is_empty());
}

// Catches this project's setting and its launchers' folder parted: the tools' programs of a tree stand beside its tests' builds, and a
// folder that only one of the two names is never swept.
// Asserts DISK_SWEPT_BY_AGE.dead_directory.
#[test]
fn the_tools_own_project_builds_where_its_launchers_do() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap();
    let names = Names::at(top);
    assert_eq!(folder(&names).as_deref(), Some(TOOLS));
    assert_eq!(names.list("compilers"), ["cargo", "rustc"]);
    for launcher in ["scripts/gates/karo-gate.sh", "scripts/hooks/karo-guard.sh"] {
        let text = std::fs::read_to_string(top.join(launcher)).unwrap();
        let held = text.contains(&format!("/{TOOLS}/$BUILD_NAME"));
        assert!(held, "{launcher}");
    }
}

// Catches this project's builds looked for outside the home it is asked of.
// Asserts DISK_SWEPT_BY_AGE.only_under_root.
#[test]
fn this_project_s_builds_are_under_the_home() {
    assert_eq!(named(Path::new("/h")), Some(Path::new("/h").join(TOOLS)));
}

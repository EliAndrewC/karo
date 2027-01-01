// The capped programs of a light builder: which trees get them, and that each is held to its bound.

use std::path::Path;
use std::process::Command;

use super::{path, DIR};

// A tree named `name` that holds the folder of the placed programs.
fn tree_of_ours(t: &karo_os::tempdir::TempDir, name: &str) -> std::path::PathBuf {
    let tree = t.path().join(".worktrees").join(name);
    let placed = tree.join("scripts/gates/placed");
    std::fs::create_dir_all(&placed).unwrap();
    std::fs::write(placed.join("cargo"), "").unwrap();
    tree
}

// Catches a light builder whose searches can fill the container.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_light_tree_s_builder_finds_the_capped_programs_first_and_a_rust_tree_s_its_own() {
    let t = karo_os::tempdir::TempDir::new("capped");
    let common = t.path().join(".git");
    let (pool, light) = (&tree_of_ours(&t, "b2"), &tree_of_ours(&t, "light2"));
    // Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
    let got = path(&common, pool, Some("/a".into())).unwrap();
    let placed = |tree: &Path| tree.join("scripts/gates/placed").display().to_string();
    assert_eq!(got, format!("{}:/a", placed(pool)).as_str());
    let dir = karo_text::names::lane_dir(&common).join(DIR);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("python3"), "").unwrap();
    let got = path(&common, light, Some("/a:/b".into())).unwrap();
    // Asserts MEMORY_BOUGHT_WITH_TIME.own_script_bounded.
    assert!(!dir.join("python3").exists());
    assert_eq!(
        got,
        format!("{}:{}:/a:/b", dir.display(), placed(light)).as_str()
    );
    let got = path(&common, light, None).unwrap();
    assert!(got
        .to_string_lossy()
        .ends_with(":/usr/local/bin:/usr/bin:/bin"));
    std::fs::write(t.path().join("text"), "a\nb c\n").unwrap();
    let grep = |words: &str, file: &Path| {
        let out = Command::new(dir.join("grep")).arg(words).arg(file).output();
        String::from_utf8(out.unwrap().stdout).unwrap()
    };
    // an argument with a space reaches the program whole
    assert_eq!(grep("b c", &t.path().join("text")), "b c\n");
    // the bound reaches the program it runs
    let limits = grep("Max address space", Path::new("/proc/self/limits"));
    assert!(limits.contains("1073741824"), "{limits}");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_program_that_cannot_be_written_or_a_path_that_cannot_be_joined_refuses_the_start() {
    let t = karo_os::tempdir::TempDir::new("capped");
    let light = Path::new("/w/.worktrees/light2");
    let file = t.path().join("file");
    std::fs::write(&file, "x").unwrap();
    let why = path(&file, light, None).unwrap_err();
    assert!(why.starts_with("its capped programs could"), "{why}");
    // a directory with the path's own separator in its name
    assert!(path(&t.path().join("a:b"), light, None).is_err());
}

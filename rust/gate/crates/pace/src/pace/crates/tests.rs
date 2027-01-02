// The manifests as one revision holds them.

use karo_os::tempdir::TempDir;

use super::*;

// Would catch a dependency of a manifest that names no package hung on another crate.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_dependency_of_no_package_is_no_crate_s() {
    let dir = TempDir::new("pace-crates");
    let git = |words: &[&str]| {
        let said = karo_os::testkit::git::run(&dir.path().to_string_lossy(), words);
        assert!(said.ok(), "{}", said.err);
    };
    git(&["init", "-q", "-b", "main"]);
    let manifest = dir.join("rust/x/Cargo.toml");
    std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    std::fs::write(manifest, "[dependencies]\nserde = \"1\"\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "one"]);
    let all = Crates::at(dir.path(), "main").unwrap();
    assert!(all.on.is_empty());
}

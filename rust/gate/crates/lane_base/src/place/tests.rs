// The place's one reading of the disk, and what it answers from memory.

use std::path::Path;

use serde_json::json;

use super::Place;

#[test]
fn a_place_reads_its_tree_and_each_phase_line_s_clone_canonical_and_a_missing_one_as_named() {
    let dir = karo_os::tempdir::TempDir::new("lane-place");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let (real, link) = (root.join("real"), root.join("link"));
    std::fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (by_link, by_name) = (link.to_str().unwrap(), real.to_str().unwrap());
    let events = [
        json!({"ev": "Phase", "clone": by_link}),
        json!({"ev": "Phase", "clone": by_link}),
        json!({"ev": "Phase", "clone": "/no/such/clone"}),
        json!({"ev": "Phase"}),
        json!({"ev": "PreToolUse", "clone": "/not/a/phase"}),
    ];
    let place = Place::read(&link, &events);
    assert_eq!(place.roots(), [link.clone(), real.clone()]);
    let clones: Vec<(&str, &Path)> = place
        .clones
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_path()))
        .collect();
    let mut want = vec![
        ("/no/such/clone", Path::new("/no/such/clone")),
        (by_link, real.as_path()),
    ];
    want.sort_unstable();
    assert_eq!(clones, want);
    assert!(place.is(by_link));
    // a clone no event named is read as it is spelled
    assert!(place.is(by_name));
    assert!(!place.is("/no/such/clone"));
}

// Catches a file of another language found in no package, so that its red is run again nowhere and is charged to a change unasked.
#[test]
fn a_file_s_package_is_as_its_project_marks_it() {
    use karo_gate_core::ci::fixtures::put;
    let dir = karo_os::tempdir::TempDir::new("lane-package");
    let top = dir.path();
    put(top, "rust/Cargo.toml", "[workspace]\n");
    put(top, "rust/c/Cargo.toml", "[package]\n");
    put(top, "till/pyproject.toml", "");
    let of = |path: &str| super::package_of(top, path);
    assert_eq!(of("rust/c/src/a.rs").unwrap(), "rust/c");
    assert_eq!((of("rust/a.rs"), of("till/a.py")), (None, None));
    let shop = "[package]\nmarker = \"pyproject.toml\"\n[kinds]\ncode = [\".py\"]\n";
    put(top, karo_project::build::FILE, shop);
    assert_eq!(of("till/tests/a.py").unwrap(), "till");
    assert_eq!(of("a.py"), None);
    put(top, "pyproject.toml", "");
    assert_eq!(of("a.py").unwrap(), ".");
}

// A feature's shape and phase, over features a test writes.

use std::path::Path;

use super::{names, of, said, Said, SHAPES};

fn put(root: &Path, name: &str, file: &str, text: &str) {
    let d = root.join("specs/open/features").join(name);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(file), text).unwrap();
}

// Would catch: a reason read as part of the name, and a word that is no shape's taken for none.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn a_spec_names_one_of_the_four_or_none() {
    assert_eq!(said("# X\n"), Said::Nothing);
    assert_eq!(
        said("**Shape**: none (one tool, made once)\n"),
        Said::Shapeless
    );
    assert_eq!(
        said("**Shape**: research request\n"),
        Said::Shaped(&SHAPES[3])
    );
    assert_eq!(said("**Shape**: Sweep\n"), Said::Unknown("Sweep"));
    assert_eq!(
        names(),
        "Overhaul, Changeover, Target, Research request or none"
    );
}

// Would catch: a successor asked its shape's first phase again, or read as having no shape; and two features that name each other read for ever.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase.
#[test]
fn a_successor_takes_over_the_shape_and_the_phase() {
    let dir = karo_os::tempdir::TempDir::new("feature-shape");
    let root = dir.path();
    let told = |name: &str| {
        let now = of(&root.join("specs/open/features").join(name));
        now.map(|n| n.map(|n| n.told()))
    };
    let shaped = "**Shape**: Overhaul\n**Successors**: 601\n";
    put(root, "600-a", "spec.md", shaped);
    put(root, "601-b", "spec.md", "**Successors**: 602\n");
    put(root, "602-c", "spec.md", "**Shape**: Overhaul\n");
    assert_eq!(told("602-c"), Ok(Some("Overhaul, design".to_owned())));
    put(root, "600-a", "shape.md", "**Phase**: trials\n");
    for name in ["600-a", "601-b", "602-c"] {
        assert_eq!(told(name), Ok(Some("Overhaul, trials".to_owned())));
    }
    // its own phase, once it has one, and its own shape
    put(root, "602-c", "shape.md", "**Phase**: over\n");
    assert_eq!(told("602-c"), Ok(Some("Overhaul, over".to_owned())));
    put(root, "601-b", "spec.md", "**Shape**: Changeover\n");
    assert_eq!(told("601-b"), Ok(Some("Changeover, settle".to_owned())));
    put(root, "601-b", "spec.md", "**Shape**: Target\n");
    assert_eq!(told("601-b"), Ok(Some("Target".to_owned())));
    put(root, "601-b", "spec.md", "**Shape**: none\n");
    assert_eq!(told("601-b"), Ok(None));
    put(root, "601-b", "spec.md", "**Shape**: Sweep\n");
    assert!(told("601-b")
        .unwrap_err()
        .contains("601-b/spec.md: `**Shape**: Sweep` names no shape"));
    put(root, "603-d", "spec.md", "**Successors**: 604\n");
    put(root, "604-e", "spec.md", "**Successors**: 603\n");
    assert_eq!(told("604-e"), Ok(None));
    assert_eq!(told("605-f"), Ok(None));
}

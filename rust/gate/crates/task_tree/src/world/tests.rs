// The fixtures of a described world.

use karo_gate_core::ci::fixtures::{git, put};

// Catches a fixture that leaves the tasks filed off `develop`, or writes a door that is not the words it is asked by.
// SLOW: a described world
#[test]
fn the_fixtures_for_the_doors_and_the_filing_say_what_they_wrote() {
    let (dir, root) = crate::told::layout_world("pool-doors");
    put(&root, "scripts/filed.py", "x = 1\n");
    super::filed_on_develop(&root);
    assert_eq!(
        git(&root, &["rev-parse", "develop"]),
        git(&root, &["rev-parse", "HEAD"])
    );
    let e = super::staged(&dir);
    assert!(e.staged && e.land.ends_with(&["land".to_owned()]));
    assert!(e.apply[0].ends_with("apply.sh"));
}

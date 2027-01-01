// A set in a tree that stands behind `staging`.

use super::{git, World, RECORD, SET};

// Would catch a trial opened from the value of a tree left behind, and one opened for a setting that staging alone has moved.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_set_in_a_tree_left_behind_opens_one_trial_from_staging_s_value() {
    let w = World::new("trial-behind");
    let tree = &w.place.tree;
    let first = git(tree, &["rev-parse", "HEAD"]);
    w.put(
        RECORD,
        "[builders]\nstate = \"6\"\n\n[places]\nstate = \"9\"\n",
    );
    git(tree, &["commit", "-q", "-a", "-m", "set"]);
    git(tree, &["update-ref", *karo_text::names::STAGING, "HEAD"]);
    git(tree, &["checkout", "-q", "--detach", first.trim()]);
    let said = w.set("builders", "8", SET, "");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert!(said.stdout.contains("TRIAL: builders 6 to 8"));
    assert_eq!(w.rows().len(), 1);
}

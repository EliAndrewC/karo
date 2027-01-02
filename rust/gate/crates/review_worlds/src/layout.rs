// Builds the branch layout for the test worlds of the reviews' crates: a world has it once its registry names the coordinator's tree, as the
// resolver reads it (`karo_text::layout`). Without that entry the resolver takes the world for a plain repository.

use std::path::{Path, PathBuf};

use karo_text::builder_pool::{self, Tree, COORDINATOR};
use karo_text::layout::Layout;

// Names `tree` as the coordinator's in the registry of the git common directory `common`, keeping every other tree's entry, so that
// the world has a coordinator.
pub fn name_coordinator(common: &Path, tree: &Path) {
    let mut trees = builder_pool::read_all(common);
    trees.retain(|t| !t.coordinator());
    trees.push(Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    });
    builder_pool::write(common, &trees).unwrap();
    assert!(Layout::from_common(common).has_coordinator());
}

// The coordinator's tree of the main checkout `checkout`, `<checkout>/.worktrees/coordinator`, named in the registry. The directory
// itself is not made: a caller whose test needs it to stand makes it.
#[expect(
    clippy::must_use_candidate,
    reason = "a test that only makes the world takes no path from it"
)]
pub fn coordinator_of(checkout: &Path) -> PathBuf {
    let tree = checkout
        .join(karo_text::layout::WORKTREES)
        .join(COORDINATOR);
    name_coordinator(&checkout.join(".git"), &tree);
    tree
}

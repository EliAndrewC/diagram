// Builds the branch layout for the test worlds of this crate: a world has it once its registry names the coordinator's tree, as the
// resolver reads it (`l7r_base::layout`, [`Shape::Layout`]). Without that entry the resolver takes the world for a plain session clone.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree, COORDINATOR};
use l7r_base::layout::{Layout, Shape};

// Names `tree` as the coordinator's in the registry of the git common directory `common`, keeping every other tree's entry, so that
// the world answers [`Shape::Layout`].
pub(crate) fn name_coordinator(common: &Path, tree: &Path) {
    let mut trees = builder_pool::read_all(common);
    trees.retain(|t| !t.coordinator());
    trees.push(Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    });
    builder_pool::write(common, &trees).unwrap();
    assert_eq!(Layout::from_common(common).shape(), Shape::Layout);
}

// The coordinator's tree of the main checkout `checkout`, `<checkout>/.worktrees/coordinator`, named in the registry. The directory
// itself is not made: a caller whose test needs it to stand makes it.
pub(crate) fn coordinator_of(checkout: &Path) -> PathBuf {
    let tree = checkout.join(l7r_base::layout::WORKTREES).join(COORDINATOR);
    name_coordinator(&checkout.join(".git"), &tree);
    tree
}

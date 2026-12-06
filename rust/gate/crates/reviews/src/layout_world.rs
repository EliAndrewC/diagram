//! The develop branch layout for the reviews crate's test worlds (feature 476 T46, step 11's unit R-T21; the measure crate's
//! `layout_world` of 476 T40, which this crate cannot reach): a world is in the new shape once its registry names the coordinator's
//! tree, as the resolver reads it (`l7r_shared::layout`, [`Shape::Layout`]); with no such entry it is the session clone's old shape,
//! whose answers step 11's R0 deletes.

use std::path::{Path, PathBuf};

use l7r_shared::builder_pool::{self, Tree, COORDINATOR};
use l7r_shared::layout::{Layout, Shape};

/// `tree` named the coordinator's in the registry of the git common directory `common`, every other entry kept; the world then
/// answers [`Shape::Layout`].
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

/// The coordinator's tree of the main checkout `checkout` (its `.git` the common directory), `<checkout>/.worktrees/coordinator`,
/// named in the registry; the directory itself is made by the caller where its test needs it to stand.
pub(crate) fn coordinator_of(checkout: &Path) -> PathBuf {
    let tree = checkout
        .join(l7r_shared::layout::WORKTREES)
        .join(COORDINATOR);
    name_coordinator(&checkout.join(".git"), &tree);
    tree
}

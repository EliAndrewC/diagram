//! The develop branch layout for the record crate's test worlds (feature 476 T45, step 11's unit R-T20; the measure crate's
//! `layout_world` of 476 T40, which this crate cannot reach): a main checkout whose `.git` is the common directory and whose
//! registry names the coordinator's tree, so the resolver reads [`Shape::Layout`]; with no such entry a world is the session
//! clone's old shape, whose answers step 11's R0 deletes.

use std::path::{Path, PathBuf};

use l7r_shared::builder_pool::{self, Tree, COORDINATOR};
use l7r_shared::layout::{Layout, Shape, WORKTREES};

/// A tree `<checkout>/.worktrees/<role>` linked to the main checkout `checkout` as `git worktree add` links one (its `.git` a file
/// naming `<checkout>/.git/worktrees/<role>`, whose `commondir` is the checkout's `.git`), with no git run; the registry names
/// `<checkout>/.worktrees/coordinator` the coordinator's tree, so the world answers [`Shape::Layout`]. `checkout` is made, and
/// should be canonical, since the resolver answers canonical paths.
pub(crate) fn tree(checkout: &Path, role: &str) -> PathBuf {
    let common = checkout.join(".git");
    let own = common.join("worktrees").join(role);
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    let tree = checkout.join(WORKTREES).join(role);
    std::fs::create_dir_all(&tree).unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    let mut trees = builder_pool::read_all(&common);
    trees.retain(|t| !t.coordinator());
    trees.push(Tree {
        tree: checkout.join(WORKTREES).join(COORDINATOR),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    });
    builder_pool::write(&common, &trees).unwrap();
    let layout = Layout::of(&tree).unwrap();
    assert_eq!(
        (layout.shape(), layout.main_checkout()),
        (Shape::Layout, checkout.to_path_buf())
    );
    tree
}

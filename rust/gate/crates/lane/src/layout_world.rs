//! The develop branch layout for the lane's test worlds (feature 476 T34, step 11's unit R-T9): a world is in the new shape once
//! its registry names the coordinator's tree, as the resolver reads it (`l7r_shared::layout`, [`Shape::Layout`]); with no such
//! entry it is the session clone's old shape, whose answers step 11's R0 deletes.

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

/// [`coordinator_of`] with the tree made: a linked worktree of `checkout` at its `HEAD`, detached, so it holds what the checkout
/// committed (476 T38, for the tiers' and the switch's worlds, whose knobs are set in that tree); `/.worktrees/` added to the
/// checkout's `info/exclude`, as the repository's own ignore keeps the trees out of its status (476 T53, from 463 T068's
/// `coordinated`, which this replaces).
pub(crate) fn coordinator_tree(checkout: &Path) -> PathBuf {
    let tree = checkout
        .join(l7r_shared::layout::WORKTREES)
        .join(COORDINATOR);
    let info = checkout.join(".git").join("info");
    std::fs::create_dir_all(&info).unwrap();
    let exclude = info.join("exclude");
    let kept = std::fs::read_to_string(&exclude).unwrap_or_default();
    let line = format!("/{}/", l7r_shared::layout::WORKTREES);
    if !kept.lines().any(|l| l == line) {
        std::fs::write(&exclude, format!("{kept}{line}\n")).unwrap();
    }
    let at = tree.to_string_lossy();
    l7r_gate_core::ci::fixtures::git(checkout, &["worktree", "add", "-q", "--detach", &at]);
    assert!(tree.join(".git").is_file());
    coordinator_of(checkout)
}

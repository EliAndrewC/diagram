//! THE DEVELOP BRANCH LAYOUT OVER A SCRATCH REPOSITORY (feature 463 T068, step 3 unit T28): the shape the lane's end, the
//! correctness tier's step and the hand-in's clone are read in once step 8 registers the coordinator's tree (`l7r_shared::layout`,
//! FR-008) - the repository's own tree the main checkout, the coordinator's a linked worktree under its `.worktrees/` (its `.git` a
//! FILE), named by the pool registry's reserved holder. The runner's own world has its twin (`runner/run/tests/layout.rs`, T051).

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::git;
use l7r_shared::builder_pool::{self, Tree};
use l7r_shared::layout::{Layout, Shape, WORKTREES};

/// The repository at `root` (its common directory `common`) moved to the develop branch layout: the coordinator's tree
/// `<root>/.worktrees/coordinator` added at `HEAD` (kept out of the checkout's status, as the repository's own ignore keeps it) and
/// registered under [`builder_pool::COORDINATOR`]; the resolver then answers it, not the common directory's parent.
pub(crate) fn coordinated(root: &Path, common: &Path) -> PathBuf {
    let coordinator = root.join(WORKTREES).join("coordinator");
    std::fs::create_dir_all(common.join("info")).unwrap();
    std::fs::write(
        common.join("info").join("exclude"),
        format!("/{WORKTREES}/\n"),
    )
    .unwrap();
    git(
        root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &coordinator.to_string_lossy(),
            "HEAD",
        ],
    );
    assert!(coordinator.join(".git").is_file());
    let mut trees = builder_pool::read_all(common);
    trees.push(Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: "2026-12-01T00:00:00Z".to_owned(),
    });
    builder_pool::write(common, &trees).unwrap();
    let layout = Layout::from_common(common);
    assert_eq!(layout.shape(), Shape::Layout);
    assert_eq!(layout.coordinator(), coordinator);
    coordinator
}

//! THE DEVELOP BRANCH LAYOUT OVER A WORLD (feature 463 T051, step 3 unit T11): the shape the runner's files are read in once step 8
//! registers the coordinator's tree (`l7r_shared::layout`, FR-008) - the world's own tree the main checkout, the coordinator's a
//! linked worktree under its `.worktrees/` (its `.git` a FILE), named by the pool registry's reserved holder. The runner's files of
//! units T11 and T12 each run one case of theirs in it.

use l7r_shared::layout::{Layout, Shape, WORKTREES};

use super::*;

/// The world `w` moved to the develop branch layout: the coordinator's tree `<repo>/.worktrees/coordinator` added at `origin/main`
/// (kept out of the checkout's status, as the repository's own ignore keeps it) and registered under
/// [`builder_pool::COORDINATOR`]; the resolver then answers it, not the common directory's parent.
pub(super) fn coordinated(w: &World) -> PathBuf {
    let coordinator = w.clone.join(WORKTREES).join("coordinator");
    std::fs::create_dir_all(w.common.join("info")).unwrap();
    std::fs::write(
        w.common.join("info").join("exclude"),
        format!("/{WORKTREES}/\n"),
    )
    .unwrap();
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &coordinator.to_string_lossy(),
            "origin/main",
        ],
    );
    assert!(coordinator.join(".git").is_file());
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: "2026-12-01T00:00:00Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let layout = Layout::from_common(&w.common);
    assert_eq!(layout.shape(), Shape::Layout);
    assert_eq!(layout.coordinator(), coordinator);
    coordinator
}

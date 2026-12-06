//! THE DEVELOP BRANCH LAYOUT OVER A WORLD (feature 463 T051, step 3 unit T11; every world since 476 T35, step 11's unit R-T10): the
//! shape the runner's files are read in once step 8 registers the coordinator's tree (`l7r_shared::layout`, FR-008) - the world's
//! main checkout holding the common directory, the coordinator's tree a linked worktree under its `.worktrees/` (its `.git` a FILE),
//! named by the pool registry's reserved holder. [`super::world`] makes every world so; the old shape, no coordinator named, is gone.

use l7r_shared::layout::{Layout, Shape, WORKTREES};

use super::*;

/// The world `w`'s coordinator's tree ([`World::clone`]) made: added on `main`, which the main checkout left for a detached head,
/// kept out of the checkout's status as the repository's own ignore keeps it, and registered under [`builder_pool::COORDINATOR`];
/// the resolver then answers it, not the common directory's parent. [`super::world`]'s last step.
pub(super) fn coordinate(w: &World) {
    let coordinator = &w.clone;
    assert_eq!(
        *coordinator,
        w.checkout.join(WORKTREES).join(builder_pool::COORDINATOR)
    );
    std::fs::create_dir_all(w.common.join("info")).unwrap();
    std::fs::write(
        w.common.join("info").join("exclude"),
        format!("/{WORKTREES}/\n"),
    )
    .unwrap();
    git(
        &w.checkout,
        &[
            "worktree",
            "add",
            "-q",
            &coordinator.to_string_lossy(),
            "main",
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
    assert_eq!(coordinated(w), *coordinator);
}

/// The coordinator's tree of the world `w`, as the resolver answers it - never the main checkout that holds the common directory.
pub(super) fn coordinated(w: &World) -> PathBuf {
    let layout = Layout::from_common(&w.common);
    assert_eq!(layout.shape(), Shape::Layout);
    assert_ne!(layout.coordinator(), w.checkout);
    layout.coordinator()
}

/// [`coordinated`] at the staged setting (463 T052): the switch record, which the resolver reads from the coordinator's tree
/// (`Layout::switch_home`), the world's own `staged` wrote there - `staging` and `develop` as they stand.
pub(super) fn coordinated_staged(w: &World) -> PathBuf {
    assert_eq!(
        l7r_shared::tiers::hand_in_base(&w.common),
        Ok(builder_pool::Base::Staged)
    );
    coordinated(w)
}

/// A world's mirror stand-in (463 T052), committed and on `origin/main` so every tree has it: `scripts/sync-with-main.sh` writing
/// the tree it ran in to `<common>/mirrored-in`.
pub(super) fn mirror_recorded(w: &World) {
    put(
        &w.clone,
        "scripts/sync-with-main.sh",
        "#!/bin/sh\npwd -P > \"$(git rev-parse --git-common-dir)/mirrored-in\"\n",
    );
    std::process::Command::new("chmod")
        .arg("+x")
        .arg(w.clone.join("scripts/sync-with-main.sh"))
        .status()
        .unwrap();
    git(&w.clone, &["add", "-A", "scripts"]);
    git(&w.clone, &["commit", "-qm", "the mirror's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

/// The tree the mirror stand-in last ran in.
pub(super) fn mirrored_in(w: &World) -> PathBuf {
    PathBuf::from(
        std::fs::read_to_string(w.common.join("mirrored-in"))
            .unwrap()
            .trim(),
    )
}

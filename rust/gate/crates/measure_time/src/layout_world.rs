// Registries of trees for this crate's test repositories. The code under test resolves a repository's layout from its registry
// (`l7r_base::layout`): one that names a coordinator's tree keeps its trees under `<checkout>/.worktrees/` ([`Shape::Layout`]).
// `l7r_gate_core` has a module of the same name for its own dependents; its helpers build on that crate's fixtures.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree, COORDINATOR};
use l7r_base::layout::{Layout, Shape};

// Names `tree` as the coordinator's in the registry of the git common directory `common` and keeps every other entry, so that the
// repository resolves to [`Shape::Layout`].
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

// Registers `<checkout>/.worktrees/coordinator` as the coordinator's tree of the main checkout `checkout` and returns its path. The
// directory itself is not made: a test that needs it makes it.
pub(crate) fn coordinator_of(checkout: &Path) -> PathBuf {
    let tree = checkout.join(l7r_base::layout::WORKTREES).join(COORDINATOR);
    name_coordinator(&checkout.join(".git"), &tree);
    tree
}

// A second repository at `<dir>/.clones/old`, with an event log `l7r-events/<file>` holding `text` and a `task-starts.jsonl` of its own.
// Tests put it inside the checkout to show that no reader takes a line from a repository that is not the root's own.
pub(crate) fn stray_clone(dir: &Path, file: &str, text: &str) -> PathBuf {
    let clones = dir.join(".clones");
    let old = clones.join("old");
    std::fs::create_dir_all(&old).unwrap();
    assert!(std::process::Command::new("git")
        .arg("-C")
        .arg(&old)
        .args(["init", "-q"])
        .status()
        .unwrap()
        .success());
    let git = old.join(".git");
    std::fs::create_dir_all(git.join("l7r-events")).unwrap();
    std::fs::write(git.join("l7r-events").join(file), text).unwrap();
    std::fs::write(
        git.join("task-starts.jsonl"),
        "{\"feature\": \"463-x\", \"task\": \"T56\", \"utc\": \"2026-11-01T09:00:00Z\"}\n",
    )
    .unwrap();
    clones
}

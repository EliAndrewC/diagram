// The develop branch layout for the measure crate's test worlds (feature 476 T40, step 11's unit R-T15; the lane crate's
// `layout_world` of 476 T34, which this crate cannot reach): a world is in the new shape once its registry names the coordinator's
// tree, as the resolver reads it (`l7r_shared::layout`, [`Shape::Layout`]); with no such entry it is the session clone's old shape,
// whose answers step 11's R0 deletes.

use std::path::{Path, PathBuf};

use l7r_shared::builder_pool::{self, Tree, COORDINATOR};
use l7r_shared::layout::{Layout, Shape};

// `tree` named the coordinator's in the registry of the git common directory `common`, every other entry kept; the world then
// answers [`Shape::Layout`].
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

// The coordinator's tree of the main checkout `checkout` (its `.git` the common directory), `<checkout>/.worktrees/coordinator`,
// named in the registry; the directory itself is made by the caller where its test needs it to stand.
pub(crate) fn coordinator_of(checkout: &Path) -> PathBuf {
    let tree = checkout
        .join(l7r_shared::layout::WORKTREES)
        .join(COORDINATOR);
    name_coordinator(&checkout.join(".git"), &tree);
    tree
}

// A repository of the old shape's session clone at `<dir>/.clones/old` (`git init`, its `.git` a directory of its own), holding the event
// log `l7r-events/<file>` with `text` and a `task-starts.jsonl`: none stands since 463 step 13, so no reader reaches it (476 T79).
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

#[cfg(test)]
mod tests {
    // 477 T703: the time half took the tests that named a coordinator over an old one, so this crate's own copy is driven here - a
    // second naming drops the first, one coordinator entry left.
    #[test]
    fn naming_the_coordinator_again_keeps_one_entry() {
        let dir = crate::checks::scratch("layout-world-again");
        let common = dir.join(".git");
        std::fs::create_dir_all(&common).unwrap();
        super::name_coordinator(&common, &dir.join("one"));
        let tree = super::coordinator_of(&dir);
        let trees = l7r_shared::builder_pool::read_all(&common);
        assert_eq!(
            trees.iter().map(|t| t.tree.clone()).collect::<Vec<_>>(),
            [tree]
        );
    }
}

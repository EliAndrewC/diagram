// The main checkout's layout for the lane's test worlds: a world has it once its registry names the coordinator's tree, as the
// resolver reads it (`l7r_base::layout`, [`Shape::Layout`]); with no such entry it reads as the other shape, a session clone.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree, COORDINATOR};
use l7r_base::layout::{Layout, Shape};

// `tree` named the coordinator's in the registry of the git common directory `common`, every other entry kept; the world then
// answers [`Shape::Layout`].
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
    assert_eq!(Layout::from_common(common).shape(), Shape::Layout);
}

// The coordinator's tree of the main checkout `checkout` (its `.git` the common directory), `<checkout>/.worktrees/coordinator`,
// named in the registry; the directory itself is made by the caller where its test needs it to stand.
#[expect(
    clippy::must_use_candidate,
    reason = "a test that only makes the world takes no path from it"
)]
pub fn coordinator_of(checkout: &Path) -> PathBuf {
    let tree = checkout.join(l7r_base::layout::WORKTREES).join(COORDINATOR);
    name_coordinator(&checkout.join(".git"), &tree);
    tree
}

// [`coordinator_of`] with the tree made: a linked worktree of `checkout` at its `HEAD`, detached, so it holds what the checkout
// committed, the switches among it; `/.worktrees/` added to the checkout's `info/exclude`, as the repository's own ignore keeps
// the trees out of its status.
#[expect(
    clippy::must_use_candidate,
    reason = "a test that only makes the world takes no path from it"
)]
pub fn coordinator_tree(checkout: &Path) -> PathBuf {
    let tree = checkout.join(l7r_base::layout::WORKTREES).join(COORDINATOR);
    let info = checkout.join(".git").join("info");
    std::fs::create_dir_all(&info).unwrap();
    let exclude = info.join("exclude");
    let kept = std::fs::read_to_string(&exclude).unwrap_or_default();
    let line = format!("/{}/", l7r_base::layout::WORKTREES);
    if !kept.lines().any(|l| l == line) {
        std::fs::write(&exclude, format!("{kept}{line}\n")).unwrap();
    }
    let at = tree.to_string_lossy();
    super::fixtures::git(checkout, &["worktree", "add", "-q", "--detach", &at]);
    assert!(tree.join(".git").is_file());
    coordinator_of(checkout)
}

// A session clone's repository at `<dir>/.clones/old` (`git init`, its `.git` a directory of its own), holding the event log
// `l7r-events/<file>` with `text` and a `task-starts.jsonl`: it shows that no reader takes up a clone left there.
#[expect(
    clippy::must_use_candidate,
    reason = "a test that only makes the world takes no path from it"
)]
pub fn stray_clone(dir: &Path, file: &str, text: &str) -> PathBuf {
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
mod tests;

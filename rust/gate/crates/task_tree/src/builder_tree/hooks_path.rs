// PROCESS: RUST_FORMATTED_ON_COMMIT.set_in_every_tree
// The pre-commit format's setting on the clone. `core.hooksPath` is the relative `scripts/git-hooks`, which git reads against each
// worktree's own top, so set once in the clone's config it makes every pool tree, a linked worktree of it, run the pre-commit hook its
// own checkout holds: each commit's staged Rust files are formatted with nothing to remember. `scripts/container/setup-dev-env.sh` sets
// it too; a handout sets it where the clone does not already say so, a failed write left to the next handout.

use std::path::Path;

use crate::git;

pub(super) const KEY: &str = "core.hooksPath";
pub(super) const VALUE: &str = "scripts/git-hooks";

// PROCESS: RUST_FORMATTED_ON_COMMIT.set_in_every_tree
// [`KEY`] written in the clone's config where it does not hold [`VALUE`].
pub fn set(clone: &Path) {
    if super::large::owed(
        crate::git_out(clone, &["config", "--local", "--get", KEY]),
        VALUE,
    ) {
        let _ = git(clone, &["config", "--local", KEY, VALUE]);
    }
}

// PROCESS: RUST_FORMATTED_ON_COMMIT.set_in_every_tree
// THE PRE-COMMIT FORMAT'S SETTING ON THE CLONE (477 T665): `core.hooksPath` is the relative
// `scripts/git-hooks`, which git reads against each worktree's own top, so in the clone's config every pool tree, a linked worktree of
// it, runs the pre-commit hook its own checkout holds - each commit's staged Rust files formatted, with nothing to remember (the GM,
// 2026-12-16). `scripts/container/setup-dev-env.sh` sets it too; a handout sets it where the clone does not already say so, as
// `large.rs` does its settings, a failed write left to the next handout.

use std::path::Path;

use crate::git;

// The setting and its value.
pub(super) const KEY: &str = "core.hooksPath";
pub(super) const VALUE: &str = "scripts/git-hooks";

// PROCESS: RUST_FORMATTED_ON_COMMIT.set_in_every_tree
// [`KEY`] written in the clone's config where it does not hold [`VALUE`].
pub(super) fn set(clone: &Path) {
    if super::large::owed(
        crate::git_out(clone, &["config", "--local", "--get", KEY]),
        VALUE,
    ) {
        let _ = git(clone, &["config", "--local", KEY, VALUE]);
    }
}

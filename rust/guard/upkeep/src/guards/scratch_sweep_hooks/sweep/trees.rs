// THE CLEAN SCRATCH WORKTREE (451 T158, its plan review of 2026-11-22: naming one at a landing is an instruction, not the cleanup).
// A scratch worktree - a registered worktree of a clone or the mirror outside the clones directory, not the mirror, and in the
// develop branch layout not under the main checkout's `.worktrees/` (463 T023), nor a tree the pool's registry names (463 T143) - goes in the
// day's sweep and at a landing once (a) nothing in its tree or its administrative directory changed in the scratch threshold
// (`SCRATCH_SWEEP_TMP_HOURS`), (b) no live process holds a path under it, (c) a ref holds its HEAD (`git for-each-ref --contains`:
// its branch, or a commit already on one), so no commit is lost, and (d) `git worktree remove` without `--force` takes it - git
// itself refusing one with a modified or untracked file. A worktree failing any of them stays, named by `make land` as before:
// it may hold a builder's uncommitted probe, and which task made it is recorded nowhere.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use l7r_base::builder_pool;
use l7r_base::layout::{Layout, Shape, WORKTREES};

use super::{idle, worktrees, Config, Worktree};

// Where the develop branch layout's own trees stand (463 T023, FR-008): `<main checkout>/.worktrees`, the layout resolver's word on
// the mirror, where its registry names the coordinator's tree; None in today's shape, whose own trees are the clones directory's.
pub(crate) fn layout_trees(c: &Config) -> Option<PathBuf> {
    Layout::of(&c.mirror)
        .filter(|l| l.shape() == Shape::Layout)
        .map(|l| l.main_checkout().join(WORKTREES))
}

// A scratch worktree: outside the clones directory, not the mirror, in the develop branch layout not one of the main checkout's own
// trees under `.worktrees/` (a builder's, the lane's, the coordinator's: the pool's, never scratch), and in either shape no tree its
// repository's pool registry names (463 T143: step 7 registers the new layout's trees FREE before the cutover writes the coordinator's
// hold, so the shape is still today's - on 2026-12-02 the land gate's notice named all eleven as idle scratch with a
// `worktree remove --force` for each). The floor's notice (`disk.rs`) asks the same.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(crate) fn scratch(c: &Config, own: Option<&Path>, w: &Worktree) -> bool {
    !w.tree.starts_with(&c.clones)
        && w.tree != c.mirror
        && !own.is_some_and(|o| w.tree.starts_with(o))
        && !registered(w)
}

// The worktree's repository's pool registry (`<repo>/.git/builder-pool.json`, every entry, the reserved ones too) names its tree.
fn registered(w: &Worktree) -> bool {
    builder_pool::read_all(&w.repo.join(".git"))
        .iter()
        .any(|t| t.tree == w.tree)
}

// The scratch worktrees (a) to (c) allow, before git's own check.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
fn removable(c: &Config, cutoff: SystemTime, live: &[PathBuf]) -> Vec<Worktree> {
    let own = layout_trees(c);
    worktrees(c)
        .into_iter()
        .filter(|w| scratch(c, own.as_deref(), w))
        .filter(|w| idle(&w.tree, cutoff) && idle(&w.admin, cutoff))
        .filter(|w| !live.iter().any(|l| l.starts_with(&w.tree)))
        .filter(|w| head_on_a_ref(&w.tree))
        .collect()
}

// A ref contains the tree's HEAD: removing the tree loses no commit.
fn head_on_a_ref(tree: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(tree)
        .args(["for-each-ref", "--contains", "HEAD", "--count=1"])
        .output()
        .is_ok_and(|o| o.status.success() && !o.stdout.is_empty())
}

// The clean, idle scratch worktrees, each removed by `git worktree remove` (no `--force`): the trees removed.
pub(super) fn remove_clean(c: &Config, cutoff: SystemTime, live: &[PathBuf]) -> Vec<PathBuf> {
    removable(c, cutoff, live)
        .into_iter()
        .filter(|w| {
            Command::new("git")
                .arg("-C")
                .arg(&w.repo)
                .args(["worktree", "remove"])
                .arg(&w.tree)
                .output()
                .is_ok_and(|o| o.status.success())
        })
        .map(|w| w.tree)
        .collect()
}

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;

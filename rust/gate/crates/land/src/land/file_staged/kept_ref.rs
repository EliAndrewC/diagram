//! THE CLONE'S PLACE BESIDE A HELD FILING, KEPT BY REF (477 T355). Where a filing holds a directory back, `staging` takes a commit
//! of its own that lacks the clone's commit, and 477 T41 (T44 from a held tree) moved the clone to its own commit merged with that
//! tip, so what was filed became common ground and the clone's next round on the same lines filed. A filing taken by ref never moves
//! the coordinator's tree (the GM 2026-12-12: "Should filing just go into the same commit queue the builders use?"), so that merge is
//! kept as the tree's own ref, [`REF`], in place of its HEAD: the next filing files the clone's HEAD merged with it ([`from`]), the
//! same commit the moved clone's next round would have had, and a filing that holds nothing back drops it ([`set`]).
//!
//! `refs/worktree/` is each tree's own (git's per-worktree refs), so a filing aside in a scratch tree, or another tree's, never reads
//! or writes the clone's.

use std::path::Path;

use super::super::branches::{short, tip};
use super::super::unfinished::git;
use super::must;

/// The clone's own commit merged with the last held filing's tip, where a filing held something back.
pub(super) const REF: &str = "refs/worktree/l7r-file-staged-kept";

/// The commit a filing of `tree` files: its HEAD `head`, merged with [`REF`] where that stands and `head` does not hold it; `head`
/// itself where the two do not merge cleanly (the filing's merge onto `staging` then says what stops).
pub(super) fn from(tree: &Path, head: &str) -> Result<String, String> {
    let Some(kept) = tip(tree, REF)? else {
        return Ok(head.to_owned());
    };
    if git(tree, &["merge-base", "--is-ancestor", &kept, head])?.0 == 0 {
        return Ok(head.to_owned());
    }
    let (rc, out) = git(tree, &["merge-tree", "--write-tree", head, &kept])?;
    if rc != 0 {
        return Ok(head.to_owned());
    }
    let of = out.lines().next().unwrap_or_default().trim().to_owned();
    let msg = format!(
        "file-staged: the clone's {} beside its held filing {} (477 T355)",
        short(head),
        short(&kept)
    );
    must(
        tree,
        &["commit-tree", &of, "-p", head, "-p", &kept, "-m", &msg],
    )
}

/// [`REF`] in `tree` set to `at`, or dropped where `at` is none.
pub(super) fn set(tree: &Path, at: Option<&str>) -> Result<(), String> {
    match at {
        Some(at) => must(tree, &["update-ref", REF, at]).map(drop),
        None => git(tree, &["update-ref", "-d", REF]).map(drop),
    }
}

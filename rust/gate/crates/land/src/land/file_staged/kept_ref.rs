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
use super::{must, Done};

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

/// THE HELD TREE'S DOOR TAKES THE REF TOO (477 T394): what [`super::file_from`] files for `head` - `head` merged with `clone`'s
/// [`REF`] by [`from`] where `head` is the clone's HEAD, the commit `make file-staged` would file; `head` itself otherwise (a pool
/// tree's own commit, 464 T147, has no place kept). Before T394 the door filed the clone's HEAD alone, so after a held filing the
/// clone's next round on a file filed beside the held directory stopped there, as before 477 T44.
pub(super) fn of_clone(clone: &Path, head: &str) -> Result<String, String> {
    if git(clone, &["rev-parse", "HEAD"])?.1.trim() != head {
        return Ok(head.to_owned());
    }
    from(clone, head)
}

/// THE CLONE BESIDE A HELD FILING FROM A HELD TREE (477 T44): where [`super::file_from`]'s filing held a directory back, `staging`
/// took a commit of its own and lacks `head`, so `head` merged with the new tip is where its next round files from: `tree` itself
/// moves there where `before`, its HEAD before the filing, was `head` (`make task-add`'s released pool tree filing its own commit,
/// 464 T147; clean, as `file_from` asks), and the clone, never moved by a filing (477 T355), keeps it as its [`REF`] where its HEAD
/// is still `head`; a filing that held nothing back drops the clone's [`REF`] there, as `make file-staged`'s does (477 T394). Before
/// T44 the clone stayed at its own commit and a file filed beside the held directory, changed again by the clone, stopped its next
/// `make file-staged`. What the reply says of the clone.
pub(super) fn beside(
    tree: &Path,
    clone: &Path,
    head: &str,
    before: &str,
    d: &Done,
) -> Result<String, String> {
    let at = git(clone, &["rev-parse", "HEAD"])?.1;
    let Some(to) = d.clone_at.as_ref().filter(|_| !d.held.is_empty()) else {
        if at.trim() == head {
            set(clone, None)?;
        }
        return Ok("the clone itself untouched".to_owned());
    };
    // a path that does not resolve is none, never the tree, which stands (the filing ran its git there)
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    if before == head && real(tree) != real(clone) {
        must(tree, &["checkout", "-q", "--detach", to])?;
    }
    if at.trim() != head {
        return Ok(format!(
            "the clone, not at {}, untouched (that commit merged with the tip, keeping what was held: {})",
            short(head),
            short(to)
        ));
    }
    set(clone, Some(to))?;
    Ok(format!(
        "the clone untouched, its place beside that tip, keeping what was held, kept as {REF} ({}) - taken by ref, never checked out (477 T355)",
        short(to)
    ))
}

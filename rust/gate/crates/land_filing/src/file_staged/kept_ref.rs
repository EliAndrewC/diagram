// The clone's place beside a held filing, kept by ref. Where a filing holds a directory back, `staging` takes a commit of its own that
// lacks the clone's commit. The clone's commit merged with that tip makes what was filed common ground, so that the clone's next change
// of the same lines files without a conflict. A filing never moves the coordinator's tree to that merge, since another agent may be
// committing there; it keeps it as the tree's own ref, [`REF`]. The next filing files the clone's HEAD merged with it ([`from`]), and a
// filing that holds nothing back drops it ([`set`]).
//
// `refs/worktree/` is each tree's own (git's per-worktree refs), so a filing aside in a scratch tree, or another tree's, never reads
// or writes the clone's.

use std::path::Path;

use super::super::branches::{short, tip};
use super::super::unfinished::{git, merge_tree};
use super::{must, Done};

// The clone's own commit merged with the last held filing's tip, where a filing held something back.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.held_place_by_ref
pub const REF: &str = "refs/worktree/karo-file-staged-kept";

// The commit a filing of `tree` files: its HEAD `head`, merged with [`REF`] where that stands and `head` does not hold it; `head`
// itself where the two do not merge cleanly (the filing's merge onto `staging` then says what stops).
// PROCESS: FILING_REPLAYED_NEVER_MERGED.held_place_by_ref
pub fn from(tree: &Path, head: &str) -> Result<String, String> {
    let Some(kept) = tip(tree, REF)? else {
        return Ok(head.to_owned());
    };
    if git(tree, &["merge-base", "--is-ancestor", &kept, head])?.0 == 0 {
        return Ok(head.to_owned());
    }
    let merge = merge_tree(tree, &[], None, [head, &kept])?;
    if merge.rc != 0 {
        return Ok(head.to_owned());
    }
    let msg = format!(
        "file-staged: the clone's {} beside its held filing {} (477 T355)",
        short(head),
        short(&kept)
    );
    must(
        tree,
        &[
            "commit-tree",
            &merge.tree,
            "-p",
            head,
            "-p",
            &kept,
            "-m",
            &msg,
        ],
    )
}

// [`REF`] in `tree` set to `at`, or dropped where `at` is none.
pub fn set(tree: &Path, at: Option<&str>) -> Result<(), String> {
    match at {
        Some(at) => must(tree, &["update-ref", REF, at]).map(drop),
        None => git(tree, &["update-ref", "-d", REF]).map(drop),
    }
}

// What [`super::file_from`] files for `head`. Where `head` is the clone's HEAD, that is the commit `make file-staged` would file: `head`
// merged with `clone`'s [`REF`] by [`from`]. Filed alone, the clone's next change of a file filed beside a held directory would stop
// there. Any other `head`, a pool tree's own commit, has no place kept and is itself.
pub(super) fn of_clone(clone: &Path, head: &str) -> Result<String, String> {
    if git(clone, &["rev-parse", "HEAD"])?.1.trim() != head {
        return Ok(head.to_owned());
    }
    from(clone, head)
}

// The clone's place set after a filing from a held tree ([`super::file_from`]), and what the reply says of the clone. Where the filing
// held a directory back, `staging` lacks `head`, so `head` merged with the new tip is where its next round files from:
// - `tree` itself moves there where its HEAD before the filing, `before`, was `head`: `make task-add`'s released pool tree filing its
//   own commit, which is clean, as `file_from` asks.
// - The clone, never moved by such a filing, keeps it as its [`REF`] where its HEAD is still `head`.
//
// A filing that held nothing back drops the clone's [`REF`] where the clone's HEAD is still `head`. One whose every change was held back
// moved nothing, so the place kept before it stands: without it the next filing would lay again what was filed beside the held directory,
// and stop where `staging` has changed it since.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.held_place_by_ref
pub fn beside(
    tree: &Path,
    clone: &Path,
    head: &str,
    before: &str,
    d: &Done,
) -> Result<String, String> {
    let at = git(clone, &["rev-parse", "HEAD"])?.1;
    let Some(to) = d.clone_at.as_ref().filter(|_| !d.held.is_empty()) else {
        if d.held.is_empty() && at.trim() == head {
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

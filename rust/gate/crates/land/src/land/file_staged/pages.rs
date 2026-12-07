//! THE PAGES TREE FILED AT ITS QUEUE'S END (477 T88): `l7r-gate land --file-pages`, run by the page-session runner in the pages
//! role's tree (`/diagram/.worktrees/pages`, 476 step 11) once its queue's last session has ended (`l7r_gate_pages`'
//! `runner/work.rs`'s `filed`). The page sessions commit their own work, so this files the tree's HEAD and commits nothing, as
//! `make file-staged COMMITTED=1` does ([`super::file_committed`]): steps 3 to 5 of [`super`] - the swap onto `staging`, a merge by
//! the taking of main's rules where a hand-in moved its tip, a directory the landing would refuse held back - and the tree left at
//! `staging`'s new tip. Then THE SYNC: a tree `staging` already holds, behind its tip, is moved to it, its uncommitted edits carried
//! ([`super::moved`]), so the next queue starts from what the lane has.
//!
//! WHY: the old research clone pushed to main itself until 476 step 11 retired it, and after that the pages tree had no road onto
//! `staging` - `make file-staged` refused it as "a linked tree, not the clone" and page sessions are no builder - so 454's 34 research
//! commits (S3-S5, C3-C5) sat in that tree alone until the coordinator carried them by hand (merge 04cbd6f2da, filed as 0f5299d561,
//! 2026-12-07). The queue's end and not `make file-staged` in that tree: no session runs there at the end, while a hand filing could
//! move the checkout under a running one, and the end needs nobody to remember it. `make file-staged` in the pages tree is refused,
//! naming this door ([`super::ground`]).
//!
//! RUN AGAIN BY HAND (477 T147): `make file-pages` runs this door in the pages tree from anywhere, once its queue has ended. C8's
//! queue's end (run-2b44f498, 2026-12-07) stopped on its merge with `staging`, its words naming `make file-staged`, which refuses
//! that tree, so the coordinator merged by hand and ran the gate's `land --file-pages` itself; a stop here now names `make
//! file-pages`, and the two conflicts it stopped on have rules (`carry/crossed.rs`).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;

use super::super::branches::{self, short, STAGING};
use super::super::unfinished::{git, lines};
use super::{common_dir, filing, ground, moved, must, refused, said, Door};

/// Whether `tree` is the pages role's tree of the layout its common directory `common` reads ([`l7r_shared::layout::Layout::role_tree`]).
pub(super) fn is_pages_tree(tree: &Path, common: &Path) -> Result<bool, String> {
    let role = l7r_shared::layout::Layout::from_common(common).role_tree("pages");
    let top = must(tree, &["rev-parse", "--show-toplevel"])?;
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    Ok(real(&role).is_some_and(|r| real(Path::new(&top)) == Some(r)))
}

/// `l7r-gate land --file-pages`, from the pages tree: its HEAD filed onto `staging`, nothing committed, the tree synced to the tip.
#[must_use]
pub fn file_pages(tree: &Path) -> Reply {
    let reply =
        run(tree).unwrap_or_else(|why| said(String::new(), format!("file-staged: {why}\n"), 1));
    // the filing's words name the tree they moved: here the pages tree, never the clone - but only where the tree IS the pages
    // tree: another tree's refusal names the clone as its own door, as `ground` words it (477 T92, lane-266's f347)
    if !common_dir(tree)
        .and_then(|common| is_pages_tree(tree, &common))
        .unwrap_or(false)
    {
        return reply;
    }
    // and a stopped filing, merged by hand, is run again by its own door: `make file-staged` refuses that tree (477 T147)
    let ours = |s: String| {
        s.replace("the clone", "the pages tree")
            .replace("then make file-staged again", "then make file-pages")
            .replace(
                "then make file-staged MSG=\"<subject>\" again",
                "then make file-pages",
            )
    };
    said(ours(reply.stdout), ours(reply.stderr), reply.code)
}

fn run(tree: &Path) -> Result<Reply, String> {
    if let Some(why) = ground(tree, Door::Pages)? {
        return Ok(refused(&why));
    }
    let left = lines(&git(tree, &["diff", "HEAD", "--no-renames", "--name-only"])?.1);
    let mut reply = filing(tree, &left, false, None)?;
    if reply.code == 0 {
        reply.stdout += &synced(tree)?;
    }
    if !left.is_empty() {
        let _ = writeln!(
            reply.stdout,
            "file-staged: a page session left uncommitted, as it stands (not filed): {}",
            left.join("; ")
        );
    }
    Ok(reply)
}

/// THE SYNC: the tree moved to `staging`'s tip where `staging` holds its HEAD and has moved past it; what is said of it, empty where
/// nothing moved.
pub(super) fn synced(tree: &Path) -> Result<String, String> {
    let (Some(tip), head) = (
        branches::tip(tree, STAGING)?,
        must(tree, &["rev-parse", "HEAD"])?,
    ) else {
        return Ok(String::new());
    };
    if tip == head || git(tree, &["merge-base", "--is-ancestor", &head, &tip])?.0 != 0 {
        return Ok(String::new());
    }
    Ok(match moved(tree, &head, &tip, false)? {
        None => format!(
            "file-staged: the pages tree synced to {STAGING}'s tip {} for the next queue\n",
            short(&tip)
        ),
        Some(note) => note,
    })
}

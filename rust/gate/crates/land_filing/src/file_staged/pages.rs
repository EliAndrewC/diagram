// THE PAGES TREE FILED AT ITS QUEUE'S END (477 T88): `l7r-gate land --file-pages`, run by the page-session runner in the pages
// role's tree (`/diagram/.worktrees/pages`, 476 step 11) once its queue's last session has ended (`l7r_gate_pages`'
// `runner/work.rs`'s `filed`). The page sessions commit their own work, so this files the tree's HEAD and commits nothing, as
// `make file-staged COMMITTED=1` does ([`super::file_committed`]): steps 3 to 5 of [`super`] - the swap onto `staging`, a merge by
// the taking of main's rules where a hand-in moved its tip, a directory the landing would refuse held back - and the tree left at
// `staging`'s new tip. Then THE SYNC: a tree `staging` already holds, behind its tip, is moved to it, its uncommitted edits carried
// ([`super::moved`]), so the next queue starts from what the lane has.
//
// WHY: the old research clone pushed to main itself until 476 step 11 retired it, and after that the pages tree had no road onto
// `staging` - `make file-staged` refused it as "a linked tree, not the clone" and page sessions are no builder - so 454's 34 research
// commits (S3-S5, C3-C5) sat in that tree alone until the coordinator carried them by hand (merge 04cbd6f2da, filed as 0f5299d561,
// 2026-12-07). The queue's end and not `make file-staged` in that tree: no session runs there at the end, while a hand filing could
// move the checkout under a running one, and the end needs nobody to remember it. `make file-staged` in the pages tree is refused,
// naming this door ([`super::ground`]).
//
// RUN AGAIN BY HAND (477 T147): `make file-pages` runs this door in the pages tree from anywhere, once its queue has ended. C8's
// queue's end (run-2b44f498, 2026-12-07) stopped on its merge with `staging`, its words naming `make file-staged`, which refuses
// that tree, so the coordinator merged by hand and ran the gate's `land --file-pages` itself; a stop here now names `make
// file-pages`, and the two conflicts it stopped on have rules (`carry/crossed.rs`).
//
// NEVER UNDER A RUNNING QUEUE (477 T154): the runner marks its queue running in the tree's own git directory from its start to
// its end (`l7r_gate_core::page_queue`), and this door refuses while the mark names a live runner, nothing done - but for the
// queue's own filing at its end, which carries the runner's pid as `L7R_PAGE_QUEUE_END`. WHY: the runner kept no lock or pid, so a
// hand `make file-pages` under a running session could move its checkout.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::page_queue::{running, END_VAR};
use l7r_gate_core::Reply;

use super::super::branches::{self, short, STAGING};
use super::super::unfinished::{git, lines};
use super::{common_dir, filing, ground, moved, must, refused, said, Door};

// EACH QUEUE'S OWN TREE (501 T97): several queues run at once, in `pages`, `pages2`, `pages3`, and each one's end files its own; two that
// end together meet at the swap, as two hand-ins do. `make file-pages` runs this door in every pages tree with no queue.
//
// Whether `tree` is one of the pages role's trees of the layout its common directory `common` reads
// ([`l7r_base::builder_pool::pages_role`], [`l7r_base::layout::Layout::role_tree`]).
pub(super) fn is_pages_tree(tree: &Path, common: &Path) -> Result<bool, String> {
    let top = must(tree, &["rev-parse", "--show-toplevel"])?;
    let top = Path::new(&top);
    let Some(role) = l7r_base::builder_pool::pages_role(top) else {
        return Ok(false);
    };
    let role = l7r_base::layout::Layout::from_common(common).role_tree(&role);
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    Ok(real(&role).is_some_and(|r| real(top) == Some(r)))
}

// `l7r-gate land --file-pages`, from the pages tree: its HEAD filed onto `staging`, nothing committed, the tree synced to the tip.
#[must_use]
pub fn file_pages(tree: &Path) -> Reply {
    file_pages_in(
        tree,
        Path::new("/proc"),
        std::env::var(END_VAR).ok().as_deref(),
    )
}

// [`file_pages`] with the processes read from `proc` and the queue's own filing named by `end` (its runner's pid, [`END_VAR`]).
#[must_use]
pub fn file_pages_in(tree: &Path, proc: &Path, end: Option<&str>) -> Reply {
    file_pages_at(tree, proc, end, None)
}

// [`file_pages_in`] with `between` the test seam between the commit and the swap ([`super::filed`]; none outside the tests).
pub(super) fn file_pages_at(
    tree: &Path,
    proc: &Path,
    end: Option<&str>,
    between: Option<&dyn Fn()>,
) -> Reply {
    let reply = run(tree, proc, end, between)
        .unwrap_or_else(|why| said(String::new(), format!("file-staged: {why}\n"), 1));
    // the filing's words name the tree they moved: here the pages tree, never the clone - but only where the tree IS the pages
    // tree: another tree's refusal names the clone as its own door, as `ground` words it (477 T92, lane-266's f347)
    if !common_dir(tree)
        .and_then(|common| is_pages_tree(tree, &common))
        .unwrap_or(false)
    {
        return reply;
    }
    // and a stopped filing, merged by hand, is run again by its own door: `make file-staged` refuses that tree (477 T147), so
    // every `make file-staged` a reply names is `make file-pages`, which takes no MSG= (477 T157: a held directory, a lost swap
    // and a commit made under the filing named it past T147's two phrases)
    let ours = |s: String| {
        s.replace("the clone", "the pages tree")
            .replace(
                "make file-staged MSG=\"<subject>\" again",
                "make file-pages",
            )
            .replace("make file-staged again", "make file-pages")
            .replace("make file-staged MSG=\"<subject>\"", "make file-pages")
            .replace("make file-staged", "make file-pages")
    };
    said(ours(reply.stdout), ours(reply.stderr), reply.code)
}

fn run(
    tree: &Path,
    proc: &Path,
    end: Option<&str>,
    between: Option<&dyn Fn()>,
) -> Result<Reply, String> {
    if let Some(why) = ground(tree, Door::Pages)? {
        return Ok(refused(&why));
    }
    // A RUNNING QUEUE'S TREE IS NEVER FILED BY HAND (477 T154): only the queue's own filing at its end, which names its pid
    let top = must(tree, &["rev-parse", "--show-toplevel"])?;
    if let Some(q) =
        running(Path::new(&top), proc).filter(|q| end != Some(q.pid.to_string().as_str()))
    {
        return Ok(refused(&format!("the pages tree's page-session queue is running (pid {}, its run log {}) and a filing would move its checkout under it; its end files the tree itself - make file-pages once the queue has ended (ALL DONE in its run log)", q.pid, q.run_log)));
    }
    let left = lines(&git(tree, &["diff", "HEAD", "--no-renames", "--name-only"])?.1);
    let mut reply = filing(tree, false, between, Door::Pages)?;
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

// THE SYNC: the tree moved to `staging`'s tip where `staging` holds its HEAD and has moved past it; what is said of it, empty where
// nothing moved.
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
